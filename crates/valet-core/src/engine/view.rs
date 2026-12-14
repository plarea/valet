//! The serializable snapshot the launcher renders (`engine` spec, View).

use serde::Serialize;

use super::session::{FrameKind, RootEntry, Session};
use super::{SourceState, VIEW_ROWS};
use crate::config::{Command, EscapeMode, KeyChord, Quicklink, RootOrder, Source};
use crate::item::Icon;
use crate::preview::Meta;

/// Everything the launcher shows for the top frame.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    /// Breadcrumb chips; empty in root search.
    pub crumbs: Vec<String>,
    /// The query.
    pub query: String,
    /// Placeholder for an empty query.
    pub placeholder: String,
    /// The Escape hint: `esc` or `esc back`.
    pub escape: String,
    /// Row sections.
    pub sections: Vec<Section>,
    /// Index of the selected row across all sections.
    pub selected: Option<usize>,
    /// Results matching the query.
    pub matched: usize,
    /// All results.
    pub total: usize,
    /// The source's state.
    pub state: SourceState,
    /// Whether to show the activity bar.
    pub busy: bool,
    /// Footer status parts, left to right.
    pub status: Vec<StatusPart>,
    /// What Enter does.
    pub primary: Option<String>,
    /// Every action of the frame, in order.
    pub actions: Vec<PaletteAction>,
    /// The open action palette.
    pub palette: Option<PaletteView>,
    /// A failed source.
    pub banner: Option<Banner>,
    /// A message from an action.
    pub notice: Option<Notice>,
    /// The details pane; `None` when hidden.
    pub preview: Option<PreviewPane>,
    /// Whether the list can show the details pane (the Preview button).
    pub can_preview: bool,
}

/// What the details pane shows (`preview-pane` spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PreviewPane {
    /// A preview.
    Ready {
        /// The title and URL above the body.
        header: Option<PreviewHeader>,
        /// The body.
        body: Option<PreviewBody>,
        /// Details rows.
        meta: Vec<Meta>,
    },
    /// The preview program is running.
    Loading {
        /// Its name, e.g. `readme-preview`.
        program: String,
    },
    /// Nothing to show.
    Empty {
        /// Why, e.g. `intervals doesn’t have a README.`
        message: Option<String>,
        /// Details rows.
        meta: Vec<Meta>,
    },
    /// The preview program failed.
    Failed {
        /// `Preview failed`.
        title: String,
        /// E.g. `readme-preview exited with status 1.`
        message: String,
        /// The last stderr line.
        detail: Option<String>,
        /// The kept stderr, for "Open log".
        log: String,
        /// The item's own details rows.
        meta: Vec<Meta>,
    },
}

/// A preview body, ready to render.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PreviewBody {
    /// Markdown rendered to HTML with formatting elements only.
    Markdown {
        /// The HTML.
        html: String,
    },
    /// Plain text.
    Text {
        /// The text.
        text: String,
    },
    /// A local image.
    Image {
        /// Its `valetpreview:` URL.
        url: String,
    },
}

/// The header of a preview with a `url`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviewHeader {
    /// The item's title.
    pub title: String,
    /// The URL.
    pub url: String,
    /// The item's icon.
    pub icon: Option<Icon>,
}

/// A titled group of rows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Section {
    /// Its heading.
    pub label: String,
    /// Shown faded (cached results after a failure).
    pub dimmed: bool,
    /// The rows.
    pub rows: Vec<Row>,
}

/// One result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    /// The item or command id.
    pub id: String,
    /// The title.
    pub title: String,
    /// The subtitle.
    pub subtitle: Option<String>,
    /// Matched character positions in the title.
    pub positions: Vec<usize>,
    /// A keyword pill.
    pub keyword: Option<String>,
    /// Hotkey key caps, e.g. `["⌘", "⇧", "V"]`.
    pub keys: Vec<String>,
    /// The icon.
    pub icon: Option<Icon>,
}

/// One part of the footer status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusPart {
    /// A key cap before the text.
    pub key: Option<String>,
    /// The text.
    pub text: String,
}

impl StatusPart {
    fn text(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: text.into(),
        }
    }

    fn keyed(key: &str, text: impl Into<String>) -> Self {
        Self {
            key: Some(key.to_owned()),
            text: text.into(),
        }
    }
}

/// An action as listed in the palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaletteAction {
    /// Index for [`Session::run_action`].
    pub index: usize,
    /// Its name.
    pub name: String,
    /// Key caps.
    pub keys: Vec<String>,
    /// Whether it opens a new list.
    pub push: bool,
    /// Matched positions in the name (palette search).
    pub positions: Vec<usize>,
}

/// The open palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaletteView {
    /// Its search text.
    pub query: String,
    /// The selected entry.
    pub selected: usize,
    /// Matching actions.
    pub actions: Vec<PaletteAction>,
}

/// The error banner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Banner {
    /// E.g. `Couldn’t refresh Plarea repos`.
    pub title: String,
    /// E.g. `plarea-repos exited with status 1. Showing results cached 2 h ago.`
    pub message: String,
    /// The last stderr line.
    pub detail: Option<String>,
    /// The kept stderr, for "Open log".
    pub log: String,
}

/// How a notice looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeKind {
    /// A `notify` message.
    Info,
    /// A failed action.
    Error,
}

/// A transient message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notice {
    /// How it looks.
    pub kind: NoticeKind,
    /// The text.
    pub message: String,
}

fn item_row(item: &crate::item::Item, ranked: &crate::ranking::Ranked) -> Row {
    Row {
        id: item.id.as_str().to_owned(),
        title: item.title.clone(),
        subtitle: item.subtitle.clone(),
        positions: ranked.positions.clone(),
        keyword: None,
        keys: Vec::new(),
        icon: item.icon.clone(),
    }
}

impl Session {
    /// The section label of each of the first `count` root rows.
    fn root_labels(&self, count: usize, now: u64) -> Vec<&'static str> {
        let frame = &self.stack[0];
        let ranked = frame.ranked.iter().take(count);
        match self.config.root_order {
            RootOrder::Kind => ranked
                .map(|ranked| match self.root_entry(ranked.index) {
                    Some(RootEntry::Quicklink(..)) => "Quick links",
                    Some(RootEntry::App(_)) => "Applications",
                    _ => "Commands",
                })
                .collect(),
            RootOrder::Use if frame.query.trim().is_empty() => {
                let frequent = self.frequent_root(now).len();
                (0..ranked.len())
                    .map(|row| {
                        if row < frequent {
                            "Frequently used"
                        } else {
                            "Commands"
                        }
                    })
                    .collect()
            }
            RootOrder::Use => ranked.map(|_| "Results").collect(),
        }
    }
}

/// Root search's rows grouped into sections: consecutive rows with the
/// same label (`Commands`, `Quick links`, `Applications`) share one.
fn root_sections(rows: Vec<Row>, labels: &[&str]) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for (row, label) in rows.into_iter().zip(labels) {
        match sections.last_mut() {
            Some(section) if section.label == *label => section.rows.push(row),
            _ => sections.push(Section {
                label: (*label).to_owned(),
                dimmed: false,
                rows: vec![row],
            }),
        }
    }
    sections
}

/// The default icon of a quicklink that searches.
pub(super) const SEARCH_ICON: &str = "search";
/// The default icon of a quicklink without `{{query}}`.
pub(super) const BOOKMARK_ICON: &str = "globe";

/// A quicklink row; `term` is set when the root query is its keyword search.
fn quicklink_row(link: &Quicklink, term: Option<&str>, ranked: &crate::ranking::Ranked) -> Row {
    let (title, subtitle) = match term {
        Some("") => (
            format!("Search {}…", link.name),
            link.url.as_str().to_owned(),
        ),
        Some(term) => (
            format!("Search {} for “{term}”", link.name),
            link.url_for(term),
        ),
        None if link.takes_query() => (
            link.name.clone(),
            format!("Type “{} ” and a search term", link.keyword),
        ),
        None => (link.name.clone(), link.url_for("")),
    };
    let default = if link.takes_query() {
        SEARCH_ICON
    } else {
        BOOKMARK_ICON
    };
    Row {
        id: link.frecency_id(),
        title,
        subtitle: Some(subtitle),
        positions: if term.is_some() {
            Vec::new()
        } else {
            ranked.positions.clone()
        },
        keyword: Some(link.keyword.clone()),
        keys: link
            .hotkey
            .as_ref()
            .map_or_else(Vec::new, KeyChord::symbols),
        icon: Some(
            link.icon
                .clone()
                .unwrap_or_else(|| Icon::Symbol(default.to_owned())),
        ),
    }
}

/// `just now`, `5 min ago`, `2 h ago`, `3 d ago`.
#[must_use]
pub fn ago(now: u64, then: u64) -> String {
    let seconds = now.saturating_sub(then);
    match seconds {
        0..60 => "just now".to_owned(),
        60..3_600 => format!("{} min ago", seconds / 60),
        3_600..86_400 => format!("{} h ago", seconds / 3_600),
        _ => format!("{} d ago", seconds / 86_400),
    }
}

fn command_subtitle(command: &Command) -> String {
    let Some(source) = &command.source else {
        return command
            .direct_action()
            .map_or_else(String::new, action_label);
    };
    match source {
        Source::Builtin(name) => format!("builtin:{name}"),
        Source::Exec(exec) => exec.id.clone().unwrap_or_else(|| {
            exec.argv
                .first()
                .map_or_else(String::new, |program| program.as_str().to_owned())
        }),
    }
}

/// `builtin:clipboard.clear`, or an exec action's program.
fn action_label(action: &crate::config::Action) -> String {
    match &action.kind {
        crate::config::ActionKind::Builtin { name, .. } => format!("builtin:{name}"),
        crate::config::ActionKind::Exec { argv, .. } => argv
            .first()
            .map_or_else(String::new, |program| program.as_str().to_owned()),
        crate::config::ActionKind::Push { .. } => String::new(),
    }
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

impl Session {
    /// The snapshot of the top frame at `now` (Unix seconds), with at most
    /// [`VIEW_ROWS`] rows (more to reach the selection).
    #[must_use]
    pub fn view(&self, now: u64) -> View {
        self.view_with_limit(now, VIEW_ROWS)
    }

    /// [`Self::view`] with at most `limit` rows (more to reach the selection).
    #[must_use]
    pub fn view_with_limit(&self, now: u64, limit: usize) -> View {
        let frame = self.top();
        let depth = self.stack.len();
        let at_root = matches!(frame.kind, FrameKind::Root);
        let rows = self.rows(limit);
        let label = frame.kind.label().unwrap_or_default().to_owned();
        let cached_failure = matches!(
            frame.state,
            SourceState::Failed {
                cached_at: Some(_),
                ..
            }
        );
        let section_label = if at_root {
            "Commands"
        } else if cached_failure {
            "Cached results"
        } else {
            "Results"
        };
        let selected = (!rows.is_empty()).then_some(frame.selected);
        let sections = if rows.is_empty() {
            Vec::new()
        } else if at_root {
            let labels = self.root_labels(rows.len(), now);
            root_sections(rows, &labels)
        } else {
            vec![Section {
                label: section_label.to_owned(),
                dimmed: cached_failure,
                rows,
            }]
        };
        let total = if at_root {
            self.config.commands.len()
        } else {
            frame.items.len()
        };
        let placeholder = if at_root {
            "Search commands and apps…".to_owned()
        } else if depth <= 2 {
            format!("Search {label}")
        } else {
            format!("Filter {}", label.to_lowercase())
        };
        let actions = self.palette_entries("");
        View {
            crumbs: frame.crumbs.clone(),
            query: frame.query.clone(),
            placeholder,
            escape: if depth > 2 && self.config.escape == EscapeMode::Back {
                "esc back"
            } else {
                "esc"
            }
            .to_owned(),
            sections,
            selected,
            matched: frame.ranked.len(),
            total,
            // Root search's apps load quietly.
            state: if at_root {
                SourceState::Idle
            } else {
                frame.state.clone()
            },
            busy: !at_root
                && matches!(
                    frame.state,
                    SourceState::Loading | SourceState::Streaming | SourceState::Refreshing { .. }
                ),
            status: self.status(now),
            primary: self.primary(),
            palette: self.palette.as_ref().map(|palette| PaletteView {
                query: palette.query.clone(),
                selected: palette.selected,
                actions: self.palette_entries(&palette.query),
            }),
            actions,
            banner: self.banner(now),
            notice: self.notice.clone(),
            preview: self.preview_pane(),
            can_preview: self.can_preview(),
        }
    }

    fn rows(&self, limit: usize) -> Vec<Row> {
        let frame = self.top();
        let limit = limit.max(frame.selected + 1);
        let at_root = matches!(frame.kind, FrameKind::Root);
        frame
            .ranked
            .iter()
            .take(limit)
            .filter_map(|ranked| {
                if at_root {
                    let command = match self.root_entry(ranked.index)? {
                        RootEntry::Command(command) => command,
                        RootEntry::App(item) => return Some(item_row(item, ranked)),
                        RootEntry::Quicklink(index, link) => {
                            let term = self
                                .active_quicklink()
                                .filter(|(active, _)| *active == index)
                                .map(|(_, term)| term);
                            return Some(quicklink_row(link, term, ranked));
                        }
                    };
                    Some(Row {
                        id: command.id.clone(),
                        title: command.name.clone(),
                        subtitle: Some(command_subtitle(command)),
                        positions: ranked.positions.clone(),
                        keyword: command.keyword.clone(),
                        keys: command
                            .hotkey
                            .as_ref()
                            .map_or_else(Vec::new, KeyChord::symbols),
                        icon: command.icon.clone(),
                    })
                } else {
                    frame
                        .items
                        .get(ranked.index)
                        .map(|item| item_row(item, ranked))
                }
            })
            .collect()
    }

    fn palette_entries(&self, query: &str) -> Vec<PaletteAction> {
        let actions = self.actions();
        self.palette_actions(query)
            .into_iter()
            .filter_map(|(index, positions)| {
                let action = actions.get(index)?;
                Some(PaletteAction {
                    index,
                    name: action.name.clone(),
                    keys: action.keys.first().map_or_else(Vec::new, KeyChord::symbols),
                    push: matches!(action.kind, crate::config::ActionKind::Push { .. }),
                    positions,
                })
            })
            .collect()
    }

    fn primary(&self) -> Option<String> {
        let frame = self.top();
        if matches!(frame.kind, FrameKind::Root) {
            let selected = frame
                .ranked
                .get(frame.selected)
                .and_then(|ranked| self.root_entry(ranked.index));
            match selected {
                Some(RootEntry::Command(command)) => {
                    return Some(
                        command.direct_action().map_or_else(
                            || "Open command".to_owned(),
                            |action| action.name.clone(),
                        ),
                    );
                }
                Some(RootEntry::Quicklink(index, link)) => {
                    let active = self
                        .active_quicklink()
                        .filter(|(active, _)| *active == index);
                    return match active {
                        Some((_, "")) if link.takes_query() => None,
                        Some(_) => Some("Search".to_owned()),
                        None if link.takes_query() => Some("Type search".to_owned()),
                        None => Some("Open".to_owned()),
                    };
                }
                Some(RootEntry::App(_)) => {}
                None => return None,
            }
        }
        let enter = crate::config::KeyChord::enter();
        self.actions()
            .iter()
            .find(|action| action.keys.contains(&enter))
            .map(|action| action.name.clone())
    }

    fn status(&self, now: u64) -> Vec<StatusPart> {
        let frame = self.top();
        if matches!(frame.kind, FrameKind::Root) {
            if !frame.query.is_empty()
                && let Some(ranked) = frame.ranked.get(frame.selected)
                && let Some(RootEntry::Command(command)) = self.root_entry(ranked.index)
            {
                return vec![StatusPart::keyed(
                    "⇥",
                    format!("Search in {}", command.name),
                )];
            }
            let file = self.config.files.first().map_or_else(
                || "no configuration".to_owned(),
                |path| {
                    path.file_name()
                        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
                },
            );
            return vec![
                StatusPart::text(file),
                StatusPart::text(plural(self.config.commands.len(), "command")),
            ];
        }
        let mut parts = Vec::new();
        if self.stack.len() > 2 && self.config.escape == EscapeMode::Back {
            let back = &frame.crumbs[frame.crumbs.len().saturating_sub(2)];
            parts.push(StatusPart::keyed("esc", format!("Back to {back}")));
        } else {
            parts.push(StatusPart::text(frame.kind.label().unwrap_or_default()));
        }
        let (matched, total) = (frame.ranked.len(), frame.items.len());
        match &frame.state {
            SourceState::Loading => parts.push(StatusPart::text("Loading…")),
            SourceState::Streaming => {
                parts.push(StatusPart::text(plural(total, "item")));
                parts.push(StatusPart::text("Loading…"));
            }
            SourceState::Refreshing { .. } => {
                parts.push(StatusPart::text(count(&frame.query, matched, total)));
                parts.push(StatusPart::text("Refreshing…"));
            }
            SourceState::Failed {
                cached_at: Some(_), ..
            } => {
                parts.push(StatusPart::text(format!("{total} cached")));
                parts.push(StatusPart::text("Refresh failed"));
            }
            SourceState::Failed { .. } => parts.push(StatusPart::text("Failed")),
            SourceState::Ready { cached_at } => {
                parts.push(StatusPart::text(count(&frame.query, matched, total)));
                if let Some(cached_at) = cached_at {
                    parts.push(StatusPart::text(format!("cached {}", ago(now, *cached_at))));
                }
            }
            SourceState::Idle => parts.push(StatusPart::text(count(&frame.query, matched, total))),
        }
        parts
    }

    fn banner(&self, now: u64) -> Option<Banner> {
        let frame = self.top();
        if matches!(frame.kind, FrameKind::Root) {
            return None;
        }
        let SourceState::Failed { failure, cached_at } = &frame.state else {
            return None;
        };
        let label = frame.kind.label().unwrap_or_default();
        let (title, message) = match cached_at {
            Some(cached_at) => (
                format!("Couldn’t refresh {label}"),
                format!(
                    "{}. Showing results cached {}.",
                    failure.summary,
                    ago(now, *cached_at)
                ),
            ),
            None => (
                format!("Couldn’t load {label}"),
                format!("{}.", failure.summary),
            ),
        };
        Some(Banner {
            title,
            message,
            detail: failure.last_stderr_line().map(str::to_owned),
            log: failure.stderr.clone(),
        })
    }
}

fn count(query: &str, matched: usize, total: usize) -> String {
    if query.is_empty() {
        plural(total, "item")
    } else {
        format!("{matched} of {total}")
    }
}

#[cfg(test)]
mod tests {
    use super::ago;

    #[test]
    fn ages() {
        assert_eq!(ago(100, 100), "just now");
        assert_eq!(ago(400, 100), "5 min ago");
        assert_eq!(ago(7_300, 100), "2 h ago");
        assert_eq!(ago(3 * 86_400, 0), "3 d ago");
        assert_eq!(ago(0, 100), "just now");
    }
}
