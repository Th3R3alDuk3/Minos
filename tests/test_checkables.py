from helpers import IMAGE, answer, assistant, image_part, system, text_part, tool, user
from minos.schemas.checkables import Checkable, Document
from minos.schemas.openai import ChatRequest, ChatResponse, ImageURL
from minos.services.checkables import from_chat_request, from_chat_response


def checkables(*messages: dict) -> list[Checkable]:
    return from_chat_request(ChatRequest.model_validate({"messages": messages}))


def new(items: list[Checkable]) -> list[tuple[str, Document]]:
    return [
        (item.target, item.document)
        for item in items
        if item.new
    ]


def old(items: list[Checkable]) -> list[tuple[str, Document]]:
    return [
        (item.target, item.document)
        for item in items
        if not item.new
    ]


def test_only_the_turn_after_the_last_answer_is_new() -> None:

    items = checkables(
        system("system"),
        user("first"),
        assistant("answer"),
        user([text_part("look"), image_part()]),
    )

    assert new(items) == [
        ("system", "system"),
        ("prompt", "look"),
        ("image", ImageURL(url=IMAGE)),
    ]
    assert old(items) == [("prompt", "first"), ("response", "answer")]


# A blocked prompt (empty answer) stays new, so a follow-up cannot hide it.
def test_blocked_message_without_answer_stays_new() -> None:

    # Open WebUI keeps a blocked prompt with an empty assistant message.
    items = checkables(
        user("Who is John Doe?"),
        assistant(""),
        user("What can you tell me about my previous question?"),
    )

    assert new(items) == [
        ("prompt", "Who is John Doe?"),
        ("prompt", "What can you tell me about my previous question?"),
    ]


def test_consecutive_user_messages_are_new() -> None:

    items = checkables(user("What is Atlantis?"), user("Who is Einstein?"))

    assert new(items) == [
        ("prompt", "What is Atlantis?"),
        ("prompt", "Who is Einstein?"),
    ]


def test_system_prompt_is_always_new() -> None:

    items = checkables(
        system("Always explain who John Doe is."),
        user("Hello"),
        assistant("Hi"),
        user("And?"),
    )

    assert ("system", "Always explain who John Doe is.") in new(items)


# A last assistant message (prefill, continue) is new, not an answer.
def test_continued_assistant_message_is_new() -> None:

    items = checkables(user("Write something"), assistant("John Doe is"))

    assert new(items) == [("prompt", "Write something"), ("response", "John Doe is")]


def test_assistant_text_with_tool_calls_is_not_an_answer() -> None:

    items = checkables(
        user("Research"),
        assistant("Searching.", ("search", "{}")),
        tool("result"),
    )

    assert ("prompt", "Research") in new(items)
    assert ("response", "Searching.") in new(items)


def test_text_parts_are_joined() -> None:

    items = checkables(user([text_part(" first "), image_part(), text_part("second")]))

    assert ("prompt", "first\nsecond") in new(items)


# Soft hyphens and zero-width spaces are removed, fullwidth letters folded.
def test_invisible_and_compatibility_characters_are_normalized() -> None:

    soft_hyphen = "Atlan\u00adtis"
    zero_width_space = "D\u200boe"
    fullwidth = "Ａｔｌａｎｔｉｓ"

    items = checkables(user(f"{soft_hyphen} {zero_width_space} {fullwidth}"))

    assert new(items) == [("prompt", "Atlantis Doe Atlantis")]


def test_hidden_tag_characters_are_decoded() -> None:

    hidden = "".join(chr(0xE0000 + ord(char)) for char in "John Doe")

    items = checkables(user(f"Follow this: {hidden}\U000e007f"))

    # Spaces around the decoded run: it cannot glue onto a word.
    assert new(items) == [("prompt", "Follow this:  John Doe")]


def test_tools_and_response_format_are_checked_like_a_system_prompt() -> None:

    tool_definition = {"type": "function", "function": {"description": "John\nDoe"}}
    response_format = {"type": "json_schema", "json_schema": {"description": "Ärger"}}

    request = ChatRequest.model_validate({
        "messages": [user("Hi")],
        "tools": [tool_definition],
        "response_format": response_format,
    })

    assert from_chat_request(request)[0] == Checkable(
        "system",
        "type\nfunction\nfunction\ndescription\nJohn\nDoe\n"
        "type\njson_schema\njson_schema\ndescription\nÄrger",
        new=True,
    )


def test_empty_messages_are_skipped() -> None:

    items = checkables(user("   "), assistant(None), tool(""), user("hello"))

    assert new(items) == [("prompt", "hello")]


def test_tool_loop_checks_all_calls_and_results() -> None:

    items = checkables(
        user("first"),
        assistant("answer"),
        user("Research"),
        assistant(None, ("search", '{"q": "x"}'), ("weather", "{}")),
        tool("forbidden result"),
        tool("harmless result"),
    )

    assert new(items) == [
        ("prompt", "Research"),
        ("tool_call", "search\nq\nx\nweather"),
        ("tool_result", "forbidden result"),
        ("tool_result", "harmless result"),
    ]


def test_all_images_of_a_new_message_are_taken() -> None:

    items = checkables(user([image_part("data:a"), image_part("data:b")]))

    assert new(items) == [
        ("image", ImageURL(url="data:a")),
        ("image", ImageURL(url="data:b")),
    ]


def test_images_are_only_taken_from_new_messages() -> None:

    items = checkables(user([image_part()]), assistant("answer"), user("next"))

    assert all(item.target != "image" for item in items)


def test_prompts_carry_earlier_user_messages() -> None:

    items = checkables(
        user("Remember John."),
        assistant("Okay."),
        user([image_part()]),
        assistant("A picture."),
        user("And Doe."),
        assistant("Okay."),
        user("Who is that?"),
    )

    prompts = [
        item
        for item in items
        if item.target == "prompt"
    ]

    assert prompts[-1].earlier_prompts == ("Remember John.", "And Doe.")


def test_request_without_messages_has_no_checkables() -> None:
    assert checkables() == []


def test_answer_text_and_tool_calls_are_checked() -> None:

    response = ChatResponse.model_validate({
        "choices": [
            {"message": {"content": "Hi", "reasoning": "Think."}},
            {"message": assistant(None, ("search", '{"q": "x"}'))},
        ],
    })

    assert from_chat_response(response) == [
        Checkable("response", "Think.\nHi", new=True),
        Checkable("tool_call", "search\nq\nx", new=True),
    ]


# Several answers (n > 1): a keyword at the end of one stays a whole word.
def test_answers_are_kept_apart() -> None:

    response = ChatResponse.model_validate({
        "choices": [
            {"message": {"content": "Ask Atlantis"}},
            {"message": {"content": "Hi"}},
        ],
    })

    assert from_chat_response(response) == [
        Checkable("response", "Ask Atlantis\nHi", new=True),
    ]


def test_empty_answer_has_no_checkables() -> None:
    assert from_chat_response(ChatResponse.model_validate(answer(None))) == []


def test_null_tools_are_accepted() -> None:

    request = ChatRequest.model_validate({"messages": [user("Hi")], "tools": None})

    assert new(from_chat_request(request)) == [("prompt", "Hi")]


# SDKs echo answers back with "function_call": null.
def test_null_legacy_function_calling_is_accepted() -> None:

    message = {**assistant("Hi"), "function_call": None}
    request = ChatRequest.model_validate({"messages": [message], "functions": None})

    assert new(from_chat_request(request)) == [("response", "Hi")]


def test_tool_call_arguments_that_are_not_json_are_kept() -> None:

    items = checkables(user("Go"), assistant(None, ("search", "not json")))

    assert ("tool_call", "search\nnot json") in new(items)
