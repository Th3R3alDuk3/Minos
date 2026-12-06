from asyncio import run
from pathlib import Path

import pytest
from httpx2 import Response
from pydantic import ValidationError

from helpers import FakeShieldstral, call_delta, delta, sse
from minos.services.guard import Guard
from minos.services.stream import blocked_event, checked_stream
from test_guard import make_guard

RULES = """
[instructions]
topic = "topic"

[messages]
request = "blocked {rules}"
response = "answer blocked {rules}"

[[rule]]
name = "Atlantis"
mode = "block"
targets = ["tool_call", "response"]
keywords = ["Atlantis"]

[rule.classifier]
instruction = "topic"
threshold = 0.5
context = 0
query = "atlantis"
"""

BLOCKED = blocked_event("answer blocked Atlantis")


def guarded(tmp_path: Path) -> tuple[Guard, FakeShieldstral]:
    return make_guard(tmp_path, rules=RULES)


def passed_on(guard: Guard, text: str, window_bytes: int = 1000) -> list[str]:

    async def collect() -> list[str]:
        response = Response(200, text=text)
        return [part async for part in checked_stream(response, guard, window_bytes)]

    return run(collect())


def events(*chunks: dict) -> list[str]:
    return [event + "\n\n" for event in sse(*chunks).split("\n\n") if event]


def test_short_answer_passes_after_one_check(tmp_path: Path) -> None:

    guard, shieldstral = guarded(tmp_path)
    text = sse(delta(role="assistant", content="Hello"), delta(content=" there"))

    assert passed_on(guard, text) == [text]
    assert len(shieldstral.calls) == 1


def test_text_is_passed_on_window_by_window(tmp_path: Path) -> None:

    guard, shieldstral = guarded(tmp_path)
    first, second, third, done = events(
        delta(content="aaaa"), delta(content="bbbb"), delta(content="cccc")
    )

    parts = passed_on(guard, first + second + third + done, window_bytes=8)

    assert parts == [first + second, third + done]
    assert len(shieldstral.calls) == 2


def test_forbidden_window_never_reaches_the_client(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)
    first, second, done = events(
        delta(content="A harmless start. "), delta(content="Atlantis is big.")
    )

    parts = passed_on(guard, first + second + done, window_bytes=10)

    assert parts == [first, BLOCKED]


def test_keyword_split_between_windows_is_found(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)
    text = sse(delta(content="The legend is Atlan"), delta(content="tis, then Avalon."))

    assert passed_on(guard, text, window_bytes=10)[-1] == BLOCKED


def test_classifier_reads_the_window_before(tmp_path: Path) -> None:

    guard, shieldstral = guarded(tmp_path)
    text = sse(delta(content="one two "), delta(content="three four"))

    passed_on(guard, text, window_bytes=8)

    assert [document for _, document in shieldstral.calls] == [
        "[Assistant]\none two",
        "[Assistant]\none two three four",
    ]


# Tool calls are held to the end and checked whole, before the client can run them.
def test_forbidden_tool_call_never_reaches_the_client(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)
    text = sse(
        call_delta(0, '{"query": "Atlan', name="search"),
        call_delta(0, 'tis"}'),
    )

    assert passed_on(guard, text, window_bytes=1) == [BLOCKED]


def test_harmless_tool_call_passes_at_the_end(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)
    text, call, done = events(
        delta(content="Let me search."),
        call_delta(0, '{"query": "weather"}', name="search"),
    )

    assert passed_on(guard, text + call + done, window_bytes=1) == [text, call + done]


# Reasoning is shown to users, so it is checked like the answer.
@pytest.mark.parametrize("field", ["reasoning", "reasoning_content"])
def test_reasoning_is_checked(tmp_path: Path, field: str) -> None:

    guard, _ = guarded(tmp_path)
    text = sse(delta(**{field: "Atlantis is the answer."}))

    assert passed_on(guard, text) == [BLOCKED]


def test_keep_alive_comments_pass_at_once(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)
    text = ": PROCESSING\n\n" + sse(delta(content="Atlantis is big."))

    assert passed_on(guard, text) == [": PROCESSING\n\n", BLOCKED]


def test_events_without_answer_need_no_classifier(tmp_path: Path) -> None:

    guard, shieldstral = guarded(tmp_path)
    text = sse(delta(role="assistant"), {"choices": [], "usage": {"total_tokens": 3}})

    assert passed_on(guard, text) == [text]
    assert shieldstral.calls == []


# An event that is not JSON ends the stream: fail closed.
def test_invalid_event_ends_the_stream(tmp_path: Path) -> None:

    guard, _ = guarded(tmp_path)

    with pytest.raises(ValidationError):
        passed_on(guard, "data: {not json\n\n")
