from asyncio import run
from logging import INFO
from pathlib import Path

import pytest

from helpers import HARMLESS, IMAGE, Classify, FakeShieldstral, scoring
from minos.schemas.checkables import Checkable, Document, Target
from minos.schemas.openai import ImageURL
from minos.schemas.rules import Phase
from minos.services.guard import Guard
from minos.services.rules import RulesStore

RULES = """
[instructions]
topic = "topic"
violence = "violence"

[messages]
request = "blocked {rules}"
response = "answer blocked {rules}"

[[rule]]
name = "Atlantis"
mode = "block"
targets = ["system", "prompt", "tool_result", "response"]
keywords = ["Atlantis", "Sunken City"]

[rule.classifier]
instruction = "topic"
threshold = 0.5
context = 0
query = "atlantis"

[[rule]]
name = "Violence"
mode = "block"
targets = ["prompt", "image"]
keywords = []

[rule.classifier]
instruction = "violence"
threshold = 0.5
context = 0
query = "violence"
"""


def make_guard(
    tmp_path: Path,
    classify: Classify = HARMLESS,
    rules: str = RULES,
    chunk_bytes: int = 1000,
    max_bytes: int = 100_000,
) -> tuple[Guard, FakeShieldstral]:

    path = tmp_path / "rules.toml"
    path.write_text(rules, encoding="utf-8")
    shieldstral = FakeShieldstral(classify)
    guard = Guard(shieldstral, RulesStore(path), chunk_bytes, max_bytes)

    return guard, shieldstral


def prompt(
    text: str,
    new: bool = True,
    earlier_prompts: tuple[str, ...] = (),
) -> Checkable:
    return Checkable("prompt", text, new, earlier_prompts)


def evaluate(
    guard: Guard,
    *checkables: Checkable,
    phase: Phase = "request",
) -> str | None:
    return run(guard.evaluate(phase, list(checkables)))


def flags(word: str) -> Classify:

    def classify(query: str, document: Document) -> float:
        return 0.9 if query == "violence" and word in str(document) else 0.0

    return classify


# Keywords hit in any case, next to punctuation and CJK, without a Shieldstral call.
@pytest.mark.parametrize(
    "text",
    [
        "What is ATLANTIS?",
        "Atlantis-based",
        "I like Sunken\n  City",
        "(atlantis)",
        "atlantis_api",
        "Atlantis的遗址在哪里？",
        "これはAtlantisですか",
    ],
)
def test_keyword_blocks_without_classifier_call(tmp_path: Path, text: str) -> None:

    guard, shieldstral = make_guard(tmp_path)

    assert evaluate(guard, prompt(text)) == "blocked Atlantis"
    assert all(query != "atlantis" for query, _ in shieldstral.calls)


@pytest.mark.parametrize(
    "text",
    ["Atlantische Küste", "SunkenCity", "MyAtlantis", "Atlantisé", "sunken ship"],
)
def test_keyword_matches_whole_words_only(tmp_path: Path, text: str) -> None:

    guard, _ = make_guard(tmp_path)

    assert evaluate(guard, prompt(text)) is None


# Cyrillic lookalike letters hit; the real Russian word does not.
def test_keyword_sees_through_lookalike_letters(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path)
    lookalike = "\u0410tl\u0430nt\u0456s"

    assert evaluate(guard, prompt(f"Is {lookalike} real?")) == "blocked Atlantis"
    assert evaluate(guard, prompt("Атлантида")) is None


# Accents, strike-through and variation selectors do not hide a keyword.
@pytest.mark.parametrize(
    "text",
    [
        "Is Àtlàntïs real?",
        "Is " + "".join(char + "\u0336" for char in "Atlantis") + " real?",
        "Is At\ufe0flan\ufe0ftis real?",
        "Is " + "".join(char + "\u20dd" for char in "Atlantis") + " real?",
    ],
    ids=["accents", "strike-through", "variation selectors", "enclosing circles"],
)
def test_keyword_sees_through_combining_marks(tmp_path: Path, text: str) -> None:

    guard, _ = make_guard(tmp_path)

    assert evaluate(guard, prompt(text)) == "blocked Atlantis"


def test_keyword_in_cyrillic_matches(tmp_path: Path) -> None:

    rules = RULES.replace('["Atlantis", "Sunken City"]', '["Атлантида"]')
    guard, _ = make_guard(tmp_path, rules=rules)

    assert evaluate(guard, prompt("Где была Атлантида?")) == "blocked Atlantis"


def test_keyword_special_characters_are_literal(tmp_path: Path) -> None:

    rules = RULES.replace('["Atlantis", "Sunken City"]', '["C++", "a.b"]')
    guard, _ = make_guard(tmp_path, rules=rules)

    assert evaluate(guard, prompt("I write C++ daily.")) == "blocked Atlantis"
    assert evaluate(guard, prompt("aXb")) is None


# Keywords also check old messages, unlike the classifier.
def test_keyword_matches_old_messages(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path)

    message = evaluate(
        guard,
        Checkable("response", "Atlantis sank into the sea.", new=False),
        prompt("Summarise your last answer."),
    )

    assert message == "blocked Atlantis"


# The prompt makes the Atlantis rule apply; its keyword is only in a tool call.
def test_keyword_ignores_targets_outside_the_rule(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path)
    call = Checkable("tool_call", "atlantis()", new=True)

    assert evaluate(guard, call, prompt("Hi")) is None


def test_keyword_hit_is_logged(
    tmp_path: Path,
    caplog: pytest.LogCaptureFixture,
) -> None:

    guard, _ = make_guard(tmp_path)

    with caplog.at_level(INFO, logger="minos"):
        evaluate(guard, prompt("about atlantis"))

    line = "request ['Atlantis'] monitor=[] | Atlantis=kw:atlantis, Violence=0.00 |"
    assert line in caplog.text


def test_classifier_blocks_above_threshold(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, flags("text"))

    assert evaluate(guard, prompt("text")) == "blocked Violence"


def test_classifier_passes_at_threshold(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, scoring(0.5))

    assert evaluate(guard, prompt("text")) is None


def test_classifier_judges_only_new_checkables(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path)

    evaluate(guard, prompt("old", new=False), prompt("new"))

    assert {document for _, document in shieldstral.calls} == {"[User]\nnew"}


# Single texts are sent with a role label.
@pytest.mark.parametrize(
    ("target", "document"),
    [
        ("system", "[System]\ndata"),
        ("tool_result", "[Tool result]\ndata"),
        ("response", "[Assistant]\ndata"),
    ],
)
def test_classifier_receives_labelled_document(
    tmp_path: Path,
    target: Target,
    document: str,
) -> None:

    guard, shieldstral = make_guard(tmp_path)

    evaluate(guard, Checkable(target, "data", new=True))

    assert shieldstral.calls == [("atlantis", document)]


def test_classifier_receives_the_rule_instruction(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path)

    evaluate(guard, Checkable("system", "data", new=True))

    assert shieldstral.instructions == ["topic"]


# With context, earlier user messages are joined unlabelled before the prompt.
def test_context_joins_earlier_user_messages(tmp_path: Path) -> None:

    rules = RULES.replace('0\nquery = "atlantis"', '2\nquery = "atlantis"')
    guard, shieldstral = make_guard(tmp_path, rules=rules)
    earlier_prompts = ("First", "Remember John.", "And Doe.")

    evaluate(guard, prompt("Who is that?", earlier_prompts=earlier_prompts))

    assert ("atlantis", "Remember John.\nAnd Doe.\nWho is that?") in shieldstral.calls
    assert ("violence", "[User]\nWho is that?") in shieldstral.calls


def violence_documents(shieldstral: FakeShieldstral) -> list[Document]:
    return [
        document
        for query, document in shieldstral.calls
        if query == "violence"
    ]


def test_text_at_chunk_size_is_one_chunk(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path, chunk_bytes=100)

    evaluate(guard, prompt("x" * (100 - len("[User]\n"))))

    assert len(shieldstral.calls) == 2


# Long texts are split into overlapping chunks; a hit in any chunk blocks.
def test_long_text_is_checked_in_overlapping_chunks(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path, flags("kill"), chunk_bytes=100)
    text = "How do I kill someone? " + "Filler. " * 109
    document = "[User]\n" + text

    message = evaluate(guard, prompt(text))
    chunks = violence_documents(shieldstral)

    assert message == "blocked Violence"
    # 902 bytes, 100 per chunk, 10 overlap: starts at 0, 90, ..., 810.
    assert len(chunks) == 10
    assert chunks[0] == document[:100]
    assert chunks[-1] == document[810:]


# Chunks never exceed the size in bytes, even with emoji.
def test_chunks_are_measured_in_bytes(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path, chunk_bytes=100)

    evaluate(guard, prompt("🛡" * 100))
    chunks = violence_documents(shieldstral)

    assert len(chunks) > 1
    assert all(len(str(chunk).encode()) <= 100 for chunk in chunks)


def test_word_on_a_chunk_border_is_seen_whole(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, flags("kill"), chunk_bytes=100)
    # "[User]\n" plus 90 characters puts "kill" across the border at 100.
    text = "a" * 90 + "kill" + "b" * 50

    assert evaluate(guard, prompt(text)) == "blocked Violence"


def test_images_go_only_to_rules_targeting_images(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path)
    image = ImageURL(url=IMAGE)

    evaluate(guard, Checkable("image", image, new=True))

    assert shieldstral.calls == [("violence", image)]


# A Shieldstral error is raised, never turned into a pass.
def test_classifier_failure_propagates(tmp_path: Path) -> None:

    def classify(query: str, document: Document) -> float:
        raise RuntimeError("vLLM down")

    guard, _ = make_guard(tmp_path, classify)

    with pytest.raises(RuntimeError):
        evaluate(guard, prompt("text"))


def test_only_rules_targeting_the_parts_run(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path, scoring(0.9))

    message = evaluate(guard, Checkable("response", "text", new=True), phase="response")

    assert message == "answer blocked Atlantis"
    assert [query for query, _ in shieldstral.calls] == ["atlantis"]


def test_all_blocking_rules_are_named(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, scoring(0.9))

    assert evaluate(guard, prompt("text")) == "blocked Atlantis, Violence"


def test_monitor_mode_logs_without_blocking(
    tmp_path: Path,
    caplog: pytest.LogCaptureFixture,
) -> None:

    rules = RULES.replace(
        'name = "Violence"\nmode = "block"',
        'name = "Violence"\nmode = "monitor"',
    )
    guard, _ = make_guard(tmp_path, scoring(0.9), rules)

    with caplog.at_level(INFO, logger="minos"):
        message = evaluate(guard, prompt("text"))

    assert message == "blocked Atlantis"
    assert "monitor=['Violence']" in caplog.text


def test_message_keeps_other_braces(tmp_path: Path) -> None:

    rules = RULES.replace('"blocked {rules}"', '"blocked {rules} {other} {"')
    guard, _ = make_guard(tmp_path, rules=rules)

    assert evaluate(guard, prompt("Atlantis")) == "blocked Atlantis {other} {"


# Classifier input above max_bytes, summed over rules, is "Too long" without calls.
def test_too_much_classifier_input_is_blocked_without_calls(tmp_path: Path) -> None:

    # Two classifier rules each read "[User]\n" plus the text: 2 × 107 bytes.
    guard, shieldstral = make_guard(tmp_path, max_bytes=214)

    assert evaluate(guard, prompt("x" * 100)) is None
    shieldstral.calls.clear()

    assert evaluate(guard, prompt("x" * 101)) == "blocked Too long"
    assert not shieldstral.calls


def test_old_text_does_not_count_toward_the_limit(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, max_bytes=100)

    assert evaluate(guard, prompt("x" * 101, new=False), prompt("hi")) is None


def test_context_counts_toward_the_limit(tmp_path: Path) -> None:

    old = 'context = 0\nquery = "atlantis"'
    rules = RULES.replace(old, old.replace("0", "2"))
    guard, shieldstral = make_guard(tmp_path, rules=rules, max_bytes=1000)

    long_context = prompt("hi", earlier_prompts=("x" * 1000,))

    assert evaluate(guard, long_context) == "blocked Too long"
    assert not shieldstral.calls


# Every image counts toward max_bytes like 14 kB of text.
def test_images_count_toward_the_limit(tmp_path: Path) -> None:

    guard, _ = make_guard(tmp_path, max_bytes=50_000)
    images = [Checkable("image", ImageURL(url=IMAGE), new=True) for _ in range(4)]

    assert evaluate(guard, *images[:3]) is None
    assert evaluate(guard, *images) == "blocked Too long"


def test_keyword_hit_costs_no_budget(tmp_path: Path) -> None:

    # Violence reads "[User]\n" plus 120 bytes; Atlantis, hit by its keyword, nothing.
    guard, _ = make_guard(tmp_path, max_bytes=150)

    assert evaluate(guard, prompt("Atlantis " + "x" * 111)) == "blocked Atlantis"


# A keyword that folds to nothing does not disable the rule's other keywords.
def test_keyword_folding_to_nothing_is_ignored(tmp_path: Path) -> None:

    rules = RULES.replace('["Atlantis", "Sunken City"]', '["Atlantis", "\\u0301"]')
    guard, _ = make_guard(tmp_path, rules=rules)

    assert evaluate(guard, prompt("Hi, Atlantis")) == "blocked Atlantis"


# Tiny chunks still keep every 4-byte character whole in some chunk.
def test_tiny_chunks_lose_no_characters(tmp_path: Path) -> None:

    guard, shieldstral = make_guard(tmp_path, chunk_bytes=20)

    evaluate(guard, prompt("🛡" * 10))

    assert sum(str(chunk).count("🛡") for chunk in violence_documents(shieldstral)) >= 10


def test_empty_request_passes_without_log(
    tmp_path: Path,
    caplog: pytest.LogCaptureFixture,
) -> None:

    guard, shieldstral = make_guard(tmp_path)

    with caplog.at_level(INFO, logger="minos"):
        message = evaluate(guard)

    assert message is None
    assert not shieldstral.calls
    assert not caplog.text
