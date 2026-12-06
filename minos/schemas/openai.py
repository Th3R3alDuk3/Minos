from typing import Any, Literal

from pydantic import BaseModel, Field


class ImageURL(BaseModel):
    # data: URLs only: vLLM would fetch any other URL from inside the network (SSRF).
    url: str = Field(pattern=r"^data:")


class ContentPart(BaseModel):
    # Other types (e.g. "input_audio") get 422 instead of passing unchecked.
    type: Literal["text", "image_url"]
    text: str = ""
    image_url: ImageURL | None = None


class FunctionCall(BaseModel):
    name: str
    arguments: str


class ToolCall(BaseModel):
    # Other types (e.g. "custom") get 422: their input would pass unchecked.
    type: Literal["function"]
    function: FunctionCall


class ChatMessage(BaseModel):
    # Other roles (e.g. "developer") get 422 instead of passing unchecked.
    role: Literal["system", "user", "assistant", "tool"]
    content: str | list[ContentPart] | None = None
    tool_calls: list[ToolCall] = Field(default_factory=list)
    # Legacy function calling gets 422 instead of passing unchecked; SDKs echo null.
    function_call: None = None


# Only the checked fields; the body is sent on unchanged.
class ChatRequest(BaseModel):
    messages: list[ChatMessage]
    # Both steer the model like a system prompt and are checked as "system".
    # null is sent by some clients for no tools.
    tools: list[dict[str, Any]] | None = None
    response_format: dict[str, Any] | None = None
    # Legacy function calling gets 422 instead of passing unchecked.
    functions: None = None
    stream: bool = False


class AnswerText(BaseModel):
    content: str | None = None
    # "reasoning" from OpenRouter and vLLM, "reasoning_content" from DeepSeek;
    # OpenRouter's "reasoning_details" repeat "reasoning" and are not read.
    reasoning: str | None = None
    reasoning_content: str | None = None


class ResponseMessage(AnswerText):
    tool_calls: list[ToolCall] = Field(default_factory=list)


class Choice(BaseModel):
    message: ResponseMessage


class ChatResponse(BaseModel):
    choices: list[Choice] = Field(default_factory=list)


class FunctionDelta(BaseModel):
    name: str | None = None
    arguments: str | None = None


# One part of a streamed tool call; the parts of one call share its index.
class ToolCallDelta(BaseModel):
    index: int = 0
    function: FunctionDelta = Field(default_factory=FunctionDelta)


class Delta(AnswerText):
    tool_calls: list[ToolCallDelta] | None = None


class ChunkChoice(BaseModel):
    delta: Delta = Field(default_factory=Delta)


class ChatChunk(BaseModel):
    choices: list[ChunkChoice] = Field(default_factory=list)


class ErrorDetail(BaseModel):
    message: str
    type: str


# Blocks and Minos' own errors; Open WebUI shows the message.
class ErrorResponse(BaseModel):
    error: ErrorDetail
