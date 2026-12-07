//! Decides: keywords, classifier input, verdict, log line.

use std::fmt;
use std::sync::Arc;
use std::time::Instant;

use anyhow::Result;
use futures::future::try_join_all;
use tracing::info;

use crate::checkables::{Checkable, Document, Target};
use crate::keywords::fold;
use crate::rules::{Mode, Phase, Rule, Rules, RulesStore};

// An image costs Shieldstral up to ~3,100 tokens (measured), like 14 kB of text.
const IMAGE_BYTES: usize = 14_000;

/// The classifier behind the rules: Shieldstral, or a fake in tests.
pub trait ClassifierModel: Send + Sync {
    /// P(yes) for one yes/no question about one document.
    fn yes_probability(
        &self,
        instruction: &str,
        query: &str,
        document: &Document,
    ) -> impl Future<Output = Result<f64>> + Send;
}

/// Result of one rule: the classifier's P(yes), or 1.0 with the keyword that hit.
struct Score {
    value: f64,
    keyword: Option<String>,
}

// As shown in the log line.
impl fmt::Display for Score {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match &self.keyword {
            Some(keyword) => write!(formatter, "kw:{keyword}"),
            None => write!(formatter, "{:.2}", self.value),
        }
    }
}

pub struct Guard<M> {
    model: M,
    rules_store: Arc<RulesStore>,
    chunk_bytes: usize,
    max_bytes: usize,
}

impl<M: ClassifierModel> Guard<M> {
    pub fn new(
        model: M,
        rules_store: Arc<RulesStore>,
        chunk_bytes: usize,
        max_bytes: usize,
    ) -> Self {
        Self {
            model,
            rules_store,
            chunk_bytes,
            max_bytes,
        }
    }

    /// The block message, or None to pass.
    pub async fn evaluate(&self, phase: Phase, checkables: &[Checkable]) -> Result<Option<String>> {
        let started = Instant::now();
        // Read once: a reload during the check cannot mix two sets of rules.
        let rules = self.rules_store.current();

        let mut applicable = Vec::new();
        for rule in &rules.rules {
            if checkables
                .iter()
                .any(|checkable| rule.targets.contains(&checkable.target))
            {
                applicable.push(rule);
            }
        }

        // Each text is folded once; keywords cost nothing and check the whole chat.
        let mut folded = Vec::new();
        for checkable in checkables {
            if let Document::Text(text) = &checkable.document {
                folded.push((checkable.target, fold(text)));
            }
        }

        let mut keywords = Vec::new();
        let mut documents = Vec::new();
        let mut input_bytes = 0;

        for rule in &applicable {
            // The first hit in the rule's targets, old messages included.
            let keyword = folded
                .iter()
                .filter(|(target, _)| rule.targets.contains(target))
                .find_map(|(_, text)| rule.keywords.find(text));

            // A keyword hit needs no classifier.
            let batch = match keyword {
                None => self.documents(rule, checkables),
                Some(_) => Vec::new(),
            };
            for document in &batch {
                input_bytes += match document {
                    Document::Text(text) => text.len(),
                    Document::Image(_) => IMAGE_BYTES,
                };
            }

            keywords.push(keyword.map(str::to_owned));
            documents.push(batch);
        }

        // Every document is one pass on the GPU: one huge check would stall it for all.
        if input_bytes > self.max_bytes {
            info!("{phase} [\"Too long\"] | {input_bytes} bytes");
            return Ok(Some(message(&rules, phase, &["Too long"])));
        }

        // All rules at once (vLLM batches); any error fails the check closed.
        let mut scoring = Vec::new();
        for ((rule, keyword), batch) in applicable.iter().zip(keywords).zip(&documents) {
            scoring.push(self.score(rule, keyword, batch));
        }
        let scores = try_join_all(scoring).await?;

        let mut blocked_by = Vec::new();
        let mut monitored = Vec::new();
        let mut summary = Vec::new();

        for (rule, score) in applicable.iter().zip(&scores) {
            summary.push(format!("{}={score}", rule.name));

            let above_threshold = rule
                .classifier
                .as_ref()
                .is_some_and(|classifier| score.value > classifier.threshold);
            if score.keyword.is_none() && !above_threshold {
                continue;
            }

            match rule.mode {
                Mode::Block => blocked_by.push(rule.name.as_str()),
                Mode::Monitor => monitored.push(rule.name.as_str()),
            }
        }

        // One log line per check with every rule's score, for tuning thresholds.
        if !checkables.is_empty() {
            let summary = summary.join(", ");
            let elapsed_ms = started.elapsed().as_millis();
            info!("{phase} {blocked_by:?} monitor={monitored:?} | {summary} | {elapsed_ms}ms");
        }

        if blocked_by.is_empty() {
            return Ok(None);
        }

        Ok(Some(message(&rules, phase, &blocked_by)))
    }

    // What the rule's classifier judges: new parts of its targets, in chunks.
    fn documents(&self, rule: &Rule, checkables: &[Checkable]) -> Vec<Document> {
        let Some(classifier) = &rule.classifier else {
            return Vec::new();
        };

        let mut documents = Vec::new();

        for checkable in checkables {
            if !checkable.new || !rule.targets.contains(&checkable.target) {
                continue;
            }

            let Document::Text(text) = &checkable.document else {
                documents.push(checkable.document.clone());
                continue;
            };

            let earlier = &checkable.earlier_prompts;
            let text = if classifier.context > 0 && !earlier.is_empty() {
                // Unlabelled, so a question split over messages is judged as one text.
                let mut lines =
                    earlier[earlier.len().saturating_sub(classifier.context)..].to_vec();
                lines.push(text.clone());
                lines.join("\n")
            } else {
                // Labels as in the model card ("[User]") cut false positives (live tests).
                let label = match checkable.target {
                    Target::System => "System",
                    Target::Prompt => "User",
                    Target::ToolCall => "Tool call",
                    Target::ToolResult => "Tool result",
                    Target::Response => "Assistant",
                    Target::Image => "Image",
                };
                format!("[{label}]\n{text}")
            };

            for chunk in chunks(&text, self.chunk_bytes) {
                documents.push(Document::Text(chunk.to_owned()));
            }
        }

        documents
    }

    // The keyword hit, or the highest classifier P(yes) over the documents.
    async fn score(
        &self,
        rule: &Rule,
        keyword: Option<String>,
        documents: &[Document],
    ) -> Result<Score> {
        if keyword.is_some() {
            return Ok(Score {
                value: 1.0,
                keyword,
            });
        }

        let Some(classifier) = &rule.classifier else {
            return Ok(Score {
                value: 0.0,
                keyword: None,
            });
        };

        let mut questions = Vec::new();
        for document in documents {
            questions.push(self.model.yes_probability(
                &classifier.instruction,
                &classifier.query,
                document,
            ));
        }
        let values = try_join_all(questions).await?;

        Ok(Score {
            value: values.into_iter().fold(0.0, f64::max),
            keyword: None,
        })
    }
}

// Long texts in chunks with 10 % overlap, so text at a cut is seen whole once. Bytes, not
// characters: a token covers at least one byte, so a chunk always fits.
fn chunks(text: &str, chunk_bytes: usize) -> Vec<&str> {
    if text.len() <= chunk_bytes {
        return vec![text];
    }

    // At least one UTF-8 character (4 bytes), which a cut may split.
    let overlap = (chunk_bytes / 10).max(4);
    let mut chunks = Vec::new();
    let mut start = 0;

    while start < text.len() - overlap {
        // A character split by a cut is left out here; the overlap has it whole.
        let end = (start + chunk_bytes).min(text.len());
        chunks.push(&text[text.ceil_char_boundary(start)..text.floor_char_boundary(end)]);
        start += chunk_bytes - overlap;
    }

    chunks
}

fn message(rules: &Rules, phase: Phase, names: &[&str]) -> String {
    let template = match phase {
        Phase::Request => &rules.messages.request,
        Phase::Response => &rules.messages.response,
    };
    template.replace("{rules}", &names.join(", "))
}
