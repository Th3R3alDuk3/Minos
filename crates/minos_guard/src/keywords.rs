//! Keywords: whole words in any case, seen through lookalike letters and marks.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

// Keyword boundaries: Latin letters and digits only; \b would miss "Atlantis的".
const LATIN: &str = "0-9A-Za-zÀ-ɏ";

// Cyrillic and Greek letters that look Latin, each mapped to its Latin twin.
static LOOKALIKES: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let lookalikes = "АВЕКМНОРСТУХаеорсухкіјѕһԁԛԝΑΒΕΖΗΙΚΜΝΟΡΤΥΧοιν";
    let latin = "ABEKMHOPCTYXaeopcyxkijshdqwABEZHIKMNOPTYXoiv";
    lookalikes.chars().zip(latin.chars()).collect()
});

/// A rule's keywords, compiled into one pattern when the rules load.
#[derive(Debug, Default, Deserialize)]
#[serde(try_from = "Vec<String>")]
pub struct Keywords {
    /// As written in rules.yaml, stripped.
    pub words: Vec<String>,
    pattern: Option<Regex>,
}

impl Keywords {
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// The first keyword in a folded text, as it is written there.
    pub fn find<'t>(&self, folded: &'t str) -> Option<&'t str> {
        let captures = self.pattern.as_ref()?.captures(folded)?;
        Some(captures.get(1)?.as_str())
    }
}

impl TryFrom<Vec<String>> for Keywords {
    type Error = String;

    fn try_from(keywords: Vec<String>) -> Result<Self, Self::Error> {
        let mut words = Vec::new();
        let mut alternatives = Vec::new();

        for keyword in keywords {
            // An empty keyword would match everywhere.
            let keyword = keyword.trim().to_owned();
            if keyword.is_empty() {
                return Err("a keyword is empty".to_owned());
            }

            // escape: keywords are literal text; \s+: any whitespace between words.
            let parts: Vec<String> = fold(&keyword)
                .split_whitespace()
                .map(regex::escape)
                .collect();
            // A keyword that folds to nothing (a lone accent) would match everywhere.
            if !parts.is_empty() {
                alternatives.push(parts.join(r"\s+"));
            }

            words.push(keyword);
        }

        if alternatives.is_empty() {
            return Ok(Self {
                words,
                pattern: None,
            });
        }

        // No Latin letter or digit right before or after: whole words only. regex has no
        // lookaround, so the characters around the keyword are matched and the keyword captured.
        let any_keyword = alternatives.join("|");
        let pattern = format!("(?i)(?:^|[^{LATIN}])({any_keyword})(?:[^{LATIN}]|$)");
        let pattern = Regex::new(&pattern).map_err(|error| error.to_string())?;

        Ok(Self {
            words,
            pattern: Some(pattern),
        })
    }
}

/// Text as keywords see it; the classifier gets the unfolded text.
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());

    // NFKD splits "é" into "e" and a combining mark, which is dropped.
    for character in text.nfkd() {
        if !is_combining_mark(character) {
            folded.push(LOOKALIKES.get(&character).copied().unwrap_or(character));
        }
    }

    folded
}
