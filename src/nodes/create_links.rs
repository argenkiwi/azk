use anda::Node;

use crate::nodes::fail;
use crate::ports::{Console, Index};
use crate::state::State;

/// Where [`CreateLinksNode`] leaves the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum CreateLinksOutcome {
    /// Recorded, or there was nothing to record.
    Recorded,
    /// The index rejected the links; the error was printed.
    Failed,
}

/// Records the pending links in the index's link graph, pointing out of `from_id`.
///
/// Shared by `create` and `link`.
pub struct CreateLinksNode;

impl<E: Index + Console> Node<State, E> for CreateLinksNode {
    type Outcome = CreateLinksOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, CreateLinksOutcome) {
        let Some(from) = state.from_id.clone() else {
            fail(env, &mut state, "no source note for the links".into());
            return (state, CreateLinksOutcome::Failed);
        };
        match env.add_links(&from, &state.links) {
            Ok(()) => (state, CreateLinksOutcome::Recorded),
            Err(e) => {
                fail(env, &mut state, e);
                (state, CreateLinksOutcome::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;
    use crate::model::{GraphLink, Link};

    fn pending(from: Option<&str>) -> State {
        State {
            from_id: from.map(str::to_string),
            links: vec![Link {
                to_id: "b".into(),
                relation: "r".into(),
            }],
            ..State::default()
        }
    }

    #[test]
    fn records_the_links_out_of_the_source() {
        let mut env = ScriptedEnv::default();

        let (_, outcome) = CreateLinksNode.run(pending(Some("a")), &mut env);

        assert_eq!(outcome, CreateLinksOutcome::Recorded);
        assert_eq!(
            env.links,
            [GraphLink {
                from_id: "a".into(),
                to_id: "b".into(),
                relation: "r".into()
            }]
        );
        assert!(env.printed().is_empty());
    }

    #[test]
    fn prints_an_error_without_a_source_note() {
        let mut env = ScriptedEnv::default();

        let (state, outcome) = CreateLinksNode.run(pending(None), &mut env);

        assert_eq!(outcome, CreateLinksOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("no source note for the links"));
        assert_eq!(env.printed_json()["error"], "no source note for the links");
        assert!(env.links.is_empty());
    }

    #[test]
    fn prints_an_error_when_the_index_rejects_the_links() {
        let mut env = ScriptedEnv {
            fail_index: true,
            ..ScriptedEnv::default()
        };

        let (state, outcome) = CreateLinksNode.run(pending(Some("a")), &mut env);

        assert_eq!(outcome, CreateLinksOutcome::Failed);
        assert_eq!(state.error.as_deref(), Some("index is broken"));
        assert_eq!(env.printed_json()["error"], "index is broken");
    }
}
