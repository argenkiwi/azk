use anda::Node;
use serde_json::json;

use crate::nodes::print_json;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum UpdateFinishOutcome {
    Done,
}

/// Prints the `update` confirmation. Terminal.
pub struct UpdateFinishNode;

impl<E: Console> Node<State, E> for UpdateFinishNode {
    type Outcome = UpdateFinishOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, UpdateFinishOutcome) {
        let id = state.id.clone().unwrap_or_default();
        print_json(env, &json!({ "id": id, "updated": true }));
        (state, UpdateFinishOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    #[test]
    fn prints_the_confirmation() {
        let mut env = ScriptedEnv::default();
        let state = State {
            id: Some("a".into()),
            ..State::default()
        };

        let (_, outcome) = UpdateFinishNode.run(state, &mut env);

        assert_eq!(outcome, UpdateFinishOutcome::Done);
        assert_eq!(env.printed_json(), json!({"id":"a","updated":true}));
    }
}
