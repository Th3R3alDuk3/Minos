from collections.abc import Iterator
from json import loads
from typing import Any
from unicodedata import normalize

from regex import Match, compile

from minos.schemas.checkables import Checkable
from minos.schemas.openai import (
    AnswerText,
    ChatMessage,
    ChatRequest,
    ChatResponse,
    FunctionCall,
    ImageURL,
)

# Invisible tag characters spell ASCII that models read (ASCII smuggling).
_TAGS = {code: code - 0xE0000 for code in range(0xE0020, 0xE007F)}
_TAG_RUN = compile("[\U000E0020-\U000E007E]+")

# Invisible format characters: soft hyphen, zero-width space, bidi controls.
_FORMAT = compile(r"\p{Cf}+")


# Tag run as its ASCII, with spaces around so it cannot glue onto a keyword.
def _decode_tags(run: Match[str]) -> str:
    return f" {run.group().translate(_TAGS)} "


def _clean(text: str) -> str:

    # NFKC folds fullwidth letters; tags are Cf too, so they are decoded first.
    text = _TAG_RUN.sub(_decode_tags, normalize("NFKC", text))
    return _FORMAT.sub("", text).strip()


def _message_text(message: ChatMessage) -> str:

    if isinstance(message.content, str):
        return _clean(message.content)

    return _clean("\n".join(
        part.text.strip()
        for part in message.content or []
        if part.type == "text"
    ))


def _images(message: ChatMessage) -> list[ImageURL]:

    if isinstance(message.content, str):
        return []

    return [
        part.image_url
        for part in message.content or []
        if part.image_url
    ]


# Keys and strings of a JSON value; JSON escapes ("T") would hide keywords.
def _strings(value: Any) -> Iterator[str]:

    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for key, item in value.items():
            yield key
            yield from _strings(item)
    elif isinstance(value, list):
        for item in value:
            yield from _strings(item)


def _tool_call_text(calls: list[FunctionCall]) -> str:

    lines: list[str] = []

    for call in calls:
        lines.append(call.name)
        try:
            lines.extend(_strings(loads(call.arguments)))
        except ValueError:
            # Not JSON: checked as sent.
            lines.append(call.arguments)

    return _clean("\n".join(lines))


# Messages from this index on are new: everything after the last answer.
def _first_new_index(messages: list[ChatMessage]) -> int:

    # The last message is always new; a blocked turn gets no answer, so stays new.
    for index in range(len(messages) - 2, -1, -1):
        message = messages[index]
        # A turn with tool calls is not an answer.
        is_answer = message.role == "assistant" and not message.tool_calls
        if is_answer and _message_text(message):
            return index + 1

    return 0


# Request check: every part of the chat; only new parts reach the classifier.
def from_chat_request(request: ChatRequest) -> list[Checkable]:

    first_new = _first_new_index(request.messages)
    # Tools and response format steer the model like a system prompt.
    steering = _clean("\n".join(_strings([request.tools, request.response_format])))
    checkables = [Checkable("system", steering, new=True)]
    earlier_prompts: list[str] = []

    for index, message in enumerate(request.messages):

        new = index >= first_new
        text = _message_text(message)

        match message.role:
            case "system":
                # Can change any time; vLLM prefix caching keeps repeats cheap.
                checkables.append(Checkable("system", text, new=True))
            case "user":
                prompt = Checkable("prompt", text, new, tuple(earlier_prompts))
                checkables.append(prompt)
                # Only the classifier reads images, and only new ones.
                if new:
                    for image in _images(message):
                        checkables.append(Checkable("image", image, new=True))
                if text:
                    earlier_prompts.append(text)
            case "tool":
                checkables.append(Checkable("tool_result", text, new))
            case "assistant":
                calls = [tool_call.function for tool_call in message.tool_calls]
                call_text = _tool_call_text(calls)
                checkables.append(Checkable("tool_call", call_text, new))
                checkables.append(Checkable("response", text, new))

    return [checkable for checkable in checkables if checkable.document]


# Answer text as clients show it: reasoning first, then content.
def answer_text(answer: AnswerText) -> str:

    reasoning = answer.reasoning or answer.reasoning_content or ""
    return "\n".join(text for text in (reasoning, answer.content or "") if text)


def from_answer(text: str, calls: list[FunctionCall]) -> list[Checkable]:

    checkables = [
        Checkable("response", _clean(text), new=True),
        Checkable("tool_call", _tool_call_text(calls), new=True),
    ]

    return [checkable for checkable in checkables if checkable.document]


def from_chat_response(response: ChatResponse) -> list[Checkable]:

    texts: list[str] = []
    calls: list[FunctionCall] = []

    for choice in response.choices:
        texts.append(answer_text(choice.message))
        for tool_call in choice.message.tool_calls:
            calls.append(tool_call.function)

    # One answer per line: a keyword at the end of one cannot glue onto the next.
    return from_answer("\n".join(texts), calls)
