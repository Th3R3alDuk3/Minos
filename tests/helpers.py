from asyncio import run
from collections.abc import Callable, Mapping
from json import dumps

import pytest
from httpx2 import AsyncClient
from pydantic import HttpUrl

from minos.schemas.checkables import Checkable, Document
from minos.schemas.rules import Phase
from minos.services.guard import Guard
from minos.services.rules import RulesStore
from minos.services.shieldstral import Shieldstral
from minos.settings import Settings

Classify = Callable[[str, Document], float]

IMAGE = "data:image/png;base64,abc"


def system(text: str) -> dict:
    return {"role": "system", "content": text}


def user(content: str | list[dict]) -> dict:
    return {"role": "user", "content": content}


def assistant(text: str | None, *calls: tuple[str, str]) -> dict:
    return {
        "role": "assistant",
        "content": text,
        "tool_calls": [
            {
                "id": name,
                "type": "function",
                "function": {"name": name, "arguments": arguments},
            }
            for name, arguments in calls
        ],
    }


def tool(text: str) -> dict:
    return {"role": "tool", "tool_call_id": "1", "content": text}


def delta(**fields: object) -> dict:
    return {"choices": [{"index": 0, "delta": fields}]}


def call_delta(index: int, arguments: str, name: str | None = None) -> dict:

    function = {"name": name, "arguments": arguments}
    return delta(tool_calls=[{"index": index, "function": function}])


def sse(*chunks: dict) -> str:

    events = [f"data: {dumps(chunk)}\n\n" for chunk in chunks]
    return "".join(events) + "data: [DONE]\n\n"


def answer(text: str | None, *calls: tuple[str, str]) -> dict:
    return {"choices": [{"index": 0, "message": assistant(text, *calls)}]}


def text_part(text: str) -> dict:
    return {"type": "text", "text": text}


def image_part(url: str = IMAGE) -> dict:
    return {"type": "image_url", "image_url": {"url": url}}


def cases(table: Mapping[str, object]) -> list:
    return [
        pytest.param(value, id=name)
        for name, value in table.items()
    ]


def scoring(value: float) -> Classify:

    def classify(query: str, document: Document) -> float:
        return value

    return classify


HARMLESS = scoring(0.0)


class FakeShieldstral:

    def __init__(self, classify: Classify = HARMLESS) -> None:

        self.classify = classify
        self.calls: list[tuple[str, Document]] = []
        self.instructions: list[str] = []

    async def yes_probability(
        self,
        instruction: str,
        query: str,
        document: Document,
    ) -> float:

        self.calls.append((query, document))
        self.instructions.append(instruction)
        return self.classify(query, document)


def evaluate_live(
    url: str,
    rules_store: RulesStore,
    phase: Phase,
    checkables: list[Checkable],
) -> str | None:

    async def evaluate() -> str | None:
        async with AsyncClient(timeout=120) as http:
            model = Settings().shieldstral_model
            shieldstral = Shieldstral(http, HttpUrl(url), model)
            guard = Guard(
                shieldstral, rules_store, chunk_bytes=24000, max_bytes=450_000
            )
            return await guard.evaluate(phase, checkables)

    return run(evaluate())
