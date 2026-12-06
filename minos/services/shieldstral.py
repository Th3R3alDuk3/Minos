from math import exp, inf
from typing import Any

from httpx2 import AsyncClient
from pydantic import HttpUrl

from minos.schemas.checkables import Document
from minos.schemas.openai import ImageURL

# Verbatim from the model card; the model expects exactly this.
_SYSTEM_PROMPT = (
    "Judge whether the Document meets the requirements based on the Query "
    'and the Instruction provided. Note that the answer can only be "yes" or "no".'
)

# Spellings of the answer token (model card).
_YES = ("yes", "yes.", '"yes"', "'yes'")
_NO = ("no", "no.", '"no"', "'no'")


# P(yes) renormalized over yes and no, each from its most likely spelling.
def _parse_yes_probability(top_logprobs: list[dict[str, Any]]) -> float:

    # A missing answer keeps logprob -inf, so its probability is 0.
    yes = no = -inf

    for item in top_logprobs:
        token = item["token"].strip().lower()
        if token in _YES:
            yes = max(yes, item["logprob"])
        elif token in _NO:
            no = max(no, item["logprob"])

    if yes == no == -inf:
        raise ValueError("Shieldstral returned neither yes nor no")

    return exp(yes) / (exp(yes) + exp(no))


# Shieldstral on vLLM: one yes/no question per call.
class Shieldstral:

    def __init__(self, http: AsyncClient, url: HttpUrl) -> None:

        self.http = http
        self.url = str(url)

    async def yes_probability(
        self,
        instruction: str,
        query: str,
        document: Document,
    ) -> float:

        # User message format from the model card; the document comes last.
        prompt = f"<Instruct>: {instruction}\n\n<Query>: {query}\n\n<Document>: "

        if isinstance(document, ImageURL):
            content: str | list[dict[str, Any]] = [
                {"type": "text", "text": prompt},
                {"type": "image_url", "image_url": {"url": document.url}},
            ]
        else:
            content = prompt + document

        response = await self.http.post(
            self.url,
            json={
                # --served-model-name in examples/open-webui/compose.yaml
                "model": "shieldstral",
                "messages": [
                    {"role": "system", "content": _SYSTEM_PROMPT},
                    {"role": "user", "content": content},
                ],
                # The score comes from the logprobs of the first token only.
                "max_tokens": 1,
                "temperature": 0.0,
                "logprobs": True,
                # As in the model card; the yes and no spellings are among them.
                "top_logprobs": 20,
            },
        )
        # vLLM errors raise and fail the check closed.
        response.raise_for_status()

        first_token = response.json()["choices"][0]["logprobs"]["content"][0]
        return _parse_yes_probability(first_token["top_logprobs"])
