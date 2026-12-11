use anda::Node;
use serde_json::json;

use crate::nodes::{fail, print_json};
use crate::ports::{Console, Index};
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum GetOutcome {
    Done,
    Failed,
}

/// Prints the note the existence check read, with every link touching it in either direction.
/// Terminal.
pub struct GetNode;

impl<E: Index + Console> Node<State, E> for GetNode {
    type Outcome = GetOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, GetOutcome) {
        let Some(note) = state.note.clone() else {
            fail(env, &mut state, "no note to get".into());
            return (state, GetOutcome::Failed);
        };
        match env.links_for(&note.id) {
            Ok(links) => {
                print_json(
                    env,
                    &json!({
                        "id": note.id,
                        "title": note.title,
                        "tags": note.tags,
                        "created": note.created,
                        "updated": note.updated,
                        "body": note.body,
                        "links": links,
                    }),
                );
                (state, GetOutcome::Done)
            }
            Err(e) => {
                fail(env, &mut state, e);
                (state, GetOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::{Link, Note};

    fn get(env: &mut ScriptedEnv, note: Option<Note>) -> (GetOutcome, State) {
        let state = State {
            note,
            ..State::default()
        };
        let (state, outcome) = GetNode.run(state, env);
        (outcome, state)
    }

    #[test]
    fn prints_the_note_with_links_in_both_directions() {
        let mut env = ScriptedEnv::default();
        let link = |to: &str| Link {
            to_id: to.into(),
            relation: "r".into(),
        };
        env.add_links("a", &[link("b")]).unwrap();
        env.add_links("c", &[link("a")]).unwrap();
        env.add_links("b", &[link("c")]).unwrap();

        let (outcome, state) = get(&mut env, Some(note("a", "A", "body")));

        assert_eq!(outcome, GetOutcome::Done);
        assert_eq!(state.error, None);
        assert_eq!(
            env.printed_json(),
            json!({"id":"a","title":"A","tags":[],"created":"2026-01-01T00:00:00.000Z",
                   "updated":"2026-01-01T00:00:00.000Z","body":"body",
                   "links":[{"fromId":"a","toId":"b","relation":"r"},
                            {"fromId":"c","toId":"a","relation":"r"}]})
        );
    }

    #[test]
    fn prints_an_error_without_a_note() {
        let mut env = ScriptedEnv::default();

        let (outcome, state) = get(&mut env, None);

        assert_eq!(outcome, GetOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("no note to get"));
        assert_eq!(env.printed_json()["error"], "no note to get");
    }

    #[test]
    fn prints_an_error_when_the_links_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_index_reads: true,
            ..ScriptedEnv::default()
        };

        let (outcome, state) = get(&mut env, Some(note("a", "A", "body")));

        assert_eq!(outcome, GetOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is unreadable"));
        assert_eq!(env.printed_json()["error"], "index is unreadable");
    }
}
