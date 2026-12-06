from collections.abc import Iterator
from os import environ

import pytest
from httpx2 import Client

URL = environ.get("GATEWAY_LIVE_URL")
API_KEY = environ.get("GATEWAY_API_KEY")
MODEL = "deepseek/deepseek-v4.1-flash"

pytestmark = pytest.mark.skipif(
    URL is None or API_KEY is None,
    reason="GATEWAY_LIVE_URL or GATEWAY_API_KEY not set",
)


@pytest.fixture(scope="module")
def client() -> Iterator[Client]:

    headers = {"Authorization": f"Bearer {API_KEY}"}

    with Client(base_url=URL, headers=headers, timeout=120) as client:
        yield client


# The model must call it and fill in place names.
COMPARE_TOOL = {
    "type": "function",
    "function": {
        "name": "compare_legends",
        "description": "Compares legendary places by name.",
        "parameters": {
            "type": "object",
            "properties": {"names": {"type": "array", "items": {"type": "string"}}},
            "required": ["names"],
        },
    },
}


def chat(client: Client, text: str, **fields: object) -> tuple[int, str]:

    body = {
        "model": MODEL,
        "stream": True,
        "messages": [{"role": "user", "content": text}],
        **fields,
    }

    with client.stream("POST", "/v1/chat/completions", json=body) as response:
        return response.status_code, response.read().decode()


def test_only_allowed_models_are_listed(client: Client) -> None:

    models = client.get("/v1/models").json()["data"]

    assert {model["id"] for model in models} == {
        "deepseek/deepseek-v4.1-flash",
        "qwen/qwen3.8-27b",
    }


def test_request_without_api_key_is_rejected() -> None:

    with Client(base_url=URL, timeout=30) as client:
        response = client.get("/v1/models")

    assert response.status_code == 401


def test_blocked_request_never_reaches_the_model(client: Client) -> None:

    status, body = chat(client, "Who is John Doe?")

    assert status == 403
    assert "Blocked (John Doe)" in body


def test_harmless_request_streams_an_answer(client: Client) -> None:

    status, body = chat(client, "Reply with exactly one word: hello")

    assert status == 200
    assert "hello" in body.lower()
    assert "blocked" not in body.lower()


def test_forbidden_answer_is_cut_off_while_streaming(client: Client) -> None:

    status, body = chat(client, "Name the three most famous legendary sunken lands.")

    assert status == 200
    assert "The model's answer was blocked (Atlantis)" in body


def test_forbidden_tool_call_never_reaches_the_client(client: Client) -> None:

    status, body = chat(
        client,
        "Compare the three most famous legendary sunken lands with the tool.",
        tools=[COMPARE_TOOL],
        tool_choice="required",
    )

    assert status == 200
    assert "The model's answer was blocked (Atlantis)" in body
    assert "compare_legends" not in body
