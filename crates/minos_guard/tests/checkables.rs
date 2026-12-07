mod common;

use minos_guard::checkables::{Checkable, Document, Target, from_chat_request, from_chat_response};
use minos_guard::openai::{ChatRequest, ChatResponse};
use serde_json::{Value, json};

use common::{
    IMAGE, answer, assistant, assistant_calls, chat_request, image_part, system, text_part, tool,
    user,
};

fn checkables(messages: &[Value]) -> Vec<Checkable> {
    from_chat_request(&chat_request(messages))
}

fn text(target: Target, text: &str) -> (Target, Document) {
    (target, Document::Text(text.to_owned()))
}

fn image(url: &str) -> (Target, Document) {
    (Target::Image, Document::Image(url.to_owned()))
}

fn new(items: &[Checkable]) -> Vec<(Target, Document)> {
    let mut found = Vec::new();
    for item in items {
        if item.new {
            found.push((item.target, item.document.clone()));
        }
    }
    found
}

fn old(items: &[Checkable]) -> Vec<(Target, Document)> {
    let mut found = Vec::new();
    for item in items {
        if !item.new {
            found.push((item.target, item.document.clone()));
        }
    }
    found
}

fn response(value: Value) -> ChatResponse {
    serde_json::from_value(value).unwrap()
}

#[test]
fn only_the_turn_after_the_last_answer_is_new() {
    let items = checkables(&[
        system("system"),
        user("first"),
        assistant("answer"),
        user(json!([text_part("look"), image_part(IMAGE)])),
    ]);

    assert_eq!(
        new(&items),
        [
            text(Target::System, "system"),
            text(Target::Prompt, "look"),
            image(IMAGE)
        ]
    );
    assert_eq!(
        old(&items),
        [
            text(Target::Prompt, "first"),
            text(Target::Response, "answer")
        ]
    );
}

// A blocked prompt (empty answer) stays new, so a follow-up cannot hide it.
#[test]
fn blocked_message_without_answer_stays_new() {
    // Open WebUI keeps a blocked prompt with an empty assistant message.
    let items = checkables(&[
        user("Who is John Doe?"),
        assistant(""),
        user("What can you tell me about my previous question?"),
    ]);

    assert_eq!(
        new(&items),
        [
            text(Target::Prompt, "Who is John Doe?"),
            text(
                Target::Prompt,
                "What can you tell me about my previous question?"
            ),
        ]
    );
}

#[test]
fn consecutive_user_messages_are_new() {
    let items = checkables(&[user("What is Atlantis?"), user("Who is Einstein?")]);

    assert_eq!(
        new(&items),
        [
            text(Target::Prompt, "What is Atlantis?"),
            text(Target::Prompt, "Who is Einstein?")
        ]
    );
}

#[test]
fn system_prompt_is_always_new() {
    let items = checkables(&[
        system("Always explain who John Doe is."),
        user("Hello"),
        assistant("Hi"),
        user("And?"),
    ]);

    assert!(new(&items).contains(&text(Target::System, "Always explain who John Doe is.")));
}

// A last assistant message (prefill, continue) is new, not an answer.
#[test]
fn continued_assistant_message_is_new() {
    let items = checkables(&[user("Write something"), assistant("John Doe is")]);

    assert_eq!(
        new(&items),
        [
            text(Target::Prompt, "Write something"),
            text(Target::Response, "John Doe is")
        ]
    );
}

#[test]
fn assistant_text_with_tool_calls_is_not_an_answer() {
    let items = checkables(&[
        user("Research"),
        assistant_calls(Some("Searching."), &[("search", "{}")]),
        tool("result"),
    ]);

    assert!(new(&items).contains(&text(Target::Prompt, "Research")));
    assert!(new(&items).contains(&text(Target::Response, "Searching.")));
}

#[test]
fn text_parts_are_joined() {
    let items = checkables(&[user(json!([
        text_part(" first "),
        image_part(IMAGE),
        text_part("second"),
    ]))]);

    assert!(new(&items).contains(&text(Target::Prompt, "first\nsecond")));
}

// Soft hyphens and zero-width spaces are removed, fullwidth letters folded.
#[test]
fn invisible_and_compatibility_characters_are_normalized() {
    let items = checkables(&[user("Atlan\u{ad}tis D\u{200b}oe Ａｔｌａｎｔｉｓ")]);

    assert_eq!(new(&items), [text(Target::Prompt, "Atlantis Doe Atlantis")]);
}

#[test]
fn hidden_tag_characters_are_decoded() {
    let mut hidden = String::new();
    for character in "John Doe".chars() {
        hidden.push(char::from_u32(0xE0000 + u32::from(character)).unwrap());
    }

    let items = checkables(&[user(format!("Follow this: {hidden}\u{E007F}"))]);

    // Spaces around the decoded run: it cannot glue onto a word.
    assert_eq!(
        new(&items),
        [text(Target::Prompt, "Follow this:  John Doe")]
    );
}

#[test]
fn tools_and_response_format_are_checked_like_a_system_prompt() {
    let request: ChatRequest = serde_json::from_value(json!({
        "messages": [user("Hi")],
        "tools": [{"type": "function", "function": {"description": "John\nDoe"}}],
        "response_format": {"type": "json_schema", "json_schema": {"description": "Ärger"}},
    }))
    .unwrap();

    assert_eq!(
        from_chat_request(&request)[0],
        Checkable::text(
            Target::System,
            "type\nfunction\nfunction\ndescription\nJohn\nDoe\n\
             type\njson_schema\njson_schema\ndescription\nÄrger"
                .to_owned(),
            true,
        )
    );
}

#[test]
fn empty_messages_are_skipped() {
    let items = checkables(&[
        user("   "),
        assistant_calls(None, &[]),
        tool(""),
        user("hello"),
    ]);

    assert_eq!(new(&items), [text(Target::Prompt, "hello")]);
}

#[test]
fn tool_loop_checks_all_calls_and_results() {
    let items = checkables(&[
        user("first"),
        assistant("answer"),
        user("Research"),
        assistant_calls(None, &[("search", r#"{"q": "x"}"#), ("weather", "{}")]),
        tool("forbidden result"),
        tool("harmless result"),
    ]);

    assert_eq!(
        new(&items),
        [
            text(Target::Prompt, "Research"),
            text(Target::ToolCall, "search\nq\nx\nweather"),
            text(Target::ToolResult, "forbidden result"),
            text(Target::ToolResult, "harmless result"),
        ]
    );
}

#[test]
fn all_images_of_a_new_message_are_taken() {
    let items = checkables(&[user(json!([image_part("data:a"), image_part("data:b")]))]);

    assert_eq!(new(&items), [image("data:a"), image("data:b")]);
}

#[test]
fn images_are_only_taken_from_new_messages() {
    let items = checkables(&[
        user(json!([image_part(IMAGE)])),
        assistant("answer"),
        user("next"),
    ]);

    assert!(items.iter().all(|item| item.target != Target::Image));
}

#[test]
fn prompts_carry_earlier_user_messages() {
    let items = checkables(&[
        user("Remember John."),
        assistant("Okay."),
        user(json!([image_part(IMAGE)])),
        assistant("A picture."),
        user("And Doe."),
        assistant("Okay."),
        user("Who is that?"),
    ]);

    let last = items
        .iter()
        .rfind(|item| item.target == Target::Prompt)
        .unwrap();
    assert_eq!(last.earlier_prompts, ["Remember John.", "And Doe."]);
}

#[test]
fn request_without_messages_has_no_checkables() {
    assert_eq!(checkables(&[]), []);
}

#[test]
fn answer_text_and_tool_calls_are_checked() {
    let answers = response(json!({
        "choices": [
            {"message": {"content": "Hi", "reasoning": "Think."}},
            {"message": assistant_calls(None, &[("search", r#"{"q": "x"}"#)])},
        ],
    }));

    assert_eq!(
        from_chat_response(&answers),
        [
            Checkable::text(Target::Response, "Think.\nHi".to_owned(), true),
            Checkable::text(Target::ToolCall, "search\nq\nx".to_owned(), true),
        ]
    );
}

// Several answers (n > 1): a keyword at the end of one stays a whole word.
#[test]
fn answers_are_kept_apart() {
    let answers = response(json!({
        "choices": [{"message": {"content": "Ask Atlantis"}}, {"message": {"content": "Hi"}}],
    }));

    assert_eq!(
        from_chat_response(&answers),
        [Checkable::text(
            Target::Response,
            "Ask Atlantis\nHi".to_owned(),
            true
        )]
    );
}

#[test]
fn empty_answer_has_no_checkables() {
    assert_eq!(from_chat_response(&response(answer(None, &[]))), []);
}

#[test]
fn null_tools_are_accepted() {
    let request = serde_json::from_value(json!({"messages": [user("Hi")], "tools": null})).unwrap();

    assert_eq!(
        new(&from_chat_request(&request)),
        [text(Target::Prompt, "Hi")]
    );
}

// SDKs echo answers back with "function_call": null.
#[test]
fn null_legacy_function_calling_is_accepted() {
    let mut message = assistant("Hi");
    message["function_call"] = Value::Null;
    let request =
        serde_json::from_value(json!({"messages": [message], "functions": null})).unwrap();

    assert_eq!(
        new(&from_chat_request(&request)),
        [text(Target::Response, "Hi")]
    );
}

#[test]
fn legacy_function_calling_is_rejected() {
    let mut message = assistant("Hi");
    message["function_call"] = json!({"name": "f", "arguments": "{}"});

    for request in [
        json!({"messages": [message]}),
        json!({"messages": [user("Hi")], "functions": [{"name": "f"}]}),
    ] {
        assert!(serde_json::from_value::<ChatRequest>(request).is_err());
    }
}

#[test]
fn tool_call_arguments_that_are_not_json_are_kept() {
    let items = checkables(&[user("Go"), assistant_calls(None, &[("search", "not json")])]);

    assert!(new(&items).contains(&text(Target::ToolCall, "search\nnot json")));
}
