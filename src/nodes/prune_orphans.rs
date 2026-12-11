use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`PruneOrphansNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum PruneOrphansOutcome {
    Pruned,
    /// The index rejected the prune; the error was printed.
    Failed,
}

/// Drops index entries whose Markdown file no longer exists, so a note deleted by hand
/// disappears from search. Used by `reindex`.
pub struct PruneOrphansNode;

impl<E: Index + Console> Node<State, E> for PruneOrphansNode {
    type Outcome = PruneOrphansOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, PruneOrphansOutcome) {
        match env.prune(&state.all_ids) {
            Ok(removed) => {
                state.removed = removed;
                (state, PruneOrphansOutcome::Pruned)
            }
            Err(e) => {
                fail(env, &mut state, e);
                (state, PruneOrphansOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    fn indexed(ids: &[&str]) -> ScriptedEnv {
        let mut env = ScriptedEnv::default();
        for id in ids {
            env.upsert(&note(id, id, id), None).unwrap();
        }
        env
    }

    fn listing(ids: &[&str]) -> State {
        State {
            all_ids: ids.iter().map(|id| (*id).to_string()).collect(),
            ..State::default()
        }
    }

    #[test]
    fn drops_entries_without_a_file_and_counts_them() {
        let mut env = indexed(&["a", "gone"]);

        let (state, outcome) = PruneOrphansNode.run(listing(&["a"]), &mut env);

        assert_eq!(outcome, PruneOrphansOutcome::Pruned);
        assert_eq!(state.removed, 1);
        assert!(!env.indexed.contains_key("gone"));
        assert!(env.indexed.contains_key("a"));
    }

    #[test]
    fn fails_and_counts_nothing_when_the_index_rejects_the_prune() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..ScriptedEnv::default()
        };

        let (state, outcome) = PruneOrphansNode.run(listing(&["a"]), &mut env);

        assert_eq!(outcome, PruneOrphansOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json()["error"], "index is broken");
        assert_eq!(state.removed, 0);
    }
}
