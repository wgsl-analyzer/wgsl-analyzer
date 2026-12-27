use std::fmt::Display;

/// Visibility of an item, with the path resolved.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Visibility {
    /// Visibility is limited to the current file.
    File,
    /// Visibility is unrestricted.
    Public,
}

impl Display for Visibility {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::File => write!(f, "private"),
            Self::Public => write!(f, "public"),
        }
    }
}
