// Copyright (C) 2026 Jorge Andre Castro

#![deny(missing_docs)]
#![forbid(unsafe_code)]

//! # EasySearch
//!
//! `easysearch` is a lightweight fuzzy search library designed for the Hodoe
//! project. It finds relevant results even in the presence of typos by
//! combining the Levenshtein distance (the minimum number of edits between
//! two strings) with a normalized similarity score.
//!
//! The comparison uses "partial" similarity: a short query is compared with
//! the candidate's best matching window instead of the entire candidate.
//! This gives a good score to a short term appearing anywhere in a longer
//! text (for example, "andr" in "Andre Dubois").
//!
//! ## Usage Example
//!
//! ```rust
//! use easysearch::{SearchConfig, search};
//!
//! let candidates = vec!["Jorge", "Andre", "Castro", "Jorge Andre"];
//! let config = SearchConfig::default();
//!
//! let results = search("Jroge", &candidates, &config);
//! assert_eq!(results[0].text, "Jorge");
//! ```

use std::cmp::min;

/// Configuration for EasySearch's fuzzy search thresholds.
///
/// All default values are available through [`SearchConfig::default`] and can
/// be overridden individually through the `with_*` methods (builder pattern),
/// as in `ethosfeed::EthosConfig`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchConfig {
    /// Minimum similarity score (0.0 to 1.0) below which a candidate is
    /// excluded from the results. `1.0` means an exact match.
    pub min_similarity: f64,
    /// Maximum number of results returned, sorted by decreasing relevance.
    pub max_results: usize,
    /// If `true`, comparison ignores letter case.
    pub case_insensitive: bool,
    /// Additional score bonus awarded when the candidate starts exactly with
    /// the query (useful for prioritizing autocomplete).
    pub prefix_bonus: f64,
}

impl Default for SearchConfig {
    /// Initializes the configuration with standard thresholds: tolerates
    /// common typos (minimum similarity of 0.5), ignores case, and returns up
    /// to 10 results.
    fn default() -> Self {
        Self {
            min_similarity: 0.5,
            max_results: 10,
            case_insensitive: true,
            prefix_bonus: 0.15,
        }
    }
}

impl SearchConfig {
    /// Returns a copy of the configuration with a new minimum similarity threshold.
    pub fn with_min_similarity(mut self, min_similarity: f64) -> Self {
        self.min_similarity = min_similarity.clamp(0.0, 1.0);
        self
    }

    /// Returns a copy of the configuration with a new maximum number of results.
    pub fn with_max_results(mut self, max_results: usize) -> Self {
        self.max_results = max_results;
        self
    }

    /// Returns a copy of the configuration with case sensitivity enabled or disabled.
    pub fn with_case_insensitive(mut self, case_insensitive: bool) -> Self {
        self.case_insensitive = case_insensitive;
        self
    }

    /// Returns a copy of the configuration with a new prefix bonus.
    pub fn with_prefix_bonus(mut self, prefix_bonus: f64) -> Self {
        self.prefix_bonus = prefix_bonus;
        self
    }
}

/// The result of a fuzzy search: the selected candidate text accompanied by
/// its relevance score.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult<'a> {
    /// The original candidate text (a reference to the input provided to [`search`]).
    pub text: &'a str,
    /// Final relevance score, between 0.0 and potentially slightly above 1.0
    /// due to the prefix bonus. A higher score means a more relevant result.
    pub score: f64,
}

/// Calculates the Levenshtein distance between two strings: the minimum
/// number of character insertions, deletions, or substitutions needed to
/// transform one string into the other.
///
/// The complexity is O(n*m) in time and memory, where n and m are the lengths
/// of the two strings (in characters, not bytes).
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let (a_len, b_len) = (a_chars.len(), b_chars.len());

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    let mut previous_row: Vec<usize> = (0..=b_len).collect();
    let mut current_row = vec![0usize; b_len + 1];

    for i in 1..=a_len {
        current_row[0] = i;
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            current_row[j] = min(
                min(current_row[j - 1] + 1, previous_row[j] + 1),
                previous_row[j - 1] + cost,
            );
        }
        std::mem::swap(&mut previous_row, &mut current_row);
    }

    previous_row[b_len]
}

/// Calculates a normalized similarity score between 0.0 (completely
/// different) and 1.0 (identical), based on the Levenshtein distance relative
/// to the length of the longer string.
///
/// This is a "full" comparison: it considers both strings in their entirety.
/// To compare a short query against the inside of a longer text, use
/// [`partial_similarity`] instead.
pub fn similarity(a: &str, b: &str) -> f64 {
    let max_len = a.chars().count().max(b.chars().count());
    if max_len == 0 {
        return 1.0; // two empty strings are considered identical
    }

    let distance = levenshtein_distance(a, b);
    1.0 - (distance as f64 / max_len as f64)
}

/// Calculates a "partial" similarity score: compares `query` with the best
/// window in `text` that is the same length as `query`, rather than with
/// `text` in its entirety.
///
/// This gives a good score to a short term appearing anywhere in a longer
/// text (for example, "andr" in "andre dubois" gets a high score, whereas
/// directly comparing the two full strings would get a low score because of
/// the large difference in length).
///
/// If `query` is longer than or equal to `text`, it behaves like
/// [`similarity`] (direct comparison of the two full strings).
pub fn partial_similarity(query: &str, text: &str) -> f64 {
    let query_chars: Vec<char> = query.chars().collect();
    let text_chars: Vec<char> = text.chars().collect();

    if query_chars.is_empty() {
        return if text_chars.is_empty() { 1.0 } else { 0.0 };
    }

    if query_chars.len() >= text_chars.len() {
        return similarity(query, text);
    }

    let window_len = query_chars.len();
    let mut best_score = 0.0f64;

    for start in 0..=(text_chars.len() - window_len) {
        let window: String = text_chars[start..start + window_len].iter().collect();
        let score = similarity(query, &window);
        if score > best_score {
            best_score = score;
        }
    }

    best_score
}

/// Searches `candidates` for entries most similar to `query`, according to
/// the supplied configuration.
///
/// Results are sorted by decreasing score, filtered according to
/// `config.min_similarity`, and limited to `config.max_results` entries.
pub fn search<'a>(
    query: &str,
    candidates: &[&'a str],
    config: &SearchConfig,
) -> Vec<SearchResult<'a>> {
    let normalized_query = if config.case_insensitive {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    let mut results: Vec<SearchResult<'a>> = candidates
        .iter()
        .filter_map(|&candidate| {
            let normalized_candidate = if config.case_insensitive {
                candidate.to_lowercase()
            } else {
                candidate.to_string()
            };

            let mut score = partial_similarity(&normalized_query, &normalized_candidate);

            if normalized_candidate.starts_with(&normalized_query) && !normalized_query.is_empty() {
                score += config.prefix_bonus;
            }

            if score >= config.min_similarity {
                Some(SearchResult {
                    text: candidate,
                    score,
                })
            } else {
                None
            }
        })
        .collect();

    results.sort_unstable_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    results.truncate(config.max_results);
    results
}

/// Variant of [`search`] that applies fuzzy search to a specific field of
/// structured objects rather than simple strings.
///
/// Useful for searching complete records (for example, posts or profiles)
/// by indicating how to extract the text to compare, while returning the
/// complete original object in the result.
///
/// # Exemple
///
/// ```rust
/// use easysearch::{search_by, SearchConfig};
///
/// struct User { name: String }
///
/// let users = vec![
///     User { name: "Jorge".to_string() },
///     User { name: "Andre".to_string() },
/// ];
///
/// let results = search_by("Jroge", &users, |u| &u.name, &SearchConfig::default());
/// assert_eq!(results[0].item.name, "Jorge");
/// ```
pub fn search_by<'a, T, F>(
    query: &str,
    items: &'a [T],
    extract_text: F,
    config: &SearchConfig,
) -> Vec<SearchByResult<'a, T>>
where
    F: Fn(&T) -> &str,
{
    let normalized_query = if config.case_insensitive {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    let mut results: Vec<SearchByResult<'a, T>> = items
        .iter()
        .filter_map(|item| {
            let text = extract_text(item);
            let normalized_text = if config.case_insensitive {
                text.to_lowercase()
            } else {
                text.to_string()
            };

            let mut score = partial_similarity(&normalized_query, &normalized_text);

            if normalized_text.starts_with(&normalized_query) && !normalized_query.is_empty() {
                score += config.prefix_bonus;
            }

            if score >= config.min_similarity {
                Some(SearchByResult { item, score })
            } else {
                None
            }
        })
        .collect();

    results.sort_unstable_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    results.truncate(config.max_results);
    results
}

/// Result of [`search_by`]: the selected original item accompanied by its
/// relevance score.
#[derive(Debug, Clone)]
pub struct SearchByResult<'a, T> {
    /// The original item (a reference to the input provided to [`search_by`]).
    pub item: &'a T,
    /// Final relevance score; see [`SearchResult::score`].
    pub score: f64,
}

// ============================================================================
// UNIT TESTS
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein_identical_strings() {
        assert_eq!(levenshtein_distance("hello", "hello"), 0);
    }

    #[test]
    fn test_levenshtein_empty_strings() {
        assert_eq!(levenshtein_distance("", ""), 0);
        assert_eq!(levenshtein_distance("abc", ""), 3);
        assert_eq!(levenshtein_distance("", "abc"), 3);
    }

    #[test]
    fn test_levenshtein_single_substitution() {
        assert_eq!(levenshtein_distance("cat", "bat"), 1);
    }

    #[test]
    fn test_levenshtein_insertion_and_deletion() {
        assert_eq!(levenshtein_distance("cat", "cats"), 1);
        assert_eq!(levenshtein_distance("cats", "cat"), 1);
    }

    #[test]
    fn test_levenshtein_handles_utf8_correctly() {
        assert_eq!(levenshtein_distance("café", "cafe"), 1);
    }

    #[test]
    fn test_similarity_identical_is_one() {
        assert_eq!(similarity("hello", "hello"), 1.0);
    }

    #[test]
    fn test_similarity_empty_strings_is_one() {
        assert_eq!(similarity("", ""), 1.0);
    }

    #[test]
    fn test_similarity_completely_different() {
        let score = similarity("abc", "xyz");
        assert_eq!(score, 0.0);
    }

    #[test]
    fn test_partial_similarity_finds_short_query_in_long_text() {
        let score = partial_similarity("andr", "andre dubois");
        assert!(score > 0.9, "expected score > 0.9, got {score}");
    }

    #[test]
    fn test_partial_similarity_falls_back_to_full_similarity_when_query_longer() {
        // When the query is longer than the text, partial_similarity should
        // behave like the standard similarity function.
        let partial = partial_similarity("hello world", "hello");
        let full = similarity("hello world", "hello");
        assert_eq!(partial, full);
    }

    #[test]
    fn test_search_finds_closest_match_despite_typo() {
        let candidates = vec!["Jorge", "Andre", "Castro", "Jorge Andre"];
        let config = SearchConfig::default();

        let results = search("Jroge", &candidates, &config);

        assert!(!results.is_empty());
        assert_eq!(results[0].text, "Jorge");
    }

    #[test]
    fn test_search_finds_short_query_inside_longer_candidate() {
        let candidates = vec!["Andre Dubois", "Marie Curie"];
        let config = SearchConfig::default();

        let results = search("andr", &candidates, &config);

        assert!(!results.is_empty());
        assert_eq!(results[0].text, "Andre Dubois");
    }

    #[test]
    fn test_search_respects_min_similarity() {
        let candidates = vec!["Jorge", "completely different"];
        let config = SearchConfig::default().with_min_similarity(0.8);

        let results = search("Jorge", &candidates, &config);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].text, "Jorge");
    }

    #[test]
    fn test_search_respects_max_results() {
        let candidates = vec!["test1", "test2", "test3", "test4"];
        let config = SearchConfig::default()
            .with_min_similarity(0.0)
            .with_max_results(2);

        let results = search("test", &candidates, &config);

        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_is_case_insensitive_by_default() {
        let candidates = vec!["JORGE"];
        let config = SearchConfig::default();

        let results = search("jorge", &candidates, &config);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].text, "JORGE");
    }

    #[test]
    fn test_search_case_sensitive_when_configured() {
        let candidates = vec!["JORGE"];
        let config = SearchConfig::default()
            .with_case_insensitive(false)
            .with_min_similarity(0.9);

        let results = search("jorge", &candidates, &config);

        assert!(results.is_empty());
    }

    #[test]
    fn test_search_prefix_bonus_favors_prefix_matches() {
        let candidates = vec!["Jorge Andre", "Andre Jorge"];
        let config = SearchConfig::default().with_min_similarity(0.0);

        let results = search("Jorge", &candidates, &config);

        assert_eq!(results[0].text, "Jorge Andre");
    }

    #[test]
    fn test_search_by_extracts_field_and_returns_original_item() {
        struct User {
            name: String,
        }

        let users = vec![
            User { name: "Jorge".to_string() },
            User { name: "Andre".to_string() },
        ];

        let config = SearchConfig::default();
        let results = search_by("Jroge", &users, |u| &u.name, &config);

        assert_eq!(results[0].item.name, "Jorge");
    }

    #[test]
    fn test_builder_pattern_overrides_defaults() {
        let config = SearchConfig::default()
            .with_min_similarity(0.7)
            .with_max_results(5);

        assert_eq!(config.min_similarity, 0.7);
        assert_eq!(config.max_results, 5);
        assert_eq!(config.case_insensitive, SearchConfig::default().case_insensitive);
    }

    #[test]
    fn test_min_similarity_is_clamped() {
        let config = SearchConfig::default().with_min_similarity(1.5);
        assert_eq!(config.min_similarity, 1.0);

        let config = SearchConfig::default().with_min_similarity(-0.5);
        assert_eq!(config.min_similarity, 0.0);
    }
}