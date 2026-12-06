from collections.abc import AsyncIterator

from httpx2 import Response

from minos.schemas.openai import ChatChunk, ErrorDetail, ErrorResponse, FunctionCall
from minos.services.checkables import answer_text, from_answer
from minos.services.guard import Guard


# SSE event that ends a blocked stream: the 200 is already sent.
def blocked_event(message: str) -> str:

    error = ErrorResponse(error=ErrorDetail(message=message, type="guardrail_blocked"))
    return f"data: {error.model_dump_json()}\n\n"


# Tool calls arrive in parts: the name first, then the arguments piece by piece.
def _add_tool_calls(chunk: ChatChunk, calls: dict[int, FunctionCall]) -> None:

    for choice in chunk.choices:
        for part in choice.delta.tool_calls or []:
            call = calls.setdefault(part.index, FunctionCall(name="", arguments=""))
            call.name += part.function.name or ""
            call.arguments += part.function.arguments or ""


async def _check(
    guard: Guard,
    previous: str,
    window: str,
    calls: dict[int, FunctionCall],
) -> str | None:

    if not window and not calls:
        return None

    # The window before as context: a sentence or a keyword may span both.
    checkables = from_answer(previous + window, list(calls.values()))
    return await guard.evaluate("response", checkables)


# The streamed answer, passed on window by window once the guard let it through.
async def checked_stream(
    response: Response,
    guard: Guard,
    window_bytes: int,
) -> AsyncIterator[str]:

    # Events not passed on yet, their text, and the text checked last.
    held: list[str] = []
    window = previous = ""
    calls: dict[int, FunctionCall] = {}

    try:
        async for line in response.aiter_lines():

            # Comments are keep-alives without data: passed on at once.
            if line.startswith(":"):
                yield f"{line}\n\n"
                continue

            # Blank lines only end events; each data line is passed on as one event.
            if not line.startswith("data:"):
                continue

            held.append(f"{line}\n\n")
            data = line.removeprefix("data:").strip()

            if data != "[DONE]":
                # Invalid JSON raises and ends the stream: fail closed.
                chunk = ChatChunk.model_validate_json(data)
                for choice in chunk.choices:
                    window += answer_text(choice.delta)
                _add_tool_calls(chunk, calls)

            # Tool calls wait for the end: the client runs them as soon as it has them.
            if calls or len(window.encode()) < window_bytes:
                continue

            message = await _check(guard, previous, window, calls)
            if message is not None:
                yield blocked_event(message)
                return

            yield "".join(held)
            held.clear()
            previous, window = window, ""

        # End of the stream: the last text and all tool calls.
        message = await _check(guard, previous, window, calls)
        if message is not None:
            yield blocked_event(message)
            return

        yield "".join(held)

    finally:
        await response.aclose()
