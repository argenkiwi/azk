/// The embeddings host. An unreachable host yields `None`, never an error.
pub trait Embedder {
    fn embed(&mut self, text: &str) -> Option<Vec<f32>>;
}
