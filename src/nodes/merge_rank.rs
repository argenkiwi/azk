use std::collections::HashMap;

use anda::Node;

use crate::model::Hit;
use crate::nodes::print_json;
use crate::ports::Console;
use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, anda::Outcome)]
pub enum MergeRankOutcome {
    Done,
}

fn blend(keyword: &[Hit], semantic: &[Hit], limit: usize) -> Vec<Hit> {
    let mut merged: Vec<Hit> = Vec::new();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for hit in keyword.iter().chain(semantic) {
        match at.get(hit.id.as_str()) {
            Some(&i) => merged[i].score += hit.score,
            None => {
                at.insert(&hit.id, merged.len());
                merged.push(hit.clone());
            }
        }
    }
    merged.sort_by(|a, b| b.score.total_cmp(&a.score));
    merged.truncate(limit);
    merged
}

/// Blends the two `search` rankings, best match first, and prints them. Terminal.
///
/// Semantic scoring is additive: it boosts a note that also matched by keyword and admits one
/// that matched only semantically. An empty result is `[]`, not an error.
pub struct MergeRankNode;

impl<E: Console> Node<State, E> for MergeRankNode {
    type Outcome = MergeRankOutcome;

    fn run(&mut self, state: State, env: &mut E) -> (State, MergeRankOutcome) {
        let hits = blend(
            &state.keyword_results,
            &state.semantic_results,
            state.limit(),
        );
        print_json(env, &serde_json::json!(hits));
        (state, MergeRankOutcome::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{ScriptedEnv, hit};
    use crate::nodes::by_position;
    use serde_json::json;

    fn ranked(ids: &[&str]) -> Vec<Hit> {
        by_position(ids.iter().map(|id| hit(id, 0.0)).collect())
    }

    #[test]
    fn semantic_boosts_a_keyword_match_and_admits_new_ones() {
        let ids: Vec<_> = blend(&ranked(&["a", "b"]), &ranked(&["b", "c"]), 5)
            .into_iter()
            .map(|h| h.id)
            .collect();

        assert_eq!(ids, ["b", "a", "c"]);
    }

    #[test]
    fn blend_respects_the_limit() {
        assert_eq!(blend(&ranked(&["a", "b", "c"]), &[], 2).len(), 2);
        assert!(blend(&[], &[], 2).is_empty());
    }

    #[test]
    fn prints_the_blended_hits_up_to_the_limit() {
        let mut env = ScriptedEnv::default();
        let state = State {
            limit: Some(1),
            keyword_results: ranked(&["a"]),
            semantic_results: ranked(&["b"]),
            ..State::default()
        };

        let (_, outcome) = MergeRankNode.run(state, &mut env);

        assert_eq!(outcome, MergeRankOutcome::Done);
        let printed = env.printed_json();
        assert_eq!(printed.as_array().unwrap().len(), 1);
        assert_eq!(printed[0]["id"], "a");
    }

    #[test]
    fn prints_an_empty_list_when_nothing_matched() {
        let mut env = ScriptedEnv::default();

        let (_, outcome) = MergeRankNode.run(State::default(), &mut env);

        assert_eq!(outcome, MergeRankOutcome::Done);
        assert_eq!(env.printed_json(), json!([]));
    }
}
