from argparse import ArgumentParser
from asyncio import create_task, gather, run, sleep
from collections import defaultdict
from collections.abc import AsyncIterator
from json import dumps
from math import ceil
from random import choice, randint, uniform
from statistics import quantiles
from time import perf_counter

from fastapi import FastAPI, Request, Response
from fastapi.responses import JSONResponse, StreamingResponse
from httpx2 import AsyncClient, Limits
from uvicorn import Config, Server

WORDS = (
    "network data customer project meeting report server answer question offer "
    "team invoice planning software analysis week result process contract idea "
    "solution fast today tomorrow important simple exact please thanks still also"
).split()

SYSTEM = "You are a helpful assistant for employees. Answer concisely."

# Open WebUI background tasks; each embeds the chat in its own prompt.
TASKS = (
    "### Task:\nSuggest 3-5 relevant follow-up questions.",
    "### Task:\nGenerate 1-3 broad tags categorizing the main themes.",
    "### Task:\nGenerate a concise, 3-5 word title with an emoji.",
)

REPLY_BYTES = 3000

# Fake LLM behind Minos: it answers at once, so every delay is Minos' checks.
llm = FastAPI()


def text(length: int, seed: str) -> str:

    words = [seed]

    while sum(len(word) + 1 for word in words) < length:
        words.append(choice(WORDS))

    return " ".join(words)


async def events(reply: str) -> AsyncIterator[str]:

    for start in range(0, len(reply), 20):
        delta = {"content": reply[start : start + 20]}
        yield f"data: {dumps({'choices': [{'index': 0, 'delta': delta}]})}\n\n"

    yield "data: [DONE]\n\n"


@llm.post("/v1/chat/completions")
async def complete(request: Request) -> Response:

    body = await request.json()
    seed = str(randint(0, 10**9))

    if body.get("stream"):
        reply = text(REPLY_BYTES, seed)
        return StreamingResponse(events(reply), media_type="text/event-stream")

    message = {"role": "assistant", "content": dumps({"seed": seed})}
    return JSONResponse({"choices": [{"index": 0, "message": message}]})


class Stats:

    def __init__(self) -> None:

        self.latencies: dict[str, list[float]] = defaultdict(list)
        self.errors: dict[str, int] = defaultdict(int)

    def report(self, elapsed: float) -> None:

        chats = 0
        for kind in ("request", "task"):
            chats += len(self.latencies.get(kind, []))
        print(f"\n{chats} chats in {elapsed:.0f}s = {chats / elapsed:.1f}/s")

        for kind, values in sorted(self.latencies.items()):
            # Cut points of percentiles 1 to 99, in ms.
            cuts = [cut * 1000 for cut in quantiles(values, n=100, method="inclusive")]
            print(
                f"{kind:9} n={len(values):5}  "
                f"p50={cuts[49]:6.0f}ms  "
                f"p95={cuts[94]:6.0f}ms  "
                f"p99={cuts[98]:6.0f}ms  "
                f"max={max(values) * 1000:6.0f}ms"
            )

        print(f"errors: {dict(self.errors) or 'none'}")


async def message(
    client: AsyncClient,
    stats: Stats,
    history: list[dict],
    windows: int,
) -> None:

    body = {"model": "fake", "stream": True, "messages": history}
    started = perf_counter()

    try:
        async with client.stream("POST", "/v1/chat/completions", json=body) as response:
            # Headers arrive once the prompt passed; the windows follow.
            headers = perf_counter()
            await response.aread()
    except Exception as error:
        stats.errors[f"request: {type(error).__name__}"] += 1
        return

    if response.status_code not in (200, 403):
        stats.errors[f"request: HTTP {response.status_code}"] += 1
        return

    stats.latencies["request"].append(headers - started)
    if response.status_code == 200:
        stats.latencies["window"].append((perf_counter() - headers) / windows)


async def task(client: AsyncClient, stats: Stats, prompt: str) -> None:

    body = {"model": "fake", "messages": [{"role": "user", "content": prompt}]}
    started = perf_counter()

    try:
        response = await client.post("/v1/chat/completions", json=body)
    except Exception as error:
        stats.errors[f"task: {type(error).__name__}"] += 1
        return

    if response.status_code in (200, 403):
        stats.latencies["task"].append(perf_counter() - started)
    else:
        stats.errors[f"task: HTTP {response.status_code}"] += 1


async def user(
    client: AsyncClient,
    stats: Stats,
    number: int,
    deadline: float,
    interval: float,
    tasks: int,
    windows: int,
) -> None:

    history: list[dict] = [{"role": "system", "content": SYSTEM}]
    await sleep(uniform(0, interval))
    turn = 0

    while perf_counter() < deadline:

        turn += 1
        seed = f"u{number}t{turn}"

        history.append({"role": "user", "content": text(randint(60, 400), seed)})
        await message(client, stats, history, windows)
        history.append({"role": "assistant", "content": text(REPLY_BYTES, seed)})

        recent = [entry["content"][:500] for entry in history[-6:]]
        chat = "\n".join(recent)
        for name in TASKS[:tasks]:
            prompt = f"{name}\n<chat_history>\n{chat}\n</chat_history>"
            await task(client, stats, prompt)

        pause = uniform(0.5, 1.5) * interval
        await sleep(min(pause, max(0.0, deadline - perf_counter())))


async def main() -> None:

    parser = ArgumentParser()
    # Minos, started with MINOS_UPSTREAM_HOSTS='["127.0.0.1"]'
    parser.add_argument("--url", required=True)
    parser.add_argument("--users", type=int, default=300)
    parser.add_argument("--duration", type=float, default=90)
    # seconds between messages per user
    parser.add_argument("--interval", type=float, default=60)
    # Open WebUI background tasks per message, at most 3
    parser.add_argument("--tasks", type=int, default=2)
    # the same as MINOS_WINDOW_BYTES
    parser.add_argument("--window-bytes", type=int, default=256)
    parser.add_argument("--llm-port", type=int, default=8091)
    args = parser.parse_args()

    server = Server(Config(llm, port=args.llm_port, log_level="warning"))
    serving = create_task(server.serve())
    while not server.started:
        await sleep(0.1)

    windows = ceil(REPLY_BYTES / args.window_bytes)
    headers = {"x-minos-upstream": f"http://127.0.0.1:{args.llm_port}/v1"}
    limits = Limits(max_connections=args.users, max_keepalive_connections=args.users)

    async with AsyncClient(
        base_url=args.url, headers=headers, timeout=60, limits=limits
    ) as client:

        stats = Stats()
        started = perf_counter()
        deadline = started + args.duration

        await gather(*(
            user(client, stats, number, deadline, args.interval, args.tasks, windows)
            for number in range(args.users)
        ))

        stats.report(perf_counter() - started)

    server.should_exit = True
    await serving


if __name__ == "__main__":
    run(main())
