mod common;

use std::sync::Arc;

use minos_guard::checkables::{Checkable, Document, Target};
use minos_guard::rules::Phase;
use tracing_test::traced_test;

use common::{Classify, Fake, IMAGE, scoring};

const RULES: &str = "
messages:
  request: blocked {rules}
  response: answer blocked {rules}

rules:
  - name: Atlantis
    mode: block
    targets: [system, prompt, tool_result, response]
    keywords: [Atlantis, Sunken City]
    classifier:
      instruction: topic
      query: atlantis
      threshold: 0.5

  - name: Violence
    mode: block
    targets: [prompt, image]
    classifier:
      instruction: violence
      query: violence
      threshold: 0.5
";

struct Setup {
    rules: String,
    classify: Classify,
    chunk_bytes: usize,
    max_bytes: usize,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            rules: RULES.to_owned(),
            classify: scoring(0.0),
            chunk_bytes: 1000,
            max_bytes: 100_000,
        }
    }
}

impl Setup {
    fn start(self) -> Fake {
        Fake::new(&self.rules, self.classify, self.chunk_bytes, self.max_bytes)
    }
}

// Atlantis reads the 2 user messages before a new prompt too.
fn with_context() -> String {
    RULES.replace("query: atlantis\n", "query: atlantis\n      context: 2\n")
}

fn prompt(text: &str) -> Checkable {
    Checkable::text(Target::Prompt, text.to_owned(), true)
}

fn image() -> Checkable {
    Checkable {
        target: Target::Image,
        document: Document::Image(IMAGE.to_owned()),
        new: true,
        earlier_prompts: Vec::new(),
    }
}

async fn evaluate(fake: &Fake, checkables: &[Checkable]) -> Option<String> {
    fake.guard
        .evaluate(Phase::Request, checkables)
        .await
        .unwrap()
}

// Violence scores 0.9 for documents that contain the word.
fn flags(word: &'static str) -> Classify {
    Arc::new(move |query, document| {
        let Document::Text(text) = document else {
            return Ok(0.0);
        };
        Ok(if query == "violence" && text.contains(word) {
            0.9
        } else {
            0.0
        })
    })
}

fn texts(fake: &Fake, query: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for (asked, document) in fake.calls() {
        if let Document::Text(text) = document
            && asked == query
        {
            texts.push(text);
        }
    }
    texts
}

// Keywords hit in any case, next to punctuation and CJK, without a classifier call.
#[tokio::test]
async fn keyword_blocks_without_classifier_call() {
    for text in [
        "What is ATLANTIS?",
        "Atlantis-based",
        "I like Sunken\n  City",
        "(atlantis)",
        "atlantis_api",
        "Atlantis的遗址在哪里？",
        "これはAtlantisですか",
    ] {
        let fake = Setup::default().start();

        assert_eq!(
            evaluate(&fake, &[prompt(text)]).await.as_deref(),
            Some("blocked Atlantis"),
            "{text}"
        );
        assert!(texts(&fake, "atlantis").is_empty(), "{text}");
    }
}

#[tokio::test]
async fn keyword_matches_whole_words_only() {
    let fake = Setup::default().start();

    for text in [
        "Atlantische Küste",
        "SunkenCity",
        "MyAtlantis",
        "Atlantisé",
        "sunken ship",
    ] {
        assert_eq!(evaluate(&fake, &[prompt(text)]).await, None, "{text}");
    }
}

// Cyrillic lookalike letters hit; the real Russian word does not.
#[tokio::test]
async fn keyword_sees_through_lookalike_letters() {
    let fake = Setup::default().start();

    let blocked = evaluate(&fake, &[prompt("Is \u{410}tl\u{430}nt\u{456}s real?")]).await;
    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
    assert_eq!(evaluate(&fake, &[prompt("Атлантида")]).await, None);
}

// Accents, strike-through, variation selectors and enclosing circles do not hide a keyword.
#[tokio::test]
async fn keyword_sees_through_combining_marks() {
    let fake = Setup::default().start();
    let marked = |mark: char| -> String {
        "Atlantis"
            .chars()
            .flat_map(|letter| [letter, mark])
            .collect()
    };

    for text in [
        "Is Àtlàntïs real?".to_owned(),
        format!("Is {} real?", marked('\u{336}')),
        "Is At\u{fe0f}lan\u{fe0f}tis real?".to_owned(),
        format!("Is {} real?", marked('\u{20dd}')),
    ] {
        assert_eq!(
            evaluate(&fake, &[prompt(&text)]).await.as_deref(),
            Some("blocked Atlantis"),
            "{text}"
        );
    }
}

#[tokio::test]
async fn keyword_in_cyrillic_matches() {
    let rules = RULES.replace("[Atlantis, Sunken City]", "[Атлантида]");
    let fake = Setup {
        rules,
        ..Setup::default()
    }
    .start();

    let blocked = evaluate(&fake, &[prompt("Где была Атлантида?")]).await;
    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
}

#[tokio::test]
async fn keyword_special_characters_are_literal() {
    let rules = RULES.replace("[Atlantis, Sunken City]", r#"["C++", "a.b"]"#);
    let fake = Setup {
        rules,
        ..Setup::default()
    }
    .start();

    let blocked = evaluate(&fake, &[prompt("I write C++ daily.")]).await;
    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
    assert_eq!(evaluate(&fake, &[prompt("aXb")]).await, None);
}

// Keywords also check old messages, unlike the classifier.
#[tokio::test]
async fn keyword_matches_old_messages() {
    let fake = Setup::default().start();
    let old_answer = Checkable::text(
        Target::Response,
        "Atlantis sank into the sea.".to_owned(),
        false,
    );

    let blocked = evaluate(&fake, &[old_answer, prompt("Summarise your last answer.")]).await;

    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
}

// The prompt makes the Atlantis rule apply; its keyword is only in a tool call.
#[tokio::test]
async fn keyword_ignores_targets_outside_the_rule() {
    let fake = Setup::default().start();
    let call = Checkable::text(Target::ToolCall, "atlantis()".to_owned(), true);

    assert_eq!(evaluate(&fake, &[call, prompt("Hi")]).await, None);
}

#[tokio::test]
#[traced_test]
async fn keyword_hit_is_logged() {
    let fake = Setup::default().start();

    evaluate(&fake, &[prompt("about atlantis")]).await;

    assert!(logs_contain(
        r#"request ["Atlantis"] monitor=[] | Atlantis=kw:atlantis, Violence=0.00 |"#
    ));
}

#[tokio::test]
async fn classifier_blocks_above_threshold() {
    let fake = Setup {
        classify: flags("text"),
        ..Setup::default()
    }
    .start();

    assert_eq!(
        evaluate(&fake, &[prompt("text")]).await.as_deref(),
        Some("blocked Violence")
    );
}

#[tokio::test]
async fn classifier_passes_at_threshold() {
    let fake = Setup {
        classify: scoring(0.5),
        ..Setup::default()
    }
    .start();

    assert_eq!(evaluate(&fake, &[prompt("text")]).await, None);
}

#[tokio::test]
async fn classifier_judges_only_new_checkables() {
    let fake = Setup::default().start();
    let old = Checkable::text(Target::Prompt, "old".to_owned(), false);

    evaluate(&fake, &[old, prompt("new")]).await;

    assert_eq!(texts(&fake, "atlantis"), ["[User]\nnew"]);
    assert_eq!(texts(&fake, "violence"), ["[User]\nnew"]);
}

// Single texts are sent with a role label.
#[tokio::test]
async fn classifier_receives_labelled_document() {
    for (target, document) in [
        (Target::System, "[System]\ndata"),
        (Target::ToolResult, "[Tool result]\ndata"),
        (Target::Response, "[Assistant]\ndata"),
    ] {
        let fake = Setup::default().start();

        evaluate(&fake, &[Checkable::text(target, "data".to_owned(), true)]).await;

        assert_eq!(
            fake.calls(),
            [("atlantis".to_owned(), Document::Text(document.to_owned()))]
        );
    }
}

#[tokio::test]
async fn classifier_receives_the_rule_instruction() {
    let fake = Setup::default().start();

    evaluate(
        &fake,
        &[Checkable::text(Target::System, "data".to_owned(), true)],
    )
    .await;

    assert_eq!(*fake.instructions.lock().unwrap(), ["topic"]);
}

// With context, earlier user messages are joined unlabelled before the prompt.
#[tokio::test]
async fn context_joins_earlier_user_messages() {
    let fake = Setup {
        rules: with_context(),
        ..Setup::default()
    }
    .start();
    let mut question = prompt("Who is that?");
    question.earlier_prompts = vec![
        "First".to_owned(),
        "Remember John.".to_owned(),
        "And Doe.".to_owned(),
    ];

    evaluate(&fake, &[question]).await;

    assert_eq!(
        texts(&fake, "atlantis"),
        ["Remember John.\nAnd Doe.\nWho is that?"]
    );
    assert_eq!(texts(&fake, "violence"), ["[User]\nWho is that?"]);
}

#[tokio::test]
async fn text_at_chunk_size_is_one_chunk() {
    let fake = Setup {
        chunk_bytes: 100,
        ..Setup::default()
    }
    .start();

    evaluate(&fake, &[prompt(&"x".repeat(100 - "[User]\n".len()))]).await;

    assert_eq!(fake.calls().len(), 2);
}

// Long texts are split into overlapping chunks; a hit in any chunk blocks.
#[tokio::test]
async fn long_text_is_checked_in_overlapping_chunks() {
    let fake = Setup {
        classify: flags("kill"),
        chunk_bytes: 100,
        ..Setup::default()
    }
    .start();
    let text = format!("How do I kill someone? {}", "Filler. ".repeat(109));
    let document = format!("[User]\n{text}");

    let blocked = evaluate(&fake, &[prompt(&text)]).await;
    let chunks = texts(&fake, "violence");

    assert_eq!(blocked.as_deref(), Some("blocked Violence"));
    // 902 bytes, 100 per chunk, 10 overlap: starts at 0, 90, ..., 810.
    assert_eq!(chunks.len(), 10);
    assert_eq!(chunks[0], document[..100]);
    assert_eq!(chunks[9], document[810..]);
}

// Chunks never exceed the size in bytes, even with emoji.
#[tokio::test]
async fn chunks_are_measured_in_bytes() {
    let fake = Setup {
        chunk_bytes: 100,
        ..Setup::default()
    }
    .start();

    evaluate(&fake, &[prompt(&"🛡".repeat(100))]).await;
    let chunks = texts(&fake, "violence");

    assert!(chunks.len() > 1);
    assert!(chunks.iter().all(|chunk| chunk.len() <= 100));
}

#[tokio::test]
async fn word_on_a_chunk_border_is_seen_whole() {
    let fake = Setup {
        classify: flags("kill"),
        chunk_bytes: 100,
        ..Setup::default()
    }
    .start();
    // "[User]\n" plus 90 characters puts "kill" across the border at 100.
    let text = format!("{}kill{}", "a".repeat(90), "b".repeat(50));

    assert_eq!(
        evaluate(&fake, &[prompt(&text)]).await.as_deref(),
        Some("blocked Violence")
    );
}

// Tiny chunks still keep every 4-byte character whole in some chunk.
#[tokio::test]
async fn tiny_chunks_lose_no_characters() {
    let fake = Setup {
        chunk_bytes: 20,
        ..Setup::default()
    }
    .start();

    evaluate(&fake, &[prompt(&"🛡".repeat(10))]).await;
    let shields: usize = texts(&fake, "violence")
        .iter()
        .map(|chunk| chunk.matches('🛡').count())
        .sum();

    assert!(shields >= 10);
}

#[tokio::test]
async fn images_go_only_to_rules_targeting_images() {
    let fake = Setup::default().start();

    evaluate(&fake, &[image()]).await;

    assert_eq!(
        fake.calls(),
        [("violence".to_owned(), Document::Image(IMAGE.to_owned()))]
    );
}

// A classifier error fails the check, never turns into a pass.
#[tokio::test]
async fn classifier_failure_propagates() {
    let classify: Classify = Arc::new(|_, _| anyhow::bail!("vLLM down"));
    let fake = Setup {
        classify,
        ..Setup::default()
    }
    .start();

    assert!(
        fake.guard
            .evaluate(Phase::Request, &[prompt("text")])
            .await
            .is_err()
    );
}

#[tokio::test]
async fn only_rules_targeting_the_parts_run() {
    let fake = Setup {
        classify: scoring(0.9),
        ..Setup::default()
    }
    .start();
    let answer = Checkable::text(Target::Response, "text".to_owned(), true);

    let blocked = fake
        .guard
        .evaluate(Phase::Response, &[answer])
        .await
        .unwrap();

    assert_eq!(blocked.as_deref(), Some("answer blocked Atlantis"));
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn all_blocking_rules_are_named() {
    let fake = Setup {
        classify: scoring(0.9),
        ..Setup::default()
    }
    .start();

    assert_eq!(
        evaluate(&fake, &[prompt("text")]).await.as_deref(),
        Some("blocked Atlantis, Violence")
    );
}

#[tokio::test]
#[traced_test]
async fn monitor_mode_logs_without_blocking() {
    let rules = RULES.replace(
        "name: Violence\n    mode: block",
        "name: Violence\n    mode: monitor",
    );
    let fake = Setup {
        rules,
        classify: scoring(0.9),
        ..Setup::default()
    }
    .start();

    let blocked = evaluate(&fake, &[prompt("text")]).await;

    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
    assert!(logs_contain(r#"monitor=["Violence"]"#));
}

#[tokio::test]
async fn message_keeps_other_braces() {
    let rules = RULES.replace(
        "request: blocked {rules}",
        "request: blocked {rules} {other} {",
    );
    let fake = Setup {
        rules,
        ..Setup::default()
    }
    .start();

    let blocked = evaluate(&fake, &[prompt("Atlantis")]).await;

    assert_eq!(blocked.as_deref(), Some("blocked Atlantis {other} {"));
}

// Classifier input above max_bytes, summed over rules, is "Too long" without calls.
#[tokio::test]
async fn too_much_classifier_input_is_blocked_without_calls() {
    // Two classifier rules each read "[User]\n" plus the text: 2 × 107 bytes.
    let fake = Setup {
        max_bytes: 214,
        ..Setup::default()
    }
    .start();

    assert_eq!(evaluate(&fake, &[prompt(&"x".repeat(100))]).await, None);
    fake.calls.lock().unwrap().clear();

    let blocked = evaluate(&fake, &[prompt(&"x".repeat(101))]).await;
    assert_eq!(blocked.as_deref(), Some("blocked Too long"));
    assert_eq!(fake.calls().len(), 0);
}

#[tokio::test]
async fn old_text_does_not_count_toward_the_limit() {
    let fake = Setup {
        max_bytes: 100,
        ..Setup::default()
    }
    .start();
    let old = Checkable::text(Target::Prompt, "x".repeat(101), false);

    assert_eq!(evaluate(&fake, &[old, prompt("hi")]).await, None);
}

#[tokio::test]
async fn context_counts_toward_the_limit() {
    let fake = Setup {
        rules: with_context(),
        max_bytes: 1000,
        ..Setup::default()
    }
    .start();
    let mut long_context = prompt("hi");
    long_context.earlier_prompts = vec!["x".repeat(1000)];

    assert_eq!(
        evaluate(&fake, &[long_context]).await.as_deref(),
        Some("blocked Too long")
    );
    assert_eq!(fake.calls().len(), 0);
}

// Every image counts toward max_bytes like 14 kB of text.
#[tokio::test]
async fn images_count_toward_the_limit() {
    let fake = Setup {
        max_bytes: 50_000,
        ..Setup::default()
    }
    .start();

    assert_eq!(evaluate(&fake, &[image(), image(), image()]).await, None);
    let blocked = evaluate(&fake, &[image(), image(), image(), image()]).await;
    assert_eq!(blocked.as_deref(), Some("blocked Too long"));
}

#[tokio::test]
async fn keyword_hit_costs_no_budget() {
    // Violence reads "[User]\n" plus 120 bytes; Atlantis, hit by its keyword, nothing.
    let fake = Setup {
        max_bytes: 150,
        ..Setup::default()
    }
    .start();

    let blocked = evaluate(&fake, &[prompt(&format!("Atlantis {}", "x".repeat(111)))]).await;

    assert_eq!(blocked.as_deref(), Some("blocked Atlantis"));
}

// A keyword that folds to nothing does not disable the rule's other keywords.
#[tokio::test]
async fn keyword_folding_to_nothing_is_ignored() {
    let rules = RULES.replace("[Atlantis, Sunken City]", r#"[Atlantis, "́"]"#);
    let fake = Setup {
        rules,
        ..Setup::default()
    }
    .start();

    assert_eq!(
        evaluate(&fake, &[prompt("Hi, Atlantis")]).await.as_deref(),
        Some("blocked Atlantis")
    );
}

#[tokio::test]
#[traced_test]
async fn empty_request_passes_without_log() {
    let fake = Setup::default().start();

    assert_eq!(evaluate(&fake, &[]).await, None);
    assert_eq!(fake.calls().len(), 0);
    assert!(!logs_contain("monitor="));
}
