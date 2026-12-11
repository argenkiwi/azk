use anda::Node;
use serde_json::json;

use crate::nodes::print_json;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum LinkFinishOutcome {
    Done,
}

/// Prints the `link` confirmation. Terminal.
pub struct LinkFinishNode;

impl<E: Console> Node<State, E> for LinkFinishNode {
    type Outcome = LinkFinishOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, LinkFinishOutcome) {
        print_json(
            env,
            &json!({
                "fromId": state.from_id,
                "toId": state.to_id,
                "relation": state.relation,
                "linked": true,
            }),
        );
        (state, LinkFinishOutcome::Done)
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
            from_id: Some("a".into()),
            to_id: Some("b".into()),
            relation: Some("r".into()),
            ..State::default()
        };

        let (_, outcome) = LinkFinishNode.run(state, &mut env);

        assert_eq!(outcome, LinkFinishOutcome::Done);
        assert_eq!(
            env.printed_json(),
            json!({"fromId":"a","toId":"b","relation":"r","linked":true})
        );
    }
}
