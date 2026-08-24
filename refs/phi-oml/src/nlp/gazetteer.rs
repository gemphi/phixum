//! Dictionary-based entity recognition using multi-pattern matching.
//!
//! `MLGazetteer` accepts a dictionary of `(entity_text, entity_label)` pairs and
//! provides efficient multi-pattern matching against input text. It uses a simple
//! multi-pattern search approach to find all occurrences of known entities.

use std::collections::HashMap;
use std::ops::Range;

// ─── Internal: Simple multi-pattern matcher ──────────────────────────────────

/// A simple multi-pattern matcher that finds all occurrences of registered patterns
/// in a given text. Uses a straightforward scan approach for each pattern.
///
/// For production use with large dictionaries, this could be replaced with a full
/// Aho-Corasick automaton implementation.
#[derive(Debug)]
struct MultiPatternMatcher {
    /// Patterns sorted by length (longest first) for greedy matching.
    patterns: Vec<String>,
}

impl MultiPatternMatcher {
    /// Build a new matcher from a set of patterns.
    fn new(patterns: impl IntoIterator<Item = String>) -> Self {
        let mut patterns: Vec<String> = patterns.into_iter().collect();
        // Sort by descending length so longer patterns are matched first
        patterns.sort_by(|a, b| b.len().cmp(&a.len()));
        // Remove duplicates while preserving order
        patterns.dedup();
        Self { patterns }
    }

    /// Find all occurrences of any pattern in the text.
    /// Returns `(byte_range, matched_pattern)` for each match.
    fn find_all<'a>(&'a self, text: &str) -> Vec<(Range<usize>, &'a str)> {
        let mut matches: Vec<(Range<usize>, &str)> = Vec::new();

        for pattern in &self.patterns {
            if pattern.is_empty() {
                continue;
            }
            let mut start = 0;
            while start <= text.len().saturating_sub(pattern.len()) {
                if let Some(pos) = text[start..].find(pattern.as_str()) {
                    let abs_start = start + pos;
                    let abs_end = abs_start + pattern.len();
                    matches.push((abs_start..abs_end, pattern.as_str()));
                    // Move past this match to find non-overlapping subsequent matches
                    start = abs_end;
                } else {
                    break;
                }
            }
        }

        // Sort matches by start position, then by length (longer first for ties)
        matches.sort_by(|a, b| {
            a.0.start
                .cmp(&b.0.start)
                .then_with(|| b.0.end.cmp(&a.0.end))
        });

        matches
    }
}

// ─── Public API ──────────────────────────────────────────────────────────────

/// A dictionary-based entity recognizer using multi-pattern matching.
///
/// Accepts a dictionary of `(entity_text, entity_label)` pairs and finds all
/// occurrences of known entities in input text. Each match is returned with
/// its byte range, label, and a confidence score of 1.0 (exact match).
///
/// # Example
///
/// ```rust,ignore
/// let entries = vec![
///     ("New York".to_string(), "CITY".to_string()),
///     ("London".to_string(), "CITY".to_string()),
///     ("Google".to_string(), "ORG".to_string()),
/// ];
/// let gazetteer = MLGazetteer::new(&entries);
/// let matches = gazetteer.find_matches("I visited New York and London");
/// // matches: [(10..18, "CITY", 1.0), (23..29, "CITY", 1.0)]
/// ```
#[derive(Debug)]
pub struct MLGazetteer {
    /// The multi-pattern matcher for efficient text scanning.
    matcher: MultiPatternMatcher,
    /// Mapping from entity text to its label.
    labels: HashMap<String, String>,
}

impl MLGazetteer {
    /// Create a new gazetteer from `(entity_text, entity_label)` pairs.
    ///
    /// Duplicate entity texts are allowed; the last label wins.
    pub fn new(entries: &[(String, String)]) -> Self {
        let mut labels: HashMap<String, String> = HashMap::with_capacity(entries.len());
        let mut patterns: Vec<String> = Vec::with_capacity(entries.len());

        for (text, label) in entries {
            labels.insert(text.clone(), label.clone());
            patterns.push(text.clone());
        }

        let matcher = MultiPatternMatcher::new(patterns);

        Self { matcher, labels }
    }

    /// Find all entity matches in the given text.
    ///
    /// Returns a list of `(byte_range, label, confidence)` tuples for each match.
    /// Confidence is always 1.0 for exact dictionary matches.
    ///
    /// Matches are returned in order of their start position in the text.
    pub fn find_matches(&self, text: &str) -> Vec<(Range<usize>, String, f32)> {
        self.matcher
            .find_all(text)
            .into_iter()
            .filter_map(|(range, pattern)| {
                self.labels
                    .get(pattern)
                    .map(|label| (range, label.clone(), 1.0_f32))
            })
            .collect()
    }

    /// Returns the number of entities in the gazetteer dictionary.
    pub fn entry_count(&self) -> usize {
        self.labels.len()
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> Vec<(String, String)> {
        vec![
            ("New York".to_string(), "CITY".to_string()),
            ("London".to_string(), "CITY".to_string()),
            ("Google".to_string(), "ORG".to_string()),
            ("Apple".to_string(), "ORG".to_string()),
            ("John Smith".to_string(), "PERSON".to_string()),
        ]
    }

    #[test]
    fn new_creates_gazetteer() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        assert_eq!(gazetteer.entry_count(), 5);
    }

    #[test]
    fn find_matches_single_entity() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("I visited London yesterday");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].0, 10..16);
        assert_eq!(matches[0].1, "CITY");
        assert_eq!(matches[0].2, 1.0);
    }

    #[test]
    fn find_matches_multiple_entities() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("I visited New York and London");
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].1, "CITY"); // New York
        assert_eq!(matches[1].1, "CITY"); // London
    }

    #[test]
    fn find_matches_no_match() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("Nothing to see here");
        assert!(matches.is_empty());
    }

    #[test]
    fn find_matches_empty_text() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("");
        assert!(matches.is_empty());
    }

    #[test]
    fn find_matches_confidence_always_one() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("Google and Apple are in New York");
        for (_, _, confidence) in &matches {
            assert_eq!(*confidence, 1.0);
        }
    }

    #[test]
    fn find_matches_byte_ranges_are_valid() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let text = "John Smith works at Google in London";
        let matches = gazetteer.find_matches(text);
        for (range, label, _) in &matches {
            let substring = &text[range.clone()];
            // Verify the substring at the range is actually in our dictionary
            assert!(
                entries.iter().any(|(entity, l)| entity == substring && l == label),
                "range {}..{} = '{}' should match an entity with label '{}'",
                range.start,
                range.end,
                substring,
                label
            );
        }
    }

    #[test]
    fn find_matches_multi_word_entity() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("New York is great");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].0, 0..8);
        assert_eq!(matches[0].1, "CITY");
    }

    #[test]
    fn find_matches_repeated_entity() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("London to London");
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].0, 0..6);
        assert_eq!(matches[1].0, 10..16);
    }

    #[test]
    fn find_matches_sorted_by_start_position() {
        let entries = sample_entries();
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("Google in London near New York");
        for window in matches.windows(2) {
            assert!(
                window[0].0.start <= window[1].0.start,
                "matches should be sorted by start position"
            );
        }
    }

    #[test]
    fn find_matches_adjacent_entities() {
        let entries = vec![
            ("ab".to_string(), "X".to_string()),
            ("cd".to_string(), "Y".to_string()),
        ];
        let gazetteer = MLGazetteer::new(&entries);
        let matches = gazetteer.find_matches("abcd");
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].0, 0..2);
        assert_eq!(matches[0].1, "X");
        assert_eq!(matches[1].0, 2..4);
        assert_eq!(matches[1].1, "Y");
    }

    #[test]
    fn empty_gazetteer() {
        let entries: Vec<(String, String)> = vec![];
        let gazetteer = MLGazetteer::new(&entries);
        assert_eq!(gazetteer.entry_count(), 0);
        let matches = gazetteer.find_matches("anything here");
        assert!(matches.is_empty());
    }

    #[test]
    fn find_matches_case_sensitive() {
        let entries = vec![("London".to_string(), "CITY".to_string())];
        let gazetteer = MLGazetteer::new(&entries);
        // Exact case match
        let matches = gazetteer.find_matches("London");
        assert_eq!(matches.len(), 1);
        // Different case — no match (case-sensitive)
        let matches = gazetteer.find_matches("london");
        assert!(matches.is_empty());
    }
}
