from asyncio import Event, create_task
from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager
from logging import INFO, WARNING, basicConfig, getLogger
from typing import Annotated

from fastapi import Depends, FastAPI, Request, Response
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse, StreamingResponse
from httpx2 import AsyncClient, Limits, Timeout, TransportError

from minos.schemas.openai import ChatRequest, ChatResponse, ErrorDetail, ErrorResponse
from minos.services.checkables import from_chat_request, from_chat_response
from minos.services.guard import Guard
from minos.services.rules import RulesStore
from minos.services.shieldstral import Shieldstral
from minos.services.stream import checked_stream
from minos.services.upstream import UPSTREAM_HEADER, Upstream
from minos.settings import Settings


@asynccontextmanager
async def lifespan(_: FastAPI) -> AsyncGenerator[dict[str, object]]:

    settings = Settings()
    basicConfig(level=INFO, format="%(levelname)s: %(message)s")
    # Minos' own lines only: httpx2 logs every HTTP call, watchfiles every change.
    getLogger("httpx2").setLevel(WARNING)
    getLogger("watchfiles").setLevel(WARNING)

    # Invalid rules stop the start.
    rules_store = RulesStore(settings.rules_file)

    shieldstral_limits = Limits(
        max_connections=settings.max_concurrency,
        max_keepalive_connections=settings.max_concurrency,
    )
    # No limit: the gateway limits concurrency, and a queue here would stall streams.
    llm_limits = Limits(max_connections=None, max_keepalive_connections=None)

    async with (
        # A hanging vLLM call fails after 15 s: fail closed.
        AsyncClient(timeout=15, limits=shieldstral_limits) as shieldstral_http,
        # Models may think for minutes before the first token.
        AsyncClient(timeout=Timeout(300, connect=10), limits=llm_limits) as llm_http,
    ):
        shieldstral = Shieldstral(
            shieldstral_http, settings.shieldstral_url, settings.shieldstral_model
        )
        guard = Guard(
            shieldstral, rules_store, settings.chunk_bytes, settings.max_bytes
        )
        upstream = Upstream(llm_http, settings.upstream_hosts)

        stop_watching = Event()
        watching = create_task(rules_store.watch(stop_watching))
        # Lifespan state: dependencies below read it from request.state.
        yield {"settings": settings, "guard": guard, "upstream": upstream}
        stop_watching.set()
        await watching


app = FastAPI(
    title="Minos",
    lifespan=lifespan,
)


# Lifespan state as dependencies, so tests can put a fake LLM behind Minos.
def get_settings(request: Request) -> Settings:
    return request.state.settings


def get_guard(request: Request) -> Guard:
    return request.state.guard


def get_upstream(request: Request) -> Upstream:
    return request.state.upstream


def error(message: str, error_type: str, status_code: int) -> JSONResponse:

    body = ErrorResponse(error=ErrorDetail(message=message, type=error_type))
    return JSONResponse(body.model_dump(), status_code)


# Invalid chats, and fields Minos could not check (schemas/openai.py), get 422.
@app.exception_handler(RequestValidationError)
async def invalid_chat(_: Request, exception: RequestValidationError) -> JSONResponse:

    problems = []
    for problem in exception.errors():
        where = ".".join(str(part) for part in problem["loc"])
        problems.append(f"{where}: {problem['msg']}")

    return error("; ".join(problems), "invalid_request_error", 422)


# Shieldstral down or another error: fail closed. Starlette re-raises, so it is logged.
@app.exception_handler(Exception)
async def guard_failed(_: Request, exception: Exception) -> JSONResponse:

    message = "Minos could not check the chat, so it is blocked."
    return error(message, "server_error", 500)


@app.post("/v1/chat/completions")
async def chat_completions(
    chat: ChatRequest,
    request: Request,
    settings: Annotated[Settings, Depends(get_settings)],
    guard: Annotated[Guard, Depends(get_guard)],
    upstream: Annotated[Upstream, Depends(get_upstream)],
) -> Response:

    url = upstream.url(request.headers)
    if url is None:
        message = f"{UPSTREAM_HEADER} is missing or names a host that is not allowed"
        return error(message, "invalid_request_error", 400)

    block_message = await guard.evaluate("request", from_chat_request(chat))
    if block_message is not None:
        return error(block_message, "guardrail_blocked", 403)

    try:
        response = await upstream.send(
            url, await request.body(), request.headers, chat.stream
        )
    except TransportError as exception:
        return error(f"LLM API unreachable: {exception!r}", "upstream_error", 502)

    # Errors go back as they are; they hold no answer to check.
    if response.status_code != 200:
        return Response(
            await response.aread(),
            response.status_code,
            media_type=response.headers.get("content-type"),
        )

    if chat.stream:
        return StreamingResponse(
            checked_stream(response, guard, settings.window_bytes),
            media_type="text/event-stream",
        )

    answer = ChatResponse.model_validate_json(response.content)
    block_message = await guard.evaluate("response", from_chat_response(answer))
    if block_message is not None:
        return error(block_message, "guardrail_blocked", 403)

    return Response(response.content, media_type="application/json")
