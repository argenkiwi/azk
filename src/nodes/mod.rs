//! Nodes of the `azk` graph.

mod create_finish;
mod create_init;
mod create_input;
mod create_links;
mod delete;
mod detect_change;
mod dispatch;
mod embed;
mod exists_check;
mod get;
mod help_input;
mod help_print;
mod id_arg;
mod index_upsert;
mod link_finish;
mod link_input;
mod link_validate;
mod merge_rank;
mod prune_orphans;
mod reindex_finish;
mod reindex_list;
mod reindex_next;
mod replace_links;
mod search_input;
mod search_keyword;
mod search_semantic;
mod update_finish;
mod update_input;
mod update_merge;
mod usage;
mod write_note;

pub use create_finish::{CreateFinishNode, CreateFinishOutcome};
pub use create_init::{CreateInitNode, CreateInitOutcome};
pub use create_input::{CreateInputNode, CreateInputOutcome};
pub use create_links::{CreateLinksNode, CreateLinksOutcome};
pub use delete::{DeleteNode, DeleteOutcome};
pub use detect_change::{DetectChangeNode, DetectChangeOutcome};
pub use dispatch::{DispatchNode, DispatchOutcome};
pub use embed::{EmbedNode, EmbedOutcome};
pub use exists_check::{ExistsCheckNode, ExistsCheckOutcome};
pub use get::{GetNode, GetOutcome};
pub use help_input::{HelpInputNode, HelpInputOutcome};
pub use help_print::{HelpPrintNode, HelpPrintOutcome};
pub use id_arg::{IdArgNode, IdArgOutcome};
pub use index_upsert::{IndexUpsertNode, IndexUpsertOutcome};
pub use link_finish::{LinkFinishNode, LinkFinishOutcome};
pub use link_input::{LinkInputNode, LinkInputOutcome};
pub use link_validate::{LinkValidateNode, LinkValidateOutcome};
pub use merge_rank::{MergeRankNode, MergeRankOutcome};
pub use prune_orphans::{PruneOrphansNode, PruneOrphansOutcome};
pub use reindex_finish::{ReindexFinishNode, ReindexFinishOutcome};
pub use reindex_list::{ReindexListNode, ReindexListOutcome};
pub use reindex_next::{ReindexNextNode, ReindexNextOutcome};
pub use replace_links::{ReplaceLinksNode, ReplaceLinksOutcome};
pub use search_input::{DEFAULT_LIMIT, SearchInputNode, SearchInputOutcome};
pub use search_keyword::{SearchKeywordNode, SearchKeywordOutcome};
pub use search_semantic::{SearchSemanticNode, SearchSemanticOutcome};
pub use update_finish::{UpdateFinishNode, UpdateFinishOutcome};
pub use update_input::{UpdateInputNode, UpdateInputOutcome};
pub use update_merge::{UpdateMergeNode, UpdateMergeOutcome};
pub use usage::{UsageNode, UsageOutcome};
pub use write_note::{WriteNoteNode, WriteNoteOutcome};

use crate::model::Hit;
use crate::ports::Console;
use crate::state::State;

/// Prints one JSON value to stdout.
pub(crate) fn print_json(console: &mut impl Console, value: &serde_json::Value) {
    console.write_line(&value.to_string());
}

/// Prints `{ "error": message }` and records the message on `state`.
pub(crate) fn fail(console: &mut impl Console, state: &mut State, message: String) {
    print_json(console, &serde_json::json!({ "error": message }));
    state.error = Some(message);
}

/// The guides are compiled in, so an installed binary needs no access to its source directory.
const GUIDES: [(&str, &str); 9] = [
    ("general", include_str!("../guides/general.md")),
    ("search", include_str!("../guides/search.md")),
    ("create", include_str!("../guides/create.md")),
    ("get", include_str!("../guides/get.md")),
    ("update", include_str!("../guides/update.md")),
    ("delete", include_str!("../guides/delete.md")),
    ("link", include_str!("../guides/link.md")),
    ("reindex", include_str!("../guides/reindex.md")),
    ("help", include_str!("../guides/help.md")),
];

/// The guide for `topic` (`general` or a verb), if there is one.
pub(crate) fn guide(topic: &str) -> Option<&'static str> {
    GUIDES.iter().find(|(t, _)| *t == topic).map(|(_, g)| *g)
}

/// Every verb with a guide, in help order.
pub(crate) fn verbs() -> Vec<&'static str> {
    GUIDES.iter().skip(1).map(|(t, _)| *t).collect()
}

/// Scores hits (best first) by rank position, so the keyword and semantic rankings can be added.
pub(crate) fn by_position(hits: Vec<Hit>) -> Vec<Hit> {
    hits.into_iter()
        .enumerate()
        .map(|(position, hit)| Hit {
            score: 1.0 / (60.0 + position as f64 + 1.0),
            ..hit
        })
        .collect()
}
