mod common;

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use minos_guard::checkables::Target;
use minos_guard::rules::{Mode, Rules, RulesStore};
use tempfile::TempDir;
use tracing_test::traced_test;

use common::SHIPPED_RULES;

const BASE: &str = "
messages:
  request: blocked {rules}
  response: blocked {rules}

rules:
";

const RULE: &str = "
  - name: Atlantis
    mode: block
    targets: [prompt, response]
    keywords: [Atlantis]
    classifier:
      instruction: topic
      query: q
      threshold: 0.4
      context: 2
";

fn keyword_rule() -> &'static str {
    RULE.split("    classifier:").next().unwrap()
}

fn load(rule: &str) -> anyhow::Result<Rules> {
    Rules::from_yaml(&format!("{BASE}{rule}"))
}

fn error(rule: &str) -> String {
    format!("{:#}", load(rule).unwrap_err())
}

fn without(field: &str) -> String {
    let mut lines = Vec::new();
    for line in RULE.lines() {
        if !line.trim().starts_with(&format!("{field}:")) {
            lines.push(line);
        }
    }
    lines.join("\n")
}

fn make_store() -> (Arc<RulesStore>, TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("rules.yaml");
    fs::write(&path, format!("{BASE}{RULE}")).unwrap();
    (Arc::new(RulesStore::open(path).unwrap()), folder)
}

fn mode(store: &RulesStore) -> Mode {
    store.current().rules[0].mode
}

// As editors with atomic saves and git do: a new file renamed over the old one.
fn save_by_replacing(path: &Path, text: &str) {
    let new = path.with_extension("new");
    fs::write(&new, text).unwrap();
    fs::rename(&new, path).unwrap();
}

#[test]
fn full_rule_loads() {
    let rules = load(RULE).unwrap();
    let rule = &rules.rules[0];
    let classifier = rule.classifier.as_ref().unwrap();

    assert_eq!(rule.mode, Mode::Block);
    assert_eq!(rule.targets, [Target::Prompt, Target::Response].into());
    assert_eq!(rule.keywords.words, ["Atlantis"]);
    assert!((classifier.threshold - 0.4).abs() < f64::EPSILON);
    assert_eq!(classifier.context, 2);
}

#[test]
fn keyword_only_rule_loads() {
    assert!(load(keyword_rule()).unwrap().rules[0].classifier.is_none());
}

#[test]
fn classifier_only_rule_loads() {
    assert!(
        load(&without("keywords")).unwrap().rules[0]
            .keywords
            .is_empty()
    );
}

#[test]
fn context_defaults_to_zero() {
    let rules = load(&without("context")).unwrap();
    assert_eq!(rules.rules[0].classifier.as_ref().unwrap().context, 0);
}

#[test]
fn keywords_are_stripped() {
    let rules = load(&RULE.replace("[Atlantis]", r#"["  Atlantis "]"#)).unwrap();
    assert_eq!(rules.rules[0].keywords.words, ["Atlantis"]);
}

#[test]
fn shipped_rules_file_is_valid() {
    let rules = Rules::from_yaml(&fs::read_to_string(SHIPPED_RULES).unwrap()).unwrap();
    assert!(!rules.rules.is_empty());
}

// Only keywords and context are optional.
#[test]
fn fields_are_required() {
    for field in ["mode", "targets", "instruction", "query", "threshold"] {
        assert!(error(&without(field)).contains(field), "{field}");
    }
}

#[test]
fn messages_require_both_phases() {
    let base = BASE.replace("  response: blocked {rules}\n", "");
    let error = Rules::from_yaml(&format!("{base}{RULE}")).unwrap_err();
    assert!(format!("{error:#}").contains("response"));
}

#[test]
fn file_without_rules_is_rejected() {
    assert!(load("").is_err());
}

// Unknown modes and targets, empty lists and out-of-range numbers fail.
#[test]
fn invalid_values_are_rejected() {
    let changes = [
        ("mode: block", "mode: warn"),
        ("response]", "answer]"),
        ("[prompt, response]", "[]"),
        ("[Atlantis]", r#"["  "]"#),
        ("threshold: 0.4", "threshold: 0"),
        ("threshold: 0.4", "threshold: 1.0"),
        ("threshold: 0.4", "threshold: .nan"),
        ("context: 2", "context: -1"),
    ];
    for (old, new) in changes {
        assert!(load(&RULE.replace(old, new)).is_err(), "{new}");
    }
}

// Unknown keys fail everywhere, so a typo cannot switch a check off.
#[test]
fn unknown_fields_are_rejected() {
    let places = [
        ("  request:", "  unknown: true"),
        ("    mode:", "    unknown: true"),
        ("      query:", "      unknown: true"),
        ("rules:", "unknown: true"),
    ];
    for (key, unknown) in places {
        let text = format!("{BASE}{RULE}").replacen(key, &format!("{unknown}\n{key}"), 1);
        let error = format!("{:#}", Rules::from_yaml(&text).unwrap_err());
        assert!(error.contains("unknown field"), "{key}: {error}");
    }
}

// A second key would silently win: "mode: monitor" after "mode: block".
#[test]
fn duplicate_keys_are_rejected() {
    assert!(load(&RULE.replace("mode: block", "mode: block\n    mode: monitor")).is_err());
}

// YAML 1.2: "NO" and "on" stay words, not booleans.
#[test]
fn yes_no_words_stay_strings() {
    let rules = load(&RULE.replace("[Atlantis]", "[NO, on]")).unwrap();
    assert_eq!(rules.rules[0].keywords.words, ["NO", "on"]);
}

#[test]
fn rule_without_keywords_or_classifier_is_rejected() {
    let rule = keyword_rule().replace("[Atlantis]", "[]");
    assert!(error(&rule).contains("needs keywords or a classifier"));
}

// Image rules need the classifier; keywords cannot read images.
#[test]
fn image_target_requires_classifier() {
    let rule = keyword_rule().replace("[prompt,", "[image,");
    assert!(error(&rule).contains("images without a classifier"));
}

// Logs and block messages name the rules.
#[test]
fn duplicate_rule_names_are_rejected() {
    assert!(error(&format!("{RULE}{RULE}")).contains("must be unique"));
}

// Minos does not start without valid rules.
#[test]
fn store_does_not_open_missing_or_invalid_rules() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("rules.yaml");
    assert!(RulesStore::open(path.clone()).is_err());

    fs::write(
        &path,
        format!("{BASE}{RULE}").replace("mode: block", "mode: warn"),
    )
    .unwrap();
    assert!(RulesStore::open(path).is_err());
}

#[test]
#[traced_test]
fn store_logs_how_many_rules_it_loaded() {
    let (store, _folder) = make_store();
    assert!(logs_contain(&format!(
        "Loaded {}: 1 rules",
        store.path.display()
    )));
}

#[test]
fn store_applies_a_valid_change() {
    let (store, _folder) = make_store();
    fs::write(
        &store.path,
        format!("{BASE}{RULE}").replace("mode: block", "mode: monitor"),
    )
    .unwrap();

    store.reload();

    assert_eq!(mode(&store), Mode::Monitor);
}

// An invalid change is rejected and logged; the rules before it stay.
#[test]
#[traced_test]
fn store_rejects_an_invalid_change() {
    let invalid_rule = format!("{BASE}{RULE}").replace("mode: block", "mode: warn");
    for text in [Some(invalid_rule.as_str()), Some("rules: ["), None] {
        let (store, _folder) = make_store();
        let before = store.current();
        match text {
            Some(text) => fs::write(&store.path, text).unwrap(),
            None => fs::remove_file(&store.path).unwrap(),
        }

        store.reload();

        assert!(Arc::ptr_eq(&store.current(), &before));
    }
    assert!(logs_contain("previous rules stay"));
}

// In place and replaced, as editors and git save.
#[test]
fn store_reloads_on_save() {
    let changed = format!("{BASE}{RULE}").replace("mode: block", "mode: monitor");
    let saves: [fn(&Path, &str); 2] = [
        |path, text| fs::write(path, text).unwrap(),
        save_by_replacing,
    ];

    for save in saves {
        let (store, _folder) = make_store();
        let _watcher = store.watch().unwrap();

        // The watcher starts in the background: saved until it sees a save.
        for _ in 0..50 {
            save(&store.path, &changed);
            sleep(Duration::from_millis(100));
            if mode(&store) == Mode::Monitor {
                break;
            }
        }

        assert_eq!(mode(&store), Mode::Monitor);
    }
}
