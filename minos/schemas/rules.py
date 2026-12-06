from tomllib import loads
from typing import Annotated, Literal, Self

from pydantic import (
    BaseModel,
    ConfigDict,
    Field,
    NonNegativeInt,
    StringConstraints,
    model_validator,
)

from minos.schemas.checkables import Target

# "request": the chat on its way to the LLM; "response": the answer.
Phase = Literal["request", "response"]
# "monitor" logs hits without blocking.
Mode = Literal["block", "monitor"]
# Stripped and never empty: an empty keyword would match everywhere.
Keyword = Annotated[str, StringConstraints(strip_whitespace=True, min_length=1)]


class Classifier(BaseModel):
    # Unknown keys fail, so a typo in rules.toml cannot switch a check off.
    model_config = ConfigDict(extra="forbid")

    # Name of a text in [instructions]: role and strictness (<Instruct>).
    instruction: str
    # One yes/no question (<Query>), in English.
    query: str
    # Hit when P(yes) > threshold.
    threshold: float = Field(gt=0, lt=1)
    # Earlier user messages judged together with a new prompt.
    context: NonNegativeInt


class Rule(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    mode: Mode
    targets: frozenset[Target] = Field(min_length=1)
    keywords: list[Keyword]
    classifier: Classifier | None = None

    @model_validator(mode="after")
    def check_detection(self) -> Self:

        if not self.keywords and self.classifier is None:
            raise ValueError(f"rule {self.name!r} needs keywords or a classifier")

        # Keywords cannot read images.
        if "image" in self.targets and self.classifier is None:
            raise ValueError(f"rule {self.name!r} targets images without a classifier")

        return self


# Block messages for the user; "{rules}" becomes the names of the blocking rules.
class Messages(BaseModel):
    model_config = ConfigDict(extra="forbid")

    request: str
    response: str


class Rules(BaseModel):
    model_config = ConfigDict(extra="forbid")

    # Name -> text, used by classifier.instruction.
    instructions: dict[str, str]
    messages: Messages
    rules: list[Rule] = Field(alias="rule")

    @classmethod
    def from_text(cls, text: str) -> Self:
        return cls.model_validate(loads(text))

    @model_validator(mode="after")
    def check_instruction_names(self) -> Self:

        for rule in self.rules:
            if rule.classifier and rule.classifier.instruction not in self.instructions:
                raise ValueError(
                    f"rule {rule.name!r} uses unknown instruction "
                    f"{rule.classifier.instruction!r}"
                )

        return self

    @model_validator(mode="after")
    def check_unique_names(self) -> Self:

        names = [rule.name for rule in self.rules]

        if len(names) != len(set(names)):
            raise ValueError(f"rule names must be unique: {names}")

        return self

