//! Fuzzy matching with character positions (ADR-0010, `ranking` spec).
//!
//! A query matches when its characters appear in order in the text, ignoring
//! case. Among all such alignments the best-scoring one is chosen: matches at
//! the start of the text and of words, and runs of consecutive characters,
//! score higher; gaps cost a little.

/// Points for each matched character.
const MATCH: i32 = 16;
/// Bonus for a match at the start of the text.
const BONUS_FIRST: i32 = 12;
/// Bonus for a match at the start of a word.
const BONUS_BOUNDARY: i32 = 10;
/// Bonus for a match right after the previous one.
const BONUS_CONSECUTIVE: i32 = 8;
/// Cost of opening a gap between matched characters.
const GAP_START: i32 = -3;
/// Cost of each further skipped character.
const GAP_EXTEND: i32 = -1;
/// Most that unmatched leading characters can cost.
const MAX_LEADING: i32 = 8;

/// A successful match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// Higher is better.
    pub score: i32,
    /// Matched positions in the text, in characters (not bytes), ascending.
    pub positions: Vec<usize>,
}

/// Matches `query` against `text`. An empty query matches everything with
/// score 0. Whitespace in the query is ignored.
#[must_use]
pub fn fuzzy(query: &str, text: &str) -> Option<Match> {
    let query: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(fold)
        .collect();
    if query.is_empty() {
        return Some(Match {
            score: 0,
            positions: Vec::new(),
        });
    }
    let original: Vec<char> = text.chars().collect();
    let folded: Vec<char> = original.iter().map(|c| fold(*c)).collect();
    if !is_subsequence(&query, &folded) {
        return None;
    }
    let bonus: Vec<i32> = (0..original.len())
        .map(|index| position_bonus(&original, index))
        .collect();
    Some(align(&query, &folded, &bonus))
}

/// Lowercases one character, keeping one character (simple case folding).
fn fold(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(single), None) => single,
        _ => c,
    }
}

fn is_subsequence(query: &[char], text: &[char]) -> bool {
    let mut rest = text.iter();
    query.iter().all(|q| rest.any(|c| c == q))
}

fn is_separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, '-' | '_' | '/' | '.' | ':' | ',' | '(' | '[' | '#' | '@')
}

fn position_bonus(text: &[char], index: usize) -> i32 {
    if index == 0 {
        return BONUS_FIRST;
    }
    let previous = text[index - 1];
    let current = text[index];
    let camel = previous.is_lowercase() && current.is_uppercase();
    let digit_start = !previous.is_ascii_digit() && current.is_ascii_digit();
    if is_separator(previous) || camel || digit_start {
        BONUS_BOUNDARY
    } else {
        0
    }
}

/// Best alignment by dynamic programming. `best[i][j]` is the best score of
/// matching `query[..=i]` with `query[i]` at `text[j]`.
fn align(query: &[char], text: &[char], bonus: &[i32]) -> Match {
    const NONE: i32 = i32::MIN / 2;
    let (m, n) = (query.len(), text.len());
    let mut best = vec![NONE; m * n];
    // How `best[i][j]` was reached: the column of the previous match.
    let mut from = vec![usize::MAX; m * n];

    for j in 0..n {
        if text[j] == query[0] {
            let leading = i32::try_from(j).unwrap_or(i32::MAX).min(MAX_LEADING);
            best[j] = MATCH + bonus[j] - leading;
        }
    }
    for i in 1..m {
        let (done, rest) = best.split_at_mut(i * n);
        let previous_row = &done[(i - 1) * n..];
        let row = &mut rest[..n];
        // Best `previous_row[k] + gap cost` over k < j - 1, carried along j.
        let mut carry = NONE;
        let mut carry_from = usize::MAX;
        for j in 1..n {
            if j >= 2 {
                let gap_open = previous_row[j - 2] + GAP_START;
                carry += GAP_EXTEND;
                if gap_open >= carry {
                    carry = gap_open;
                    carry_from = j - 2;
                }
            }
            if text[j] != query[i] {
                continue;
            }
            let consecutive = previous_row[j - 1] + BONUS_CONSECUTIVE;
            let (base, prev) = if consecutive >= carry {
                (consecutive, j - 1)
            } else {
                (carry, carry_from)
            };
            if base > NONE / 2 {
                row[j] = base + MATCH + bonus[j];
                from[i * n + j] = prev;
            }
        }
    }

    let last = (m - 1) * n;
    let (end, score) = (0..n)
        .map(|j| (j, best[last + j]))
        // Highest score; among equals, the earliest end.
        .fold((0, NONE), |acc, cur| if cur.1 > acc.1 { cur } else { acc });
    let mut positions = vec![0; m];
    let mut j = end;
    for i in (0..m).rev() {
        positions[i] = j;
        j = from[i * n + j];
    }
    Match { score, positions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn positions(query: &str, text: &str) -> Vec<usize> {
        fuzzy(query, text).unwrap().positions
    }

    fn score(query: &str, text: &str) -> i32 {
        fuzzy(query, text).map_or(i32::MIN, |m| m.score)
    }

    #[test]
    fn highlight_positions() {
        assert_eq!(positions("cl", "Clipboard history"), [0, 1]);
        assert_eq!(positions("val", "valet-cookbook"), [0, 1, 2]);
        assert_eq!(positions("ch", "Clipboard history"), [0, 10]);
        assert_eq!(positions("cb", "valet-cookbook"), [6, 10]);
    }

    #[test]
    fn no_match() {
        assert_eq!(fuzzy("xyz", "Clipboard"), None);
        assert_eq!(fuzzy("lc", "cl"), None);
        assert_eq!(fuzzy("a", ""), None);
    }

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(
            fuzzy(" ", "anything"),
            Some(Match {
                score: 0,
                positions: vec![]
            })
        );
    }

    #[test]
    fn word_starts_beat_scattered_letters() {
        assert!(score("ch", "Clipboard history") > score("ch", "Launch"));
        assert!(score("bt", "Brave tabs") > score("bt", "debt"));
    }

    #[test]
    fn prefix_and_runs_score_higher() {
        assert!(score("val", "valet") > score("val", "intervals"));
        assert!(score("cal", "Calculator") > score("cal", "Clock and alarms"));
        assert!(score("valet", "valet") > score("valet", "valet-cookbook") - 1);
    }

    #[test]
    fn camel_case_and_digits() {
        assert_eq!(positions("gs", "getString"), [0, 3]);
        assert_eq!(positions("48", "#48 feat"), [1, 2]);
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(positions("CL", "clock"), [0, 1]);
    }

    #[test]
    fn non_ascii_title() {
        assert_eq!(positions("ca", "Café app"), [0, 1]);
        assert_eq!(positions("éa", "Café app"), [3, 5]);
        assert_eq!(positions("ü", "Über"), [0]);
    }

    #[test]
    fn deterministic_ties_prefer_earliest() {
        assert_eq!(positions("a", "banana"), [1]);
    }
}
