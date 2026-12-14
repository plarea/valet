//! Platform-independent core of Valet: item model, plugin protocol, engine,
//! ranking and configuration.
//!
//! This crate must not depend on any platform crate; see
//! `docs/decisions/0003-rust-with-platform-abstraction.md`.
//!
//! # Example
//!
//! Parsing source output, one outcome per line:
//!
//! ```
//! use valet_core::jsonl::{JsonLines, Outcome};
//!
//! let output = "{\"id\": \"a\", \"title\": \"Alpha\"}\nnot json\n";
//! for line in JsonLines::new(output.as_bytes()) {
//!     match line.unwrap().outcome {
//!         Outcome::Item { item, .. } => assert_eq!(item.title, "Alpha"),
//!         Outcome::Invalid(err) => assert_eq!(err.line, 2),
//!         other => unreachable!("{other:?}"),
//!     }
//! }
//! ```

pub mod builtins;
pub mod cache;
pub mod config;
pub mod engine;
pub mod environment;
pub mod frecency;
pub mod init;
pub mod item;
pub mod jsonl;
pub mod mapping;
pub mod matcher;
pub mod preview;
pub mod protocol;
pub mod ranking;
pub mod status;
mod suggest;
pub mod template;
