use anda::Node;

use crate::model::{Note, NoteLink};
use crate::ports::Clock;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum CreateInitOutcome {
    Done,
}

/// Assembles the new note in memory, for `create`: fresh id, matching timestamps, links in
/// frontmatter form.
///
/// Links are not validated here, unlike `link`: a missing target is a dangling link.
pub struct CreateInitNode;

impl<E: Clock> Node<State, E> for CreateInitNode {
    type Outcome = CreateInitOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, CreateInitOutcome) {
        let id = env.new_id();
        let now = env.timestamp();
        let body = state.body.clone().unwrap_or_default();
        state.note = Some(Note {
            id: id.clone(),
            title: state.title.clone().unwrap_or_default(),
            tags: state.tags.clone().unwrap_or_default(),
            created: now.clone(),
            updated: now,
            links: state.links.iter().map(NoteLink::from).collect(),
            body: body.clone(),
        });
        state.from_id = Some(id);
        state.text_to_embed = Some(body);
        (state, CreateInitOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;
    use crate::model::Link;

    #[test]
    fn assembles_the_note_and_queues_its_body_for_embedding() {
        let mut env = ScriptedEnv::default();
        let state = State {
            title: Some("T".into()),
            body: Some("B".into()),
            tags: Some(vec!["x".into()]),
            links: vec![Link {
                to_id: "o".into(),
                relation: "r".into(),
            }],
            ..State::default()
        };

        let (state, outcome) = CreateInitNode.run(state, &mut env);

        assert_eq!(outcome, CreateInitOutcome::Done);
        let note = state.note.unwrap();
        assert_eq!(note.id, "new1");
        assert_eq!((note.title.as_str(), note.body.as_str()), ("T", "B"));
        assert_eq!(note.tags, ["x"]);
        assert_eq!(note.created, "2026-02-02T00:00:00.000Z");
        assert_eq!(note.created, note.updated);
        assert_eq!(
            note.links,
            [NoteLink {
                to: "o".into(),
                relation: "r".into()
            }]
        );
        assert_eq!(state.from_id.as_deref(), Some("new1"));
        assert_eq!(state.text_to_embed.as_deref(), Some("B"));
    }
}
