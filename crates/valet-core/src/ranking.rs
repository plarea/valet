//! Result order: fuzzy match score plus frecency (`ranking` spec).

use crate::matcher::fuzzy;

/// Score taken off keyword-only matches, so title matches win ties.
const KEYWORD_PENALTY: f64 = 4.0;

/// Weight of `ln(1 + frecency)` in the final score.
const FRECENCY_WEIGHT: f64 = 8.0;

/// Weight of `ln(1 + learned)` in root search (rank-root-by-use D3).
const LEARNED_WEIGHT: f64 = 20.0;

/// Something that can be ranked.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    /// Matched and highlighted.
    pub title: &'a str,
    /// Matched without highlights.
    pub keywords: &'a [String],
    /// Its frecency.
    pub frecency: f64,
}

/// A ranked candidate.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    /// Index in the input.
    pub index: usize,
    /// Matched character positions in the title.
    pub positions: Vec<usize>,
    /// Final score; higher is better.
    pub score: f64,
}

/// Ranks `candidates` for `query`, dropping non-matches. Ties keep input
/// order.
#[must_use]
pub fn rank(candidates: &[Candidate<'_>], query: &str) -> Vec<Ranked> {
    rank_learned(candidates, query, |_| 0.0)
}

/// [`rank`] plus a learned-query score per candidate index, weighted by
/// `20 · ln(1 + learned)` (root search).
#[must_use]
pub fn rank_learned(
    candidates: &[Candidate<'_>],
    query: &str,
    learned: impl Fn(usize) -> f64,
) -> Vec<Ranked> {
    let empty = query.trim().is_empty();
    let mut ranked: Vec<Ranked> = candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            let bonus = FRECENCY_WEIGHT * candidate.frecency.max(0.0).ln_1p()
                + LEARNED_WEIGHT * learned(index).max(0.0).ln_1p();
            if empty {
                return Some(Ranked {
                    index,
                    positions: Vec::new(),
                    score: bonus,
                });
            }
            let (score, positions) = if let Some(found) = fuzzy(query, candidate.title) {
                (f64::from(found.score), found.positions)
            } else {
                let best = candidate
                    .keywords
                    .iter()
                    .filter_map(|keyword| fuzzy(query, keyword))
                    .map(|found| found.score)
                    .max()?;
                (f64::from(best) - KEYWORD_PENALTY, Vec::new())
            };
            Some(Ranked {
                index,
                positions,
                score: score + bonus,
            })
        })
        .collect();
    ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.index.cmp(&b.index)));
    ranked
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn candidates<'a>(titles: &'a [&'a str], frecency: &[f64]) -> Vec<Candidate<'a>> {
        titles
            .iter()
            .enumerate()
            .map(|(i, title)| Candidate {
                title,
                keywords: &[],
                frecency: frecency.get(i).copied().unwrap_or(0.0),
            })
            .collect()
    }

    fn order(ranked: &[Ranked]) -> Vec<usize> {
        ranked.iter().map(|r| r.index).collect()
    }

    #[test]
    fn empty_query() {
        let titles = ["a", "b", "c", "d"];
        let ranked = rank(&candidates(&titles, &[0.0, 0.0, 3.0]), "");
        assert_eq!(order(&ranked), [2, 0, 1, 3]);
    }

    #[test]
    fn equal_scores_keep_source_order() {
        let titles = ["valet one", "valet two"];
        assert_eq!(order(&rank(&candidates(&titles, &[]), "valet")), [0, 1]);
    }

    #[test]
    fn non_matches_are_hidden() {
        let titles = ["Clock", "Calculator", "Notes"];
        let ranked = rank(&candidates(&titles, &[]), "cl");
        assert_eq!(order(&ranked), [0, 1]);
        assert_eq!(ranked[0].positions, [0, 1]);
        assert_eq!(ranked[1].positions, [0, 2]);
    }

    #[test]
    fn frecency_breaks_near_ties_but_not_better_matches() {
        let titles = ["valet-cookbook", "valet"];
        let ranked = rank(&candidates(&titles, &[5.0, 0.0]), "valet");
        assert_eq!(order(&ranked), [0, 1]);
        let titles = ["intervals", "valet"];
        let ranked = rank(&candidates(&titles, &[5.0, 0.0]), "val");
        assert_eq!(order(&ranked), [1, 0]);
    }

    #[test]
    fn keyword_match() {
        let keywords = vec!["vscode".to_owned()];
        let candidates = [
            Candidate {
                title: "Code",
                keywords: &keywords,
                frecency: 0.0,
            },
            Candidate {
                title: "Preview",
                keywords: &[],
                frecency: 0.0,
            },
        ];
        let ranked = rank(&candidates, "vsc");
        assert_eq!(order(&ranked), [0]);
        assert_eq!(ranked[0].positions, Vec::<usize>::new());
    }

    #[test]
    fn large_lists() {
        let titles: Vec<String> = (0..10_000)
            .map(|i| format!("plarea/repository-{i} feature branch {}", i * 7))
            .collect();
        let candidates: Vec<Candidate<'_>> = titles
            .iter()
            .map(|title| Candidate {
                title,
                keywords: &[],
                frecency: 0.0,
            })
            .collect();
        let start = Instant::now();
        let ranked = rank(&candidates, "repfb");
        let elapsed = start.elapsed();
        assert_eq!(ranked.len(), 10_000);
        // The spec's 50 ms applies to release builds; debug builds are ~10× slower.
        let budget = if cfg!(debug_assertions) { 1_000 } else { 50 };
        assert!(elapsed.as_millis() < budget, "{elapsed:?}");
    }
}
