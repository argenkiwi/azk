use anda::Node;

use crate::model::{Link, NoteLink};
use crate::nodes::fail;
use crate::ports::{Console, NoteStore};
use crate::state::State;

/// Where [`LinkValidateNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum LinkValidateOutcome {
    Valid,
    /// An end of the link is missing; the error was printed.
    Invalid,
}

/// Requires both ends of a `link` to exist, then appends the link to the source note's
/// frontmatter and restates it in the form the link graph wants.
pub struct LinkValidateNode;

impl<E: NoteStore + Console> Node<State, E> for LinkValidateNode {
    type Outcome = LinkValidateOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, LinkValidateOutcome) {
        let from = state.from_id.clone().unwrap_or_default();
        let to = state.to_id.clone().unwrap_or_default();
        let relation = state.relation.clone().unwrap_or_default();
        let mut notes = Vec::new();
        for id in [&from, &to] {
            match env.read(id) {
                Ok(Some(note)) => notes.push(note),
                Ok(None) => {
                    fail(env, &mut state, format!("note {id} not found"));
                    return (state, LinkValidateOutcome::Invalid);
                }
                Err(e) => {
                    fail(env, &mut state, format!("could not read note {id}: {e}"));
                    return (state, LinkValidateOutcome::Invalid);
                }
            }
        }
        let mut source = notes.swap_remove(0);
        let link = NoteLink {
            to: to.clone(),
            relation: relation.clone(),
        };
        if !source.links.contains(&link) {
            source.links.push(link);
        }
        state.note = Some(source);
        state.links = vec![Link {
            to_id: to,
            relation,
        }];
        (state, LinkValidateOutcome::Valid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    fn validate(env: &mut ScriptedEnv) -> (LinkValidateOutcome, State) {
        let state = State {
            from_id: Some("a".into()),
            to_id: Some("b".into()),
            relation: Some("r".into()),
            ..State::default()
        };
        let (state, outcome) = LinkValidateNode.run(state, env);
        (outcome, state)
    }

    fn both_ends() -> ScriptedEnv {
        ScriptedEnv::default()
            .with_note(note("a", "A", "x"))
            .with_note(note("b", "B", "y"))
    }

    fn r() -> NoteLink {
        NoteLink {
            to: "b".into(),
            relation: "r".into(),
        }
    }

    #[test]
    fn appends_the_link_to_the_source_when_both_ends_exist() {
        let mut env = both_ends();

        let (outcome, state) = validate(&mut env);

        assert_eq!(outcome, LinkValidateOutcome::Valid);
        let source = state.note.unwrap();
        assert_eq!(source.id, "a");
        assert_eq!(source.links, [r()]);
        assert_eq!(
            state.links,
            [Link {
                to_id: "b".into(),
                relation: "r".into()
            }]
        );
        assert!(env.printed().is_empty());
    }

    #[test]
    fn does_not_duplicate_a_link_already_in_the_frontmatter() {
        let mut a = note("a", "A", "x");
        a.links.push(r());
        let mut env = ScriptedEnv::default()
            .with_note(a)
            .with_note(note("b", "B", "y"));

        let (outcome, state) = validate(&mut env);

        assert_eq!(outcome, LinkValidateOutcome::Valid);
        assert_eq!(state.note.unwrap().links, [r()]);
    }

    #[test]
    fn prints_an_error_when_the_source_is_missing() {
        let mut env = ScriptedEnv::default().with_note(note("b", "B", "y"));

        let (outcome, state) = validate(&mut env);

        assert_eq!(outcome, LinkValidateOutcome::Invalid);
        assert_eq!(state.error.as_deref(), Some("note a not found"));
        assert_eq!(env.printed_json()["error"], "note a not found");
        assert_eq!(state.note, None);
    }

    #[test]
    fn prints_an_error_when_the_target_is_missing() {
        let mut env = ScriptedEnv::default().with_note(note("a", "A", "x"));

        let (outcome, state) = validate(&mut env);

        assert_eq!(outcome, LinkValidateOutcome::Invalid);
        assert_eq!(state.error.as_deref(), Some("note b not found"));
        assert!(state.links.is_empty());
    }

    #[test]
    fn prints_an_error_when_a_note_cannot_be_read() {
        let mut env = ScriptedEnv {
            fail_notes: true,
            ..both_ends()
        };

        let (outcome, state) = validate(&mut env);

        assert_eq!(outcome, LinkValidateOutcome::Invalid);
        assert_eq!(
            state.error.as_deref(),
            Some("could not read note a: disk is broken")
        );
    }
}
