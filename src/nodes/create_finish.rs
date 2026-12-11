use anda::Node;
use serde_json::json;

use crate::nodes::print_json;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum CreateFinishOutcome {
    Done,
}

/// Prints the created note's summary, for `create`. Terminal.
pub struct CreateFinishNode;

impl<E: Console> Node<State, E> for CreateFinishNode {
    type Outcome = CreateFinishOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, CreateFinishOutcome) {
        if let Some(note) = &state.note {
            print_json(
                env,
                &json!({
                    "id": note.id,
                    "title": note.title,
                    "tags": note.tags,
                    "created": note.created,
                    "links": state.links,
                }),
            );
        }
        (state, CreateFinishOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::Link;

    #[test]
    fn prints_the_summary_with_caller_form_links() {
        let mut env = ScriptedEnv::default();
        let state = State {
            note: Some(note("a", "A", "body")),
            links: vec![Link {
                to_id: "o".into(),
                relation: "r".into(),
            }],
            ..State::default()
        };

        let (_, outcome) = CreateFinishNode.run(state, &mut env);

        assert_eq!(outcome, CreateFinishOutcome::Done);
        assert_eq!(
            env.printed_json(),
            json!({"id":"a","title":"A","tags":[],"created":"2026-01-01T00:00:00.000Z",
                   "links":[{"toId":"o","relation":"r"}]})
        );
    }

    #[test]
    fn prints_nothing_without_a_note() {
        let mut env = ScriptedEnv::default();

        let (_, outcome) = CreateFinishNode.run(State::default(), &mut env);

        assert_eq!(outcome, CreateFinishOutcome::Done);
        assert!(env.printed().is_empty());
    }
}
