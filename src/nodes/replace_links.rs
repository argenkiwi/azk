use anda::Node;

use crate::model::Link;
use crate::nodes::fail;
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`ReplaceLinksNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum ReplaceLinksOutcome {
    Replaced,
    /// The index rejected the links; the error was printed.
    Failed,
}

/// Rebuilds the current `reindex` note's outgoing links from its own frontmatter, changed or not,
/// so a hand-edit that only touched links is still picked up.
pub struct ReplaceLinksNode;

impl<E: Index + Console> Node<State, E> for ReplaceLinksNode {
    type Outcome = ReplaceLinksOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, ReplaceLinksOutcome) {
        if let Some(note) = &state.note {
            let links: Vec<Link> = note.links.iter().map(Link::from).collect();
            if let Err(e) = env.replace_links(&note.id, &links) {
                fail(env, &mut state, e);
                return (state, ReplaceLinksOutcome::Failed);
            }
        }
        (state, ReplaceLinksOutcome::Replaced)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, note};
    use crate::model::{GraphLink, Note, NoteLink};

    fn graph(from: &str, to: &str) -> GraphLink {
        GraphLink {
            from_id: from.into(),
            to_id: to.into(),
            relation: "r".into(),
        }
    }

    fn linked_note() -> Note {
        let mut a = note("a", "A", "x");
        a.links.push(NoteLink {
            to: "b".into(),
            relation: "r".into(),
        });
        a
    }

    fn with_stale_link() -> ScriptedEnv {
        let mut env = ScriptedEnv::default();
        let stale = Link {
            to_id: "gone".into(),
            relation: "r".into(),
        };
        env.add_links("a", &[stale]).unwrap();
        env
    }

    #[test]
    fn replaces_the_outgoing_links_with_the_frontmatter_ones() {
        let mut env = with_stale_link();
        let state = State {
            note: Some(linked_note()),
            ..State::default()
        };

        let (_, outcome) = ReplaceLinksNode.run(state, &mut env);

        assert_eq!(outcome, ReplaceLinksOutcome::Replaced);
        assert_eq!(env.links, [graph("a", "b")]);
    }

    #[test]
    fn does_nothing_without_a_note() {
        let mut env = with_stale_link();

        let (_, outcome) = ReplaceLinksNode.run(State::default(), &mut env);

        assert_eq!(outcome, ReplaceLinksOutcome::Replaced);
        assert_eq!(env.links, [graph("a", "gone")]);
    }

    #[test]
    fn fails_when_the_index_rejects_the_links() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..ScriptedEnv::default()
        };
        let state = State {
            note: Some(linked_note()),
            ..State::default()
        };

        let (state, outcome) = ReplaceLinksNode.run(state, &mut env);

        assert_eq!(outcome, ReplaceLinksOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json()["error"], "index is broken");
    }
}
