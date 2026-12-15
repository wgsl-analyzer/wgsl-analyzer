//! Parser for WGSL code, supporting language extensions such as naga and WESL.

mod cst_builder;
mod lexer;
mod literal;
mod parser;
mod syntax_kind;

use std::fmt::{self, Debug, Write as _};

pub use edition::{Capabilities, Edition, EnableExtension, ExtensionsConfig, LanguageExtension};
pub use lexer::is_ident;
pub use literal::{FloatLiteralText, IntLiteralText};
pub use parser::{Diagnostic, parse_entrypoint_with_capabilities};
use rowan::GreenNode;

#[derive(Debug)]
pub struct Parse {
    pub green_node: GreenNode,
    pub extensions: ExtensionsConfig,
    pub errors: Vec<Diagnostic>,
}

impl PartialEq for Parse {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.green_node == other.green_node
    }
}

impl Eq for Parse {}

impl Parse {
    #[must_use]
    pub fn debug_tree(&self) -> String {
        let mut buffer = String::new();

        let tree = format!("{:#?}", self.syntax());

        // We cut off the last byte because formatting the SyntaxNode adds on a newline at the end.
        buffer.push_str(&tree[0..tree.len() - 1]);

        if !self.errors.is_empty() {
            buffer.push('\n');
        }
        for diagnostic in &self.errors {
            write!(buffer, "\n{diagnostic}").unwrap();
        }
        buffer
    }

    #[must_use]
    pub fn syntax(&self) -> rowan::SyntaxNode<WeslLanguage> {
        rowan::SyntaxNode::new_root(self.green_node.clone())
    }

    #[must_use]
    pub fn errors(&self) -> &[Diagnostic] {
        &self.errors
    }
}

pub use syntax_kind::SyntaxKind;

pub type SyntaxNode = rowan::SyntaxNode<WeslLanguage>;
pub type SyntaxToken = rowan::SyntaxToken<WeslLanguage>;
pub type SyntaxElement = rowan::SyntaxElement<WeslLanguage>;
pub type SyntaxNodeChildren = rowan::SyntaxNodeChildren<WeslLanguage>;
pub type SyntaxElementChildren = rowan::SyntaxElementChildren<WeslLanguage>;
pub type PreorderWithTokens = rowan::api::PreorderWithTokens<WeslLanguage>;

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct WeslLanguage(!);

impl rowan::Language for WeslLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        debug_assert!(raw.0 <= SyntaxKind::Error.as_u16());
        SyntaxKind::from_u16(raw.0)
    }

    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        kind.into()
    }
}

#[derive(Copy, PartialEq, Eq, Clone, Hash, Debug)]
pub enum ParseEntryPoint {
    File,
    Expression,
    Statement,
    Type,
    Attribute,
}

#[cfg(test)]
fn check_entrypoint_with_capabilities(
    input: &str,
    entry_point: ParseEntryPoint,
    expected_tree: &expect_test::Expect,
    edition: Edition,
    capabilities: Capabilities,
) {
    use rowan::TextSize;

    let parse = crate::parser::parse_entrypoint_with_capabilities(
        input,
        entry_point,
        edition,
        capabilities,
    );
    assert_eq!(parse.syntax().text_range().start(), TextSize::new(0));
    assert_eq!(
        parse.syntax().text_range().end(),
        TextSize::try_from(input.len()).unwrap(),
        "Syntax tree should cover entire file"
    );
    expected_tree.assert_eq(&parse.debug_tree());
}

#[cfg(test)]
fn check_entrypoint(
    input: &str,
    entry_point: ParseEntryPoint,
    expected_tree: &expect_test::Expect,
    edition: Edition,
) {
    use rowan::TextSize;

    let parse = crate::parser::parse_entrypoint_with_capabilities(
        input,
        entry_point,
        edition,
        Capabilities::default(),
    );
    assert_eq!(parse.syntax().text_range().start(), TextSize::new(0));
    assert_eq!(
        parse.syntax().text_range().end(),
        TextSize::try_from(input.len()).unwrap(),
        "Syntax tree should cover entire file"
    );
    expected_tree.assert_eq(&parse.debug_tree());
}

#[cfg(test)]
mod tests;
