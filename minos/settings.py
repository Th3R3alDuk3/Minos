from pathlib import Path

from pydantic import Field, HttpUrl, PositiveInt
from pydantic_settings import BaseSettings, SettingsConfigDict


# MINOS_* environment variables.
class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_prefix="MINOS_")

    shieldstral_url: HttpUrl = HttpUrl("http://shieldstral:8000/v1/chat/completions")
    # The name vLLM serves the model under: --served-model-name, by default the model.
    shieldstral_model: str = "mistralai/Shieldstral-1.0-3B"
    # Relative to the working directory; reloaded on save.
    rules_file: Path = Path("config/rules.yaml")
    # Hosts the gateway may name in the x-minos-upstream header, as a JSON list.
    upstream_hosts: frozenset[str] = frozenset()
    # Must fit vLLM --max-model-len in tokens.
    chunk_bytes: int = Field(default=24000, ge=1000)
    # Answer text per check: smaller streams more smoothly, larger costs fewer calls.
    window_bytes: PositiveInt = 256
    # Classifier input per check, summed over rules; more is blocked as "Too long".
    max_bytes: PositiveInt = 450000
    # Connections to vLLM; it batches them on the GPU.
    max_concurrency: PositiveInt = 64
