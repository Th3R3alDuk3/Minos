//! The rules in `rules.yaml`: validated on load, reloaded on every save.

use std::collections::{BTreeSet, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use arc_swap::ArcSwap;
use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};
use serde::Deserialize;
use tracing::{error, info};

use crate::checkables::Target;
use crate::keywords::Keywords;

/// "request": the chat on its way to the LLM; "response": the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Request,
    Response,
}

impl fmt::Display for Phase {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Self::Request => "request",
            Self::Response => "response",
        })
    }
}

/// "monitor" logs hits without blocking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Block,
    Monitor,
}

// Unknown keys fail everywhere, so a typo in rules.yaml cannot switch a check off.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Classifier {
    /// Role and strictness (`<Instruct>`).
    pub instruction: String,
    /// One yes/no question (`<Query>`), in English.
    pub query: String,
    /// Hit when P(yes) > threshold.
    pub threshold: f64,
    /// Earlier user messages judged together with a new prompt.
    #[serde(default)]
    pub context: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub name: String,
    pub mode: Mode,
    pub targets: BTreeSet<Target>,
    #[serde(default)]
    pub keywords: Keywords,
    pub classifier: Option<Classifier>,
}

/// Block messages for the user; "{rules}" becomes the names of the blocking rules.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Messages {
    pub request: String,
    pub response: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub messages: Messages,
    pub rules: Vec<Rule>,
}

impl Rules {
    // YAML 1.2: duplicate keys fail, and "no" or "on" stay strings.
    pub fn from_yaml(text: &str) -> Result<Self> {
        let rules: Self = serde_saphyr::from_str(text)?;
        let mut names = HashSet::new();

        for rule in &rules.rules {
            let name = &rule.name;

            // Logs and block messages name the rules.
            ensure!(names.insert(name), "rule names must be unique: {name:?}");
            ensure!(!rule.targets.is_empty(), "rule {name:?} needs targets");
            ensure!(
                !rule.keywords.is_empty() || rule.classifier.is_some(),
                "rule {name:?} needs keywords or a classifier"
            );
            // Keywords cannot read images.
            ensure!(
                !rule.targets.contains(&Target::Image) || rule.classifier.is_some(),
                "rule {name:?} targets images without a classifier"
            );

            if let Some(classifier) = &rule.classifier {
                let threshold = classifier.threshold;
                ensure!(
                    threshold > 0.0 && threshold < 1.0,
                    "rule {name:?}: threshold must be between 0 and 1"
                );
            }
        }

        Ok(rules)
    }
}

/// The rules in effect: loaded at start, reloaded on every save.
pub struct RulesStore {
    pub path: PathBuf,
    current: ArcSwap<Rules>,
}

impl RulesStore {
    /// Invalid rules fail here: Minos does not start without valid rules.
    pub fn open(path: PathBuf) -> Result<Self> {
        let rules = load(&path)?;
        Ok(Self {
            path,
            current: ArcSwap::from_pointee(rules),
        })
    }

    pub fn current(&self) -> Arc<Rules> {
        self.current.load_full()
    }

    /// An invalid change is rejected; the rules before it stay in effect.
    pub fn reload(&self) {
        match load(&self.path) {
            Ok(rules) => self.current.store(Arc::new(rules)),
            Err(error) => {
                error!(
                    "Rejected {}, previous rules stay: {error:#}",
                    self.path.display()
                );
            }
        }
    }

    /// Reloads on every save until the returned watcher is dropped.
    pub fn watch(self: &Arc<Self>) -> Result<Debouncer<RecommendedWatcher>> {
        let store = Arc::clone(self);
        let name = self
            .path
            .file_name()
            .context("the rules file has no name")?
            .to_owned();

        let mut debouncer = new_debouncer(
            Duration::from_millis(100),
            move |result: DebounceEventResult| {
                if let Ok(DebouncedEventBatch::Events(events)) = result
                    && events
                        .iter()
                        .any(|event| event.path.file_name() == Some(&name))
                {
                    store.reload();
                }
            },
        )?;

        // The folder, not the file: a save that replaces the file would end a watch on the
        // file itself.
        let folder = match self.path.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        debouncer
            .watcher()
            .watch(folder, RecursiveMode::NonRecursive)?;

        Ok(debouncer)
    }
}

fn load(path: &Path) -> Result<Rules> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let rules = Rules::from_yaml(&text)?;
    info!("Loaded {}: {} rules", path.display(), rules.rules.len());
    Ok(rules)
}
