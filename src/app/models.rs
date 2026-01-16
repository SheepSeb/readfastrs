/// Represents a section in a document with its title and starting word index
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub word_index: usize,
}

impl Section {
    /// Creates a new section
    pub fn new(title: String, word_index: usize) -> Self {
        Self { title, word_index }
    }
}
