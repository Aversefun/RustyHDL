//! Types used all over the place.

/// A number literal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NumberLit {
    /// The raw contents of it, without the base prefix if one exists.
    pub contents: String,
    /// The base.
    pub base: u8,
}
