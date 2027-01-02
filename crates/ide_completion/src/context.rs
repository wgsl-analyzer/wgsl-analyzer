use base_db::{EditionedFileId, FilePosition, TextRange};
use hir::{ChildContainer, Semantics, SemanticsScope, nearest_scope};
use hir_def::{InFile, item_scope::ItemScope, resolver::Resolver};
use ide_db::RootDatabase;
use syntax::{AstNode as _, SyntaxKind, SyntaxToken, ast};

use crate::{config::CompletionConfig, patterns::determine_location};

/// `CompletionContext` is created early during completion to figure out, where
/// exactly is the cursor, syntax-wise.
pub(crate) struct CompletionContext<'db> {
    pub(crate) semantics: Semantics<'db, RootDatabase>,
    pub(crate) scope: SemanticsScope<'db>,
    pub(crate) file_id: EditionedFileId,
    pub(crate) db: &'db RootDatabase,
    pub(crate) position: FilePosition,
    pub(crate) token: SyntaxToken,
    pub(crate) file: ast::SourceFile,
    pub(crate) container: Option<ChildContainer>,
    pub(crate) completion_location: Option<ImmediateLocation>,
}

impl<'db> CompletionContext<'db> {
    pub(crate) fn new(
        db: &'db RootDatabase,
        position @ FilePosition { file_id, offset }: FilePosition,
        config: &'db CompletionConfig,
        trigger_character: Option<char>,
    ) -> Option<Self> {
        let _p = tracing::info_span!("CompletionContext::new").entered();
        let semantics = Semantics::new(db);
        let file_id = EditionedFileId::from_file(db, file_id);
        let file = semantics.parse(file_id);
        let token = file
            .syntax()
            .token_at_offset(position.offset)
            .left_biased()?;

        let parent = token.parent()?;
        // TODO: get file_id from root node inside, no file_id here
        let parent = InFile::new(file_id, parent);
        let scope = semantics.scope(&parent.value, file_id)?;
        let container = semantics.find_container(parent.as_ref());

        let completion_location =
            determine_location(&semantics, file.syntax(), position.offset, &token);

        let context = Self {
            semantics,
            scope,
            file_id,
            db,
            position,
            token,
            file,
            container,
            completion_location,
        };
        Some(context)
    }

    pub(crate) fn source_range(&self) -> base_db::TextRange {
        let kind = self.token.kind();
        if kind == SyntaxKind::Identifier || kind.is_keyword() {
            self.token.text_range()
        } else {
            TextRange::empty(self.position.offset)
        }
    }
}

#[derive(Debug)]
pub(crate) enum ImmediateLocation {
    ItemList,
    StatementList,
    InsideStatement,
    FieldAccess { expression: ast::FieldExpression },
}
