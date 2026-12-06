from asyncio import gather
from functools import cache
from logging import getLogger
from time import perf_counter
from typing import NamedTuple
from unicodedata import normalize

from regex import IGNORECASE, Pattern, compile, escape

from minos.schemas.checkables import Checkable, Document, Target
from minos.schemas.openai import ImageURL
from minos.schemas.rules import Phase, Rule, Rules
from minos.services.rules import RulesStore
from minos.services.shieldstral import Shieldstral

logger = getLogger("minos")

# Keyword boundaries: Latin letters and digits only; \b would miss "Atlantis的".
_LATIN = "0-9A-Za-zÀ-ɏ"

# Keywords only: combining marks are deleted, Cyrillic/Greek lookalikes become Latin.
_MARKS = compile(r"\p{M}+")
_LOOKALIKES = str.maketrans(
    "АВЕКМНОРСТУХаеорсухкіјѕһԁԛԝΑΒΕΖΗΙΚΜΝΟΡΤΥΧοιν",
    "ABEKMHOPCTYXaeopcyxkijshdqwABEZHIKMNOPTYXoiv",
)

# Labels before single texts, as in the model card ("[User]").
_LABELS: dict[Target, str] = {
    "system": "System",
    "prompt": "User",
    "tool_call": "Tool call",
    "tool_result": "Tool result",
    "response": "Assistant",
}

# An image costs Shieldstral up to ~3,100 tokens (measured), like 14 kB of text.
_IMAGE_BYTES = 14_000


# Result of one rule: the classifier's P(yes), or 1.0 with the keyword that hit.
class Score(NamedTuple):
    value: float
    keyword: str | None = None

    # As shown in the log line.
    def __str__(self) -> str:
        return f"kw:{self.keyword}" if self.keyword else f"{self.value:.2f}"


# Text as keywords see it; the classifier gets the unfolded text.
def _fold(text: str) -> str:
    # NFKD splits "é" into "e" and a combining mark.
    return _MARKS.sub("", normalize("NFKD", text)).translate(_LOOKALIKES)


# Cached: built once per keyword list, not on every check of every answer window.
@cache
def _keyword_pattern(keywords: tuple[str, ...]) -> Pattern[str] | None:

    alternatives: list[str] = []

    for keyword in keywords:
        words = _fold(keyword).split()
        # A keyword that folds to nothing (a lone accent) would match everywhere.
        if words:
            # escape: keywords are literal text; \s+: any whitespace between words.
            alternatives.append(r"\s+".join(escape(word) for word in words))

    if not alternatives:
        return None

    # (?<!…) and (?!…): no _LATIN character right before or after: whole words only.
    any_keyword = "|".join(alternatives)
    return compile(rf"(?<![{_LATIN}])(?:{any_keyword})(?![{_LATIN}])", IGNORECASE)


# First keyword hit in the rule's targets, old messages included.
def _find_keyword(rule: Rule, folded: list[tuple[Target, str]]) -> str | None:

    pattern = _keyword_pattern(tuple(rule.keywords))

    if pattern is None:
        return None

    for target, text in folded:
        if target not in rule.targets:
            continue
        match = pattern.search(text)
        if match:
            return match.group(0)

    return None


def _render(checkable: Checkable, context: int) -> Document:

    if isinstance(checkable.document, ImageURL):
        return checkable.document

    if context and checkable.earlier_prompts:
        # Unlabelled, so a question split over messages is judged as one text.
        return "\n".join((*checkable.earlier_prompts[-context:], checkable.document))

    # Labels cut false positives (measured with tests/test_live.py).
    return f"[{_LABELS[checkable.target]}]\n{checkable.document}"


# Long texts in chunks with 10 % overlap, so text at a cut is seen whole once.
def _chunks(document: Document, chunk_bytes: int) -> list[Document]:

    if isinstance(document, ImageURL):
        return [document]

    # Bytes, not characters: a token covers at least one byte, so a chunk always fits.
    data = document.encode()

    if len(data) <= chunk_bytes:
        return [document]

    # At least one UTF-8 character (4 bytes), which errors="ignore" drops at a cut.
    overlap = max(chunk_bytes // 10, 4)
    return [
        data[start : start + chunk_bytes].decode(errors="ignore")
        for start in range(0, len(data) - overlap, chunk_bytes - overlap)
    ]


# What the rule's classifier judges: new parts of its targets, in chunks.
def _documents(
    rule: Rule,
    checkables: list[Checkable],
    chunk_bytes: int,
) -> list[Document]:

    if rule.classifier is None:
        return []

    documents: list[Document] = []

    for checkable in checkables:
        if checkable.new and checkable.target in rule.targets:
            rendered = _render(checkable, rule.classifier.context)
            documents.extend(_chunks(rendered, chunk_bytes))

    return documents


# GPU work of the documents, in bytes of text.
def _input_bytes(documents: list[Document]) -> int:

    input_bytes = 0

    for document in documents:
        if isinstance(document, ImageURL):
            input_bytes += _IMAGE_BYTES
        else:
            input_bytes += len(document.encode())

    return input_bytes


def _is_hit(rule: Rule, score: Score) -> bool:
    return score.keyword is not None or (
        rule.classifier is not None and score.value > rule.classifier.threshold
    )


def _message(rules: Rules, phase: Phase, names: list[str]) -> str:

    template = rules.messages.request if phase == "request" else rules.messages.response
    return template.replace("{rules}", ", ".join(names))


class Guard:

    def __init__(
        self,
        shieldstral: Shieldstral,
        rules_store: RulesStore,
        chunk_bytes: int,
        max_bytes: int,
    ) -> None:

        self.shieldstral = shieldstral
        self.rules_store = rules_store
        self.chunk_bytes = chunk_bytes
        self.max_bytes = max_bytes

    # Block message, or None to pass.
    async def evaluate(
        self,
        phase: Phase,
        checkables: list[Checkable],
    ) -> str | None:

        started = perf_counter()
        # Read once: a reload during the check cannot mix two sets of rules.
        rules = self.rules_store.current

        targets = {checkable.target for checkable in checkables}
        applicable = [rule for rule in rules.rules if rule.targets & targets]

        # Each text is folded once; keywords cost nothing and check the whole chat.
        folded = [
            (checkable.target, _fold(checkable.document))
            for checkable in checkables
            if isinstance(checkable.document, str)
        ]
        keywords = [_find_keyword(rule, folded) for rule in applicable]

        # A keyword hit needs no classifier.
        documents: list[list[Document]] = []
        for rule, keyword in zip(applicable, keywords, strict=True):
            if keyword is None:
                documents.append(_documents(rule, checkables, self.chunk_bytes))
            else:
                documents.append([])

        # Every document is one pass on the GPU: one huge check would stall it for all.
        input_bytes = sum(_input_bytes(batch) for batch in documents)
        if input_bytes > self.max_bytes:
            logger.info(f"{phase} ['Too long'] | {input_bytes} bytes")
            return _message(rules, phase, ["Too long"])

        # All rules at once (vLLM batches); any error ends in HTTP 500: fail closed.
        scores = await gather(*(
            self._score(rule, keyword, batch, rules.instructions)
            for rule, keyword, batch in zip(
                applicable, keywords, documents, strict=True
            )
        ))

        blocked_by: list[str] = []
        monitored: list[str] = []
        summary: list[str] = []

        for rule, score in zip(applicable, scores, strict=True):
            summary.append(f"{rule.name}={score}")
            if not _is_hit(rule, score):
                continue
            if rule.mode == "block":
                blocked_by.append(rule.name)
            else:
                monitored.append(rule.name)

        # One log line per check with every rule's score, for tuning thresholds.
        if checkables:
            elapsed_ms = (perf_counter() - started) * 1000
            logger.info(
                f"{phase} {blocked_by} monitor={monitored} "
                f"| {', '.join(summary)} | {elapsed_ms:.0f}ms"
            )

        if not blocked_by:
            return None

        return _message(rules, phase, blocked_by)

    # The keyword hit, or the highest classifier P(yes) over the documents.
    async def _score(
        self,
        rule: Rule,
        keyword: str | None,
        documents: list[Document],
        instructions: dict[str, str],
    ) -> Score:

        if keyword is not None:
            return Score(1.0, keyword)

        if rule.classifier is None:
            return Score(0.0)

        classifier = rule.classifier
        values = await gather(*(
            self.shieldstral.yes_probability(
                instructions[classifier.instruction],
                classifier.query,
                document,
            )
            for document in documents
        ))

        return Score(max(values, default=0.0))
