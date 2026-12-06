from dataclasses import dataclass
from typing import Literal

from minos.schemas.openai import ImageURL

# Parts of a chat a rule can check (rule "targets").
Target = Literal["system", "prompt", "image", "tool_call", "tool_result", "response"]

# What Shieldstral judges: a text or an image.
Document = str | ImageURL


@dataclass(frozen=True, slots=True)
class Checkable:
    target: Target
    document: Document
    # Only new checkables reach the classifier; keywords check all.
    new: bool
    # Oldest first; read by rules with context.
    earlier_prompts: tuple[str, ...] = ()
