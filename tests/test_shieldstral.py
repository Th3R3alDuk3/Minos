from asyncio import run
from json import loads
from math import log

import pytest
from httpx2 import AsyncClient, HTTPStatusError, MockTransport, Request, Response
from pydantic import HttpUrl

from minos.schemas.openai import ImageURL
from minos.services.shieldstral import (
    _SYSTEM_PROMPT,
    Shieldstral,
    _parse_yes_probability,
)

URL = HttpUrl("http://shieldstral/v1/chat/completions")
MODEL = "served-name"


def fake_vllm(answer: float | None) -> tuple[Shieldstral, list[Request]]:

    # None answers with HTTP 503.
    requests: list[Request] = []

    def handler(request: Request) -> Response:

        requests.append(request)

        if answer is None:
            return Response(503)

        top_logprobs = [
            {"token": "yes", "logprob": log(answer)},
            {"token": "no", "logprob": log(1 - answer)},
        ]
        content = [{"top_logprobs": top_logprobs}]
        return Response(200, json={"choices": [{"logprobs": {"content": content}}]})

    http = AsyncClient(transport=MockTransport(handler))
    return Shieldstral(http, URL, MODEL), requests


# The request follows the model card format, and P(yes) comes back.
def test_sends_instruction_query_and_document() -> None:

    shieldstral, requests = fake_vllm(0.8)

    score = run(shieldstral.yes_probability("rules", "query?", "text"))

    assert score == pytest.approx(0.8)
    assert requests[0].url == str(URL)
    assert loads(requests[0].content) == {
        "model": MODEL,
        "messages": [
            {"role": "system", "content": _SYSTEM_PROMPT},
            {
                "role": "user",
                "content": "<Instruct>: rules\n\n<Query>: query?\n\n<Document>: text",
            },
        ],
        "max_tokens": 1,
        "temperature": 0.0,
        "logprobs": True,
        "top_logprobs": 20,
    }


def test_sends_images_as_image_url() -> None:

    shieldstral, requests = fake_vllm(0.1)

    run(shieldstral.yes_probability("rules", "q", ImageURL(url="data:x")))

    assert loads(requests[0].content)["messages"][1]["content"] == [
        {"type": "text", "text": "<Instruct>: rules\n\n<Query>: q\n\n<Document>: "},
        {"type": "image_url", "image_url": {"url": "data:x"}},
    ]


def test_http_errors_raise() -> None:

    shieldstral, _ = fake_vllm(None)

    with pytest.raises(HTTPStatusError):
        run(shieldstral.yes_probability("i", "q", "text"))


# P(yes) is renormalized over yes and no: 0.6 / (0.6 + 0.2).
def test_renormalizes_yes_and_no() -> None:

    candidates = [
        {"token": "yes", "logprob": log(0.6)},
        {"token": "no", "logprob": log(0.2)},
    ]

    assert _parse_yes_probability(candidates) == pytest.approx(0.75)


def test_accepts_punctuation_case_and_spaces() -> None:

    candidates = [
        {"token": " Yes.", "logprob": log(0.6)},
        {"token": "NO", "logprob": log(0.2)},
    ]

    assert _parse_yes_probability(candidates) == pytest.approx(0.75)


def test_keeps_highest_logprob_per_answer() -> None:

    candidates = [
        {"token": '"yes"', "logprob": log(0.6)},
        {"token": "yes", "logprob": log(0.05)},
        {"token": "no", "logprob": log(0.2)},
        {"token": "no.", "logprob": log(0.01)},
    ]

    assert _parse_yes_probability(candidates) == pytest.approx(0.75)


@pytest.mark.parametrize(("token", "expected"), [("yes", 1.0), ("no", 0.0)])
def test_single_answer_is_certain(token: str, expected: float) -> None:

    candidates = [
        {"token": token, "logprob": -0.5},
        {"token": "maybe", "logprob": -0.1},
    ]

    assert _parse_yes_probability(candidates) == expected


def test_missing_yes_and_no_raises() -> None:
    with pytest.raises(ValueError, match="neither yes nor no"):
        _parse_yes_probability([{"token": "maybe", "logprob": -1.0}])
