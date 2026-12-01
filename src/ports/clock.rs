/// Fresh identities and timestamps.
pub trait Clock {
    /// An ISO-8601 UTC timestamp with milliseconds.
    fn timestamp(&mut self) -> String;
    /// A new note id.
    fn new_id(&mut self) -> String;
}
