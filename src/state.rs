use std::collections::VecDeque;

use crate::model::{Hit, Link, Note};
use crate::nodes::DEFAULT_LIMIT;

/// The command verb parsed from the command line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verb {
    Search,
    Create,
    Get,
    Update,
    Delete,
    Link,
    Reindex,
    #[default]
    Help,
}

impl Verb {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::Create => "create",
            Self::Get => "get",
            Self::Update => "update",
            Self::Delete => "delete",
            Self::Link => "link",
            Self::Reindex => "reindex",
            Self::Help => "help",
        }
    }
}

/// Shared state passed through every node of the `azk` graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Command-line arguments, without the program name (and stripped of the verb after `Dispatch`).
    pub args: Vec<String>,
    pub verb: Verb,
    /// Usage message queued by an input/arg node. Its presence triggers `Usage` and exit 1.
    pub usage: Option<String>,
    /// Error message already printed as `{ "error": ... }` by a failing node.
    pub error: Option<String>,
    /// Note id being worked on (`get`, `update`, `delete`, `reindex` cursor).
    pub id: Option<String>,
    /// Note read from disk or assembled in memory.
    pub note: Option<Note>,
    /// Caller-supplied note fields (`create`, `update`).
    pub title: Option<String>,
    pub body: Option<String>,
    pub tags: Option<Vec<String>>,
    /// Link source/target/relation (`create`, `link`).
    pub from_id: Option<String>,
    pub to_id: Option<String>,
    pub relation: Option<String>,
    pub links: Vec<Link>,
    /// Text queued for embedding and the vector it produced.
    pub text_to_embed: Option<String>,
    pub embedding: Option<Vec<f32>>,
    /// Search query, limit, and rankings awaiting the blend.
    pub query: Option<String>,
    pub limit: Option<usize>,
    pub keyword_results: Vec<Hit>,
    pub semantic_results: Vec<Hit>,
    /// Reindex queue and counters.
    pub all_ids: Vec<String>,
    pub remaining_ids: VecDeque<String>,
    pub indexed: usize,
    pub updated: usize,
    pub total: usize,
    pub removed: usize,
    /// Help topic (`general` or a verb).
    pub topic: String,
}

impl State {
    pub fn new(args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            args: args.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn query(&self) -> &str {
        self.query.as_deref().unwrap_or_default()
    }

    #[must_use]
    pub fn limit(&self) -> usize {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }

    /// Replaces the reindex queue and zeroes the counters.
    pub fn seed_queue(&mut self, ids: Vec<String>) {
        self.total = ids.len();
        self.remaining_ids = ids.iter().cloned().collect();
        self.all_ids = ids;
        self.indexed = 0;
        self.updated = 0;
    }

    /// Takes the next note id off the reindex queue.
    pub fn take_next(&mut self) -> Option<String> {
        self.remaining_ids.pop_front()
    }

    /// `(indexed, updated, removed, total)`
    #[must_use]
    pub fn queue_summary(&self) -> (usize, usize, usize, usize) {
        (self.indexed, self.updated, self.removed, self.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_queue_resets_counters_and_drains_in_order() {
        let mut state = State {
            indexed: 3,
            updated: 2,
            ..State::default()
        };
        state.seed_queue(vec!["a".into(), "b".into()]);
        assert_eq!(state.queue_summary(), (0, 0, 0, 2));
        assert_eq!(state.take_next().as_deref(), Some("a"));
        assert_eq!(state.take_next().as_deref(), Some("b"));
        assert_eq!(state.take_next(), None);
    }

    #[test]
    fn search_defaults_query_empty_and_limit_five() {
        let state = State::default();
        assert_eq!(state.query(), "");
        assert_eq!(state.limit(), DEFAULT_LIMIT);
    }
}
