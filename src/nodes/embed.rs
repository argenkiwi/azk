use anda::Node;

use crate::ports::Embedder;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum EmbedOutcome {
    Done,
}

/// Embeds the pending text, if any. Never fails.
///
/// Shared by `search`, `create`, `update` and `reindex`. An unreachable host, or nothing queued,
/// yields no vector — written on every pass so a previous note's vector is never left behind.
/// `IndexUpsert` reads no vector as "leave the stored one alone".
pub struct EmbedNode;

impl<E: Embedder> Node<State, E> for EmbedNode {
    type Outcome = EmbedOutcome;

    fn run(&mut self, mut state: State, env: &mut E) -> (State, EmbedOutcome) {
        let vector = state
            .text_to_embed
            .as_deref()
            .and_then(|text| env.embed(text));
        state.embedding = vector;
        (state, EmbedOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::ScriptedEnv;

    fn embed(env: &mut ScriptedEnv, text: Option<&str>) -> State {
        let state = State {
            text_to_embed: text.map(str::to_string),
            embedding: Some(vec![9.0]),
            ..State::default()
        };
        let (state, outcome) = EmbedNode.run(state, env);
        assert_eq!(outcome, EmbedOutcome::Done);
        state
    }

    #[test]
    fn stores_the_vector_for_the_pending_text() {
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0, 0.0]),
            ..ScriptedEnv::default()
        };

        let state = embed(&mut env, Some("hello"));

        assert_eq!(state.embedding, Some(vec![1.0, 0.0]));
        assert_eq!(env.embedded, ["hello"]);
    }

    #[test]
    fn clears_the_vector_when_the_host_is_unreachable() {
        let mut env = ScriptedEnv::default();

        let state = embed(&mut env, Some("hello"));

        assert_eq!(state.embedding, None);
    }

    #[test]
    fn clears_the_vector_without_calling_the_host_when_nothing_is_pending() {
        let mut env = ScriptedEnv {
            vector: Some(vec![1.0]),
            ..ScriptedEnv::default()
        };

        let state = embed(&mut env, None);

        assert_eq!(state.embedding, None);
        assert!(env.embedded.is_empty());
    }
}
