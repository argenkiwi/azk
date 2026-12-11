use anda::Node;
use serde_json::json;

use crate::nodes::print_json;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum ReindexFinishOutcome {
    Done,
}

/// Prints the `reindex` summary. Terminal.
pub struct ReindexFinishNode;

impl<E: Console> Node<State, E> for ReindexFinishNode {
    type Outcome = ReindexFinishOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, ReindexFinishOutcome) {
        let (indexed, updated, removed, total) = state.queue_summary();
        print_json(
            env,
            &json!({ "indexed": indexed, "updated": updated, "removed": removed, "total": total }),
        );
        (state, ReindexFinishOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    #[test]
    fn prints_the_counters() {
        let mut env = ScriptedEnv::default();
        let state = State {
            indexed: 1,
            updated: 2,
            removed: 3,
            total: 4,
            ..State::default()
        };

        let (_, outcome) = ReindexFinishNode.run(state, &mut env);

        assert_eq!(outcome, ReindexFinishOutcome::Done);
        assert_eq!(
            env.printed_json(),
            json!({"indexed":1,"updated":2,"removed":3,"total":4})
        );
    }
}
