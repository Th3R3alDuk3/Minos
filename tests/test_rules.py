from asyncio import Event, create_task, run, sleep
from collections.abc import Callable
from logging import ERROR, INFO
from pathlib import Path

import pytest
from pydantic import ValidationError
from ruamel.yaml.constructor import DuplicateKeyError

from minos.schemas.rules import Rules
from minos.services.rules import RulesStore

BASE = """
messages:
  request: blocked {rules}
  response: blocked {rules}

rules:
"""

RULE = """
  - name: Atlantis
    mode: block
    targets: [prompt, response]
    keywords: [Atlantis]
    classifier:
      instruction: topic
      query: q
      threshold: 0.4
      context: 2
"""

KEYWORD_RULE = RULE.partition("    classifier:")[0]


def load(rules: str, base: str = BASE) -> Rules:
    return Rules.from_text(base + rules)


def without(field: str) -> str:
    return "\n".join(
        line
        for line in RULE.splitlines()
        if not line.strip().startswith(f"{field}:")
    )


def make_store(tmp_path: Path) -> RulesStore:

    path = tmp_path / "rules.yaml"
    path.write_text(BASE + RULE, encoding="utf-8")
    return RulesStore(path)


def save_in_place(path: Path, text: str) -> None:
    path.write_text(text, encoding="utf-8")


# As editors with atomic saves and git do: a new file renamed over the old one.
def save_by_replacing(path: Path, text: str) -> None:

    new = path.with_suffix(".new")
    new.write_text(text, encoding="utf-8")
    new.replace(path)


def test_full_rule_loads() -> None:

    rule = load(RULE).rules[0]

    assert rule.mode == "block"
    assert rule.targets == {"prompt", "response"}
    assert rule.keywords == ["Atlantis"]
    assert rule.classifier is not None
    assert rule.classifier.threshold == 0.4
    assert rule.classifier.context == 2


def test_keyword_only_rule_loads() -> None:
    assert load(KEYWORD_RULE).rules[0].classifier is None


def test_classifier_only_rule_loads() -> None:
    assert load(without("keywords")).rules[0].keywords == []


def test_context_defaults_to_zero() -> None:

    classifier = load(without("context")).rules[0].classifier

    assert classifier is not None
    assert classifier.context == 0


def test_keywords_are_stripped() -> None:

    rule = load(RULE.replace("[Atlantis]", '["  Atlantis "]')).rules[0]

    assert rule.keywords == ["Atlantis"]


def test_shipped_rules_file_is_valid() -> None:
    assert Rules.from_text(Path("config/rules.yaml").read_text(encoding="utf-8")).rules


# Only keywords and context are optional.
@pytest.mark.parametrize(
    "field",
    ["mode", "targets", "instruction", "query", "threshold"],
)
def test_fields_are_required(field: str) -> None:
    with pytest.raises(ValidationError, match=field):
        load(without(field))


def test_messages_require_both_phases() -> None:

    base = BASE.replace("  response: blocked {rules}\n", "")

    with pytest.raises(ValidationError, match="response"):
        load(RULE, base)


def test_file_without_rules_is_rejected() -> None:
    with pytest.raises(ValidationError, match="rule"):
        load("")


# Unknown modes and targets, empty lists and out-of-range numbers fail.
@pytest.mark.parametrize(
    ("old", "new"),
    [
        ("mode: block", "mode: warn"),
        ("response]", "answer]"),
        ("[prompt, response]", "[]"),
        ("[Atlantis]", '["  "]'),
        ("[Atlantis]", "[true]"),
        ("threshold: 0.4", "threshold: 0"),
        ("threshold: 0.4", "threshold: 1.0"),
        ("context: 2", "context: -1"),
    ],
)
def test_invalid_values_are_rejected(old: str, new: str) -> None:
    with pytest.raises(ValidationError):
        load(RULE.replace(old, new))


# Unknown keys fail everywhere, so a typo cannot switch a check off.
@pytest.mark.parametrize(
    ("key", "unknown"),
    [
        ("  request:", "  unknown: true"),
        ("    mode:", "    unknown: true"),
        ("      query:", "      unknown: true"),
        ("rules:", "unknown: true"),
    ],
    ids=["messages", "rule", "classifier", "top level"],
)
def test_unknown_fields_are_rejected(key: str, unknown: str) -> None:

    text = (BASE + RULE).replace(key, f"{unknown}\n{key}")

    with pytest.raises(ValidationError, match="Extra inputs"):
        Rules.from_text(text)


# A second key would silently win: "mode: monitor" after "mode: block".
def test_duplicate_keys_are_rejected() -> None:
    with pytest.raises(DuplicateKeyError):
        load(RULE.replace("mode: block", "mode: block\n    mode: monitor"))


# YAML 1.2: "NO" and "on" stay words, not booleans.
def test_yes_no_words_stay_strings() -> None:

    rule = load(RULE.replace("[Atlantis]", "[NO, on]")).rules[0]

    assert rule.keywords == ["NO", "on"]


def test_rule_without_keywords_or_classifier_is_rejected() -> None:
    with pytest.raises(ValidationError, match="needs keywords or a classifier"):
        load(KEYWORD_RULE.replace("[Atlantis]", "[]"))


# Image rules need the classifier; keywords cannot read images.
def test_image_target_requires_classifier() -> None:
    with pytest.raises(ValidationError, match="images without a classifier"):
        load(KEYWORD_RULE.replace("[prompt,", "[image,"))


# Rule names must be unique; logs and messages use them.
def test_duplicate_rule_names_are_rejected() -> None:
    with pytest.raises(ValidationError, match="must be unique"):
        load(RULE + RULE)


def test_store_logs_how_many_rules_it_loaded(
    tmp_path: Path,
    caplog: pytest.LogCaptureFixture,
) -> None:

    with caplog.at_level(INFO, logger="minos"):
        store = make_store(tmp_path)

    assert f"Loaded {store.path}: 1 rules" in caplog.text


def test_store_applies_a_valid_change(tmp_path: Path) -> None:

    store = make_store(tmp_path)
    save_in_place(store.path, BASE + RULE.replace("mode: block", "mode: monitor"))

    store.reload()

    assert store.current.rules[0].mode == "monitor"


# An invalid change is rejected and logged; the rules before it stay.
@pytest.mark.parametrize(
    "text",
    [BASE + RULE.replace("mode: block", "mode: warn"), "rules: [", None],
    ids=["invalid rule", "invalid YAML", "file deleted"],
)
def test_store_rejects_an_invalid_change(
    tmp_path: Path,
    caplog: pytest.LogCaptureFixture,
    text: str | None,
) -> None:

    store = make_store(tmp_path)
    before = store.current

    if text is None:
        store.path.unlink()
    else:
        save_in_place(store.path, text)

    store.reload()

    [error] = [record for record in caplog.records if record.levelno == ERROR]
    assert store.current is before
    assert error.getMessage().startswith(f"Rejected {store.path}, previous rules stay")


@pytest.mark.parametrize(
    "save",
    [save_in_place, save_by_replacing],
    ids=["in place", "replaced"],
)
def test_store_reloads_on_save(
    tmp_path: Path,
    save: Callable[[Path, str], None],
) -> None:

    store = make_store(tmp_path)

    async def save_until_reloaded() -> None:

        stop = Event()
        watching = create_task(store.watch(stop))

        # The watcher starts in the background: saved until it sees a save.
        for _ in range(50):
            save(store.path, BASE + RULE.replace("mode: block", "mode: monitor"))
            await sleep(0.1)
            if store.current.rules[0].mode == "monitor":
                break

        stop.set()
        await watching

    run(save_until_reloaded())

    assert store.current.rules[0].mode == "monitor"
