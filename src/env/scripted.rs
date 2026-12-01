use std::collections::BTreeMap;
use std::io;

use crate::model::{GraphLink, Hit, Link, Note, body_hash};
use crate::ports::{Clock, Console, Embedder, Index, NoteStore, Stdin};

/// A stored index entry: the body hash and the vector, if any.
type Entry = (String, Option<Vec<f32>>);

/// Deterministic in-memory environment for tests.
#[derive(Debug, Default)]
pub struct ScriptedEnv {
    pub stdin: Option<String>,
    /// What the embeddings host answers; `None` is unreachable.
    pub vector: Option<Vec<f32>>,
    pub keyword_hits: Vec<Hit>,
    pub semantic_hits: Vec<Hit>,
    /// Index writes (upsert, links, delete, prune) fail.
    pub fail_index: bool,
    /// Index reads (hashes, links, searches) fail.
    pub fail_index_reads: bool,
    /// Every note file operation fails.
    pub fail_notes: bool,
    pub files: BTreeMap<String, Note>,
    /// Per indexed id: the body hash and stored vector.
    pub indexed: BTreeMap<String, Entry>,
    pub links: Vec<GraphLink>,
    pub embedded: Vec<String>,
    pub printed: Vec<String>,
    pub eprinted: Vec<String>,
    pub ids: u32,
}

pub fn note(id: &str, title: &str, body: &str) -> Note {
    Note {
        id: id.into(),
        title: title.into(),
        tags: Vec::new(),
        created: "2026-01-01T00:00:00.000Z".into(),
        updated: "2026-01-01T00:00:00.000Z".into(),
        links: Vec::new(),
        body: body.into(),
    }
}

/// A search hit for `id`, titled after it.
pub fn hit(id: &str, score: f64) -> Hit {
    Hit {
        id: id.into(),
        title: id.into(),
        tags: Vec::new(),
        created: String::new(),
        score,
    }
}

impl ScriptedEnv {
    pub fn with_note(mut self, note: Note) -> Self {
        self.files.insert(note.id.clone(), note);
        self
    }

    /// Overwrites a note file behind the index's back, like a hand-edit.
    pub fn write_for_test(&mut self, note: Note) {
        self.files.insert(note.id.clone(), note);
    }

    pub fn printed(&self) -> &[String] {
        &self.printed
    }

    pub fn eprinted(&self) -> &[String] {
        &self.eprinted
    }

    pub fn printed_json(&self) -> serde_json::Value {
        assert_eq!(
            self.printed.len(),
            1,
            "expected one JSON value, got {:?}",
            self.printed
        );
        serde_json::from_str(&self.printed[0]).unwrap()
    }

    pub fn file(&self, id: &str) -> Option<&Note> {
        self.files.get(id)
    }

    pub fn stored_vector(&self, id: &str) -> Option<&[f32]> {
        self.indexed.get(id).and_then(|(_, v)| v.as_deref())
    }
}

impl Console for ScriptedEnv {
    fn write_line(&mut self, text: &str) {
        self.printed.push(text.into());
    }

    fn error_line(&mut self, text: &str) {
        self.eprinted.push(text.into());
    }
}

impl Stdin for ScriptedEnv {
    fn read_stdin(&mut self) -> io::Result<String> {
        self.stdin
            .clone()
            .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
    }
}

impl Clock for ScriptedEnv {
    fn timestamp(&mut self) -> String {
        "2026-02-02T00:00:00.000Z".into()
    }

    fn new_id(&mut self) -> String {
        self.ids += 1;
        format!("new{}", self.ids)
    }
}

impl NoteStore for ScriptedEnv {
    fn read(&mut self, id: &str) -> io::Result<Option<Note>> {
        if self.fail_notes {
            return Err(io::Error::other("disk is broken"));
        }
        Ok(self.files.get(id).cloned())
    }

    fn write(&mut self, note: &Note) -> io::Result<()> {
        if self.fail_notes {
            return Err(io::Error::other("disk is broken"));
        }
        self.files.insert(note.id.clone(), note.clone());
        Ok(())
    }

    fn list(&mut self) -> io::Result<Vec<String>> {
        if self.fail_notes {
            return Err(io::Error::other("disk is broken"));
        }
        Ok(self.files.keys().cloned().collect())
    }

    fn remove(&mut self, id: &str) -> io::Result<()> {
        if self.fail_notes {
            return Err(io::Error::other("disk is broken"));
        }
        self.files.remove(id);
        Ok(())
    }
}

impl Embedder for ScriptedEnv {
    fn embed(&mut self, text: &str) -> Option<Vec<f32>> {
        self.embedded.push(text.into());
        self.vector.clone()
    }
}

impl Index for ScriptedEnv {
    fn upsert(&mut self, note: &Note, embedding: Option<&[f32]>) -> Result<(), String> {
        if self.fail_index {
            return Err("index is broken".into());
        }
        let kept = self.indexed.get(&note.id).and_then(|(_, v)| v.clone());
        let vector = embedding.map(<[f32]>::to_vec).or(kept);
        self.indexed
            .insert(note.id.clone(), (body_hash(&note.body), vector));
        Ok(())
    }

    fn indexed_hash(&mut self, id: &str) -> Result<Option<String>, String> {
        if self.fail_index_reads {
            return Err("index is unreadable".into());
        }
        Ok(self.indexed.get(id).map(|(h, _)| h.clone()))
    }

    fn add_links(&mut self, from: &str, links: &[Link]) -> Result<(), String> {
        if self.fail_index {
            return Err("index is broken".into());
        }
        for link in links {
            let link = GraphLink {
                from_id: from.into(),
                to_id: link.to_id.clone(),
                relation: link.relation.clone(),
            };
            if !self.links.contains(&link) {
                self.links.push(link);
            }
        }
        Ok(())
    }

    fn replace_links(&mut self, from: &str, links: &[Link]) -> Result<(), String> {
        if self.fail_index {
            return Err("index is broken".into());
        }
        self.links.retain(|l| l.from_id != from);
        self.add_links(from, links)
    }

    fn links_for(&mut self, id: &str) -> Result<Vec<GraphLink>, String> {
        if self.fail_index_reads {
            return Err("index is unreadable".into());
        }
        Ok(self
            .links
            .iter()
            .filter(|l| l.from_id == id || l.to_id == id)
            .cloned()
            .collect())
    }

    fn delete(&mut self, id: &str) -> Result<(), String> {
        if self.fail_index {
            return Err("index is broken".into());
        }
        self.indexed.remove(id);
        self.links.retain(|l| l.from_id != id && l.to_id != id);
        Ok(())
    }

    fn keyword_search(&mut self, _query: &str, _limit: usize) -> Result<Vec<Hit>, String> {
        if self.fail_index_reads {
            return Err("index is unreadable".into());
        }
        Ok(self.keyword_hits.clone())
    }

    fn semantic_search(&mut self, _vector: &[f32], _limit: usize) -> Result<Vec<Hit>, String> {
        if self.fail_index_reads {
            return Err("index is unreadable".into());
        }
        Ok(self.semantic_hits.clone())
    }

    fn prune(&mut self, keep: &[String]) -> Result<usize, String> {
        if self.fail_index {
            return Err("index is broken".into());
        }
        let before = self.indexed.len();
        self.indexed.retain(|id, _| keep.contains(id));
        Ok(before - self.indexed.len())
    }
}
