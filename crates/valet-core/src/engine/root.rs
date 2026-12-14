//! Root search ordered by use (rank-root-by-use): one ranked list of
//! commands, quicklinks and apps, learned queries, and the frequently used
//! entries shown for an empty query.

use super::ROOT_NAMESPACE;
use super::session::{RootEntry, Session};
use crate::frecency::query_namespace;
use crate::ranking::{Candidate, Ranked, rank_learned};

/// At most this many entries in `Frequently used` (D4).
pub(super) const FREQUENT_LIMIT: usize = 8;

/// Root frecency an entry needs to be listed as frequently used (D4).
pub(super) const FREQUENT_THRESHOLD: f64 = 0.1;

impl Session {
    /// The frecency id of root entry `index`.
    pub(super) fn root_id(&self, index: usize) -> Option<String> {
        Some(match self.root_entry(index)? {
            RootEntry::Command(command) => command.id.clone(),
            RootEntry::Quicklink(_, link) => link.frecency_id(),
            RootEntry::App(item) => item.id.as_str().to_owned(),
        })
    }

    /// Number of root entries: commands, quicklinks, then loaded apps.
    fn root_len(&self) -> usize {
        self.config.commands.len() + self.config.quicklinks.len() + self.stack[0].items.len()
    }

    /// Root entries with frecency above the threshold, highest first, at
    /// most [`FREQUENT_LIMIT`] (ties keep config order).
    pub(super) fn frequent_root(&self, now: u64) -> Vec<Ranked> {
        let mut frequent: Vec<Ranked> = (0..self.root_len())
            .filter_map(|index| {
                let id = self.root_id(index)?;
                let score = self.frecency.value(ROOT_NAMESPACE, &id, now);
                (score > FREQUENT_THRESHOLD).then_some(Ranked {
                    index,
                    positions: Vec::new(),
                    score,
                })
            })
            .collect();
        frequent.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.index.cmp(&b.index)));
        frequent.truncate(FREQUENT_LIMIT);
        frequent
    }

    /// One list ranked by match, frecency and learned queries; with an
    /// empty query, frequently used entries then the other commands.
    pub(super) fn rank_root_by_use(&self, now: u64) -> Vec<Ranked> {
        let frame = &self.stack[0];
        if frame.query.trim().is_empty() {
            let mut ranked = self.frequent_root(now);
            let listed: Vec<usize> = ranked.iter().map(|entry| entry.index).collect();
            ranked.extend(
                (0..self.config.commands.len())
                    .filter(|index| !listed.contains(index))
                    .map(|index| Ranked {
                        index,
                        positions: Vec::new(),
                        score: 0.0,
                    }),
            );
            return ranked;
        }
        let active = self.active_quicklink().map(|(link, _)| link);
        let commands = self.config.commands.len();
        let links = self.config.quicklinks.len();
        let ids: Vec<String> = (0..self.root_len())
            .map(|index| self.root_id(index).unwrap_or_default())
            .collect();
        let mut keywords: Vec<Vec<String>> = Vec::with_capacity(ids.len());
        let mut titles: Vec<&str> = Vec::with_capacity(ids.len());
        for command in &self.config.commands {
            keywords.push(command.keyword.iter().cloned().collect());
            titles.push(&command.name);
        }
        for link in &self.config.quicklinks {
            keywords.push(vec![link.keyword.clone()]);
            titles.push(&link.name);
        }
        for item in &frame.items {
            keywords.push(item.keywords.clone());
            titles.push(&item.title);
        }
        let candidates: Vec<Candidate<'_>> = titles
            .iter()
            .zip(&keywords)
            .zip(&ids)
            .map(|((title, keywords), id)| Candidate {
                title,
                keywords,
                frecency: self.frecency.value(ROOT_NAMESPACE, id, now),
            })
            .collect();
        let learned = self.frecency.learned(ROOT_NAMESPACE, &frame.query, now);
        let mut ranked = rank_learned(&candidates, &frame.query, |index| {
            learned.get(ids[index].as_str()).copied().unwrap_or(0.0)
        });
        if let Some(link) = active {
            // `npm react`: the keyword search goes first, other quicklinks
            // are not offered.
            ranked.retain(|entry| !(commands..commands + links).contains(&entry.index));
            ranked.insert(
                0,
                Ranked {
                    index: commands + link,
                    positions: Vec::new(),
                    score: f64::MAX,
                },
            );
        }
        ranked
    }

    /// Records that the selected root entry was chosen after typing the
    /// current query (learned queries, D2). Not while a quicklink's term is
    /// typed.
    pub(super) fn learn_root_choice(&mut self, now: u64) {
        if !self.at_root() || self.palette.is_some() || self.active_quicklink().is_some() {
            return;
        }
        let frame = &self.stack[0];
        let Some(namespace) = query_namespace(ROOT_NAMESPACE, &frame.query) else {
            return;
        };
        let Some(id) = frame
            .ranked
            .get(frame.selected)
            .and_then(|entry| self.root_id(entry.index))
        else {
            return;
        };
        self.frecency.record(&namespace, &id, now);
    }
}
