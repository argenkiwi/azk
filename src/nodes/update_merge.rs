use anda::Node;

use crate::ports::Clock;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum UpdateMergeOutcome {
    Done,
}

/// Applies the `update` patch over the existing note and stamps it updated.
///
/// Queues the body for embedding **only** when one was supplied: a title or tag change would pay
/// a network round trip for a vector that wouldn't move.
pub struct UpdateMergeNode;

impl<E: Clock> Node<State, E> for UpdateMergeNode {
    type Outcome = UpdateMergeOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, UpdateMergeOutcome) {
        let (title, body, tags) = (state.title.clone(), state.body.clone(), state.tags.clone());
        if let Some(note) = &mut state.note {
            if let Some(title) = title {
                note.title = title;
            }
            if let Some(tags) = tags {
                note.tags = tags;
            }
            if let Some(body) = &body {
                note.body.clone_from(body);
            }
            note.updated = env.timestamp();
        }
        state.text_to_embed = body;
        (state, UpdateMergeOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};

    #[test]
    fn applies_every_field_and_queues_the_new_body() {
        let mut env = ScriptedEnv::default();
        let state = State {
            title: Some("T2".into()),
            body: Some("B2".into()),
            tags: Some(vec!["y".into()]),
            note: Some(note("a", "A", "B")),
            ..State::default()
        };

        let (state, outcome) = UpdateMergeNode.run(state, &mut env);

        assert_eq!(outcome, UpdateMergeOutcome::Done);
        let note = state.note.unwrap();
        assert_eq!((note.title.as_str(), note.body.as_str()), ("T2", "B2"));
        assert_eq!(note.tags, ["y"]);
        assert_eq!(note.updated, "2026-02-02T00:00:00.000Z");
        assert_eq!(note.created, "2026-01-01T00:00:00.000Z");
        assert_eq!(state.text_to_embed.as_deref(), Some("B2"));
    }

    #[test]
    fn keeps_unsupplied_fields_and_queues_nothing_without_a_body() {
        let mut env = ScriptedEnv::default();
        let state = State {
            title: Some("T2".into()),
            note: Some(note("a", "A", "B")),
            text_to_embed: Some("stale".into()),
            ..State::default()
        };

        let (state, outcome) = UpdateMergeNode.run(state, &mut env);

        assert_eq!(outcome, UpdateMergeOutcome::Done);
        let note = state.note.unwrap();
        assert_eq!((note.title.as_str(), note.body.as_str()), ("T2", "B"));
        assert_eq!(note.updated, "2026-02-02T00:00:00.000Z");
        assert_eq!(state.text_to_embed, None);
    }
}
