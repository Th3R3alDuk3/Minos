from collections.abc import Mapping
from urllib.parse import urlsplit

from httpx2 import AsyncClient, Response

# Header in which the gateway names the LLM API, e.g. https://openrouter.ai/api/v1.
UPSTREAM_HEADER = "x-minos-upstream"

# Not sent on: hop-by-hop headers, headers httpx sets itself, and Minos' own header.
_DROPPED_HEADERS = frozenset({
    "connection",
    "keep-alive",
    "te",
    "transfer-encoding",
    "upgrade",
    "host",
    "content-length",
    "accept-encoding",
    UPSTREAM_HEADER,
})


# The OpenAI-compatible LLM API behind Minos, named by the gateway per request.
class Upstream:

    def __init__(self, http: AsyncClient, hosts: frozenset[str]) -> None:

        self.http = http
        self.hosts = hosts

    # Base URL from the header, or None unless it is HTTP(S) to an allowed host.
    def url(self, headers: Mapping[str, str]) -> str | None:

        url = headers.get(UPSTREAM_HEADER, "")
        parts = urlsplit(url)

        # Without the allowlist, Minos would carry the client's API key to any host.
        if parts.scheme in ("http", "https") and parts.hostname in self.hosts:
            return url.rstrip("/")

        return None

    # The chat sent on unchanged, with the client's headers (API key included).
    async def send(
        self,
        url: str,
        body: bytes,
        headers: Mapping[str, str],
        stream: bool,
    ) -> Response:

        forwarded = {
            name: value
            for name, value in headers.items()
            if name.lower() not in _DROPPED_HEADERS
        }
        request = self.http.build_request(
            "POST",
            f"{url}/chat/completions",
            content=body,
            headers=forwarded,
        )
        # stream=True: the caller reads the answer as it arrives and closes it.
        return await self.http.send(request, stream=stream)
