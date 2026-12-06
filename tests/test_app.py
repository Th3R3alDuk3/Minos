from collections.abc import Callable, Iterator
from pathlib import Path

import pytest
from fastapi.testclient import TestClient
from httpx2 import AsyncClient, ConnectError, MockTransport, Request, Response
from pydantic import ValidationError

from helpers import answer, delta, image_part, sse, text_part, user
from minos.app import app, get_upstream
from minos.services.upstream import UPSTREAM_HEADER, Upstream

RULES = """
[instructions]
topic = "topic"

[messages]
request = "blocked {rules}"
response = "answer blocked {rules}"

[[rule]]
name = "Atlantis"
mode = "block"
targets = ["prompt", "tool_call", "response"]
keywords = ["Atlantis"]
"""

CLASSIFIER_RULES = RULES + """
[rule.classifier]
instruction = "topic"
threshold = 0.5
context = 0
query = "q"
"""

LLM_URL = "https://llm.test/v1"

Serve = Callable[..., TestClient]


class FakeLLM:

    def __init__(self, response: Response) -> None:

        self.response = response
        self.requests: list[Request] = []

    def __call__(self, request: Request) -> Response:

        self.requests.append(request)
        return self.response


def answers(text: str, *calls: tuple[str, str]) -> FakeLLM:
    return FakeLLM(Response(200, json=answer(text, *calls)))


def streams(text: str) -> FakeLLM:

    headers = {"content-type": "text/event-stream"}
    return FakeLLM(Response(200, text=text, headers=headers))


def unreachable(request: Request) -> Response:
    raise ConnectError("connection refused")


def chat(*messages: dict, stream: bool = False) -> dict:
    return {"model": "m", "stream": stream, "messages": messages}


STREAMED_CHAT = chat(user("Hi"), stream=True)


@pytest.fixture
def serve(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> Iterator[Serve]:

    def start(
        llm: Callable[[Request], Response] | None = None,
        rules: str = RULES,
        headers: dict[str, str] | None = None,
    ) -> TestClient:

        path = tmp_path / "rules.toml"
        path.write_text(rules, encoding="utf-8")
        monkeypatch.setenv("MINOS_RULES_FILE", str(path))
        # Nothing listens on port 9: every Shieldstral call fails.
        monkeypatch.setenv("MINOS_SHIELDSTRAL_URL", "http://127.0.0.1:9/v1")

        transport = MockTransport(llm or answers("Hi"))
        upstream = Upstream(AsyncClient(transport=transport), frozenset({"llm.test"}))
        app.dependency_overrides[get_upstream] = lambda: upstream

        if headers is None:
            headers = {UPSTREAM_HEADER: LLM_URL, "Authorization": "Bearer key"}
        return TestClient(app, headers=headers, raise_server_exceptions=False)

    yield start
    app.dependency_overrides.clear()


def test_harmless_chat_is_sent_on_unchanged(serve: Serve) -> None:

    llm = answers("Hello")
    body = (
        b'{"model": "m",  "temperature": 0.3, '
        b'"messages": [{"role": "user", "content": "Hi"}]}'
    )

    with serve(llm) as client:
        response = client.post(
            "/v1/chat/completions",
            content=body,
            headers={"content-type": "application/json"},
        )

    assert response.status_code == 200
    assert response.json() == answer("Hello")
    [sent] = llm.requests
    assert str(sent.url) == f"{LLM_URL}/chat/completions"
    assert sent.content == body
    assert sent.headers["authorization"] == "Bearer key"
    assert UPSTREAM_HEADER not in sent.headers


@pytest.mark.parametrize(
    "headers",
    [
        {},
        {UPSTREAM_HEADER: "https://evil.test/v1"},
        {UPSTREAM_HEADER: "ftp://llm.test/v1"},
    ],
    ids=["no header", "host not allowed", "not HTTP"],
)
def test_upstream_must_be_allowed(serve: Serve, headers: dict[str, str]) -> None:

    llm = answers("Hi")

    with serve(llm, headers=headers) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 400
    assert llm.requests == []


def test_no_upstream_is_allowed_by_default(serve: Serve) -> None:

    with serve() as client:
        app.dependency_overrides.clear()
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 400


def test_blocked_chat_never_reaches_the_llm(serve: Serve) -> None:

    llm = answers("Hi")

    with serve(llm) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Atlantis?")))

    assert response.status_code == 403
    assert response.json() == {
        "error": {"message": "blocked Atlantis", "type": "guardrail_blocked"},
    }
    assert llm.requests == []


def test_chat_with_image_is_sent_on(serve: Serve) -> None:

    body = chat(user([text_part("Look"), image_part()]))

    with serve() as client:
        response = client.post("/v1/chat/completions", json=body)

    assert response.status_code == 200


@pytest.mark.parametrize(
    "message",
    [
        {"role": "developer", "content": "x"},
        user([{"type": "input_audio", "input_audio": {"data": "x"}}]),
        user([image_part("http://open-webui:8080/health")]),
        {"role": "assistant", "function_call": {"name": "f", "arguments": "{}"}},
    ],
    ids=[
        "unknown role",
        "unknown content part",
        "image from a URL",
        "legacy function call",
    ],
)
def test_unknown_message_shape_is_rejected(serve: Serve, message: dict) -> None:

    with serve() as client:
        response = client.post("/v1/chat/completions", json=chat(message))

    assert response.status_code == 422
    assert response.json()["error"]["type"] == "invalid_request_error"
    assert "body.messages.0" in response.json()["error"]["message"]


# Legacy function definitions would steer the model unchecked.
def test_legacy_functions_are_rejected(serve: Serve) -> None:

    body = {**chat(user("Hi")), "functions": [{"name": "f", "description": "x"}]}

    with serve() as client:
        response = client.post("/v1/chat/completions", json=body)

    assert response.status_code == 422
    assert "body.functions" in response.json()["error"]["message"]


def test_chat_fails_closed_when_shieldstral_is_down(serve: Serve) -> None:

    llm = answers("Hi")

    with serve(llm, rules=CLASSIFIER_RULES) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 500
    assert response.json()["error"]["type"] == "server_error"
    assert llm.requests == []


def test_llm_errors_are_passed_on(serve: Serve) -> None:

    rate_limited = {"error": {"message": "slow down", "type": "rate_limit"}}
    llm = FakeLLM(Response(429, json=rate_limited))

    with serve(llm) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 429
    assert response.json() == rate_limited


def test_unreachable_llm_gets_502(serve: Serve) -> None:

    with serve(unreachable) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 502


def test_forbidden_answer_is_blocked(serve: Serve) -> None:

    with serve(answers("Atlantis is big.")) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 403
    assert response.json()["error"]["message"] == "answer blocked Atlantis"


def test_forbidden_tool_call_is_blocked(serve: Serve) -> None:

    llm = answers("", ("search", '{"query": "Atlantis"}'))

    with serve(llm) as client:
        response = client.post("/v1/chat/completions", json=chat(user("Hi")))

    assert response.status_code == 403


def test_harmless_stream_passes(serve: Serve) -> None:

    events = sse(delta(role="assistant", content="Hel"), delta(content="lo"))

    with serve(streams(events)) as client:
        response = client.post("/v1/chat/completions", json=STREAMED_CHAT)

    assert response.headers["content-type"].startswith("text/event-stream")
    assert response.text == events


def test_forbidden_stream_ends_with_the_block_message(serve: Serve) -> None:

    events = sse(delta(content="Atlantis is big."))

    with serve(streams(events)) as client:
        response = client.post("/v1/chat/completions", json=STREAMED_CHAT)

    assert "answer blocked Atlantis" in response.text
    assert "is big" not in response.text


# Other endpoints do not exist, so a gateway cannot route around the checks.
def test_other_endpoints_are_not_found(serve: Serve) -> None:

    with serve() as client:
        response = client.post("/v1/embeddings", json={"input": "Atlantis"})

    assert response.status_code == 404


def test_invalid_rules_stop_startup(serve: Serve) -> None:

    rules = RULES.replace('"block"', '"warn"')

    with pytest.raises(ValidationError), serve(rules=rules):
        pass
