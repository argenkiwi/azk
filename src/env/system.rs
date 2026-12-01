use std::io::{self, Read};

use super::{clock, embed, index, notes};
use crate::model::{GraphLink, Hit, Link, Note};
use crate::ports::{Clock, Console, Embedder, Index, NoteStore, Stdin};

/// The real world: the terminal, the working directory's notes and index, the embeddings host.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemEnv;

impl Console for SystemEnv {
    fn write_line(&mut self, text: &str) {
        println!("{text}");
    }

    fn error_line(&mut self, text: &str) {
        eprintln!("{text}");
    }
}

impl Stdin for SystemEnv {
    fn read_stdin(&mut self) -> io::Result<String> {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        Ok(input)
    }
}

impl Clock for SystemEnv {
    fn timestamp(&mut self) -> String {
        clock::timestamp()
    }

    fn new_id(&mut self) -> String {
        clock::new_id()
    }
}

impl NoteStore for SystemEnv {
    fn read(&mut self, id: &str) -> io::Result<Option<Note>> {
        notes::read(id)
    }

    fn write(&mut self, note: &Note) -> io::Result<()> {
        notes::write(note)
    }

    fn list(&mut self) -> io::Result<Vec<String>> {
        notes::list()
    }

    fn remove(&mut self, id: &str) -> io::Result<()> {
        notes::remove(id)
    }
}

impl Embedder for SystemEnv {
    fn embed(&mut self, text: &str) -> Option<Vec<f32>> {
        embed::embed(text)
    }
}

impl Index for SystemEnv {
    fn upsert(&mut self, note: &Note, embedding: Option<&[f32]>) -> Result<(), String> {
        index::with(|c| index::upsert(c, note, embedding))
    }

    fn indexed_hash(&mut self, id: &str) -> Result<Option<String>, String> {
        index::with(|c| index::indexed_hash(c, id))
    }

    fn add_links(&mut self, from: &str, links: &[Link]) -> Result<(), String> {
        index::with(|c| index::add_links(c, from, links))
    }

    fn replace_links(&mut self, from: &str, links: &[Link]) -> Result<(), String> {
        index::with(|c| index::replace_links(c, from, links))
    }

    fn links_for(&mut self, id: &str) -> Result<Vec<GraphLink>, String> {
        index::with(|c| index::links_for(c, id))
    }

    fn delete(&mut self, id: &str) -> Result<(), String> {
        index::with(|c| index::delete(c, id))
    }

    fn keyword_search(&mut self, query: &str, limit: usize) -> Result<Vec<Hit>, String> {
        index::with(|c| index::keyword_search(c, query, limit))
    }

    fn semantic_search(&mut self, vector: &[f32], limit: usize) -> Result<Vec<Hit>, String> {
        index::with(|c| index::semantic_search(c, vector, limit))
    }

    fn prune(&mut self, keep: &[String]) -> Result<usize, String> {
        index::with(|c| index::prune(c, keep))
    }
}
