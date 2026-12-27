use std::fmt::Debug;

use base_db::{EditionedFileId, Lookup as _, SourceDatabase, impl_intern_key, impl_intern_lookup};
use syntax::ast;

use crate::{FileAstId, InFile, item_scope::ItemScope, resolver::Resolver};

/// `Location` points to an AST node in any file. Corresponds to `AstId` in Rust-Analyzer.
///
/// It is stable across reparses, and can be used as salsa key/value.
pub type Location<T> = InFile<FileAstId<T>>;

macro_rules! impl_intern {
    ($id:ident, $loc:ty) => {
        impl_intern_key!($id, $loc);
        impl_intern_lookup!($id, $loc);
    };
}

impl_intern!(ImportId, Location<ast::ImportStatement>);
impl_intern!(DirectiveId, Location<ast::Directive>);
impl_intern!(FunctionId, Location<ast::FunctionDeclaration>);
impl_intern!(GlobalVariableId, Location<ast::VariableDeclaration>);
impl_intern!(GlobalConstantId, Location<ast::ConstantDeclaration>);
impl_intern!(OverrideId, Location<ast::OverrideDeclaration>);
impl_intern!(StructId, Location<ast::StructDeclaration>);
impl_intern!(TypeAliasId, Location<ast::TypeAliasDeclaration>);
impl_intern!(GlobalAssertStatementId, Location<ast::AssertStatement>);

/// Module items with a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, salsa::Supertype)]
pub enum DefinitionWithBodyId {
    Function(FunctionId),
}

impl DefinitionWithBodyId {
    pub fn file_id(
        self,
        db: &dyn SourceDatabase,
    ) -> EditionedFileId {
        match self {
            Self::Function(id) => id.lookup(db).file_id,
        }
    }

    pub fn resolver(
        self,
        db: &dyn SourceDatabase,
    ) -> Resolver<'_> {
        let file_id = self.file_id(db);
        Resolver::new(db, file_id)
    }
}

/// Module items with an expression body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, salsa::Supertype)]
pub enum DefinitionWithExpressionBodyId {
    GlobalVariable(GlobalVariableId),
    GlobalConstant(GlobalConstantId),
    Override(OverrideId),
    GlobalAssertStatement(GlobalAssertStatementId),
}

impl DefinitionWithExpressionBodyId {
    pub fn file_id(
        self,
        db: &dyn SourceDatabase,
    ) -> EditionedFileId {
        match self {
            Self::GlobalVariable(id) => id.lookup(db).file_id,
            Self::GlobalConstant(id) => id.lookup(db).file_id,
            Self::Override(id) => id.lookup(db).file_id,
            Self::GlobalAssertStatement(id) => id.lookup(db).file_id,
        }
    }

    pub fn resolver(
        self,
        db: &dyn SourceDatabase,
    ) -> Resolver<'_> {
        let file_id = self.file_id(db);
        Resolver::new(db, file_id)
    }
}

/// The definitions which are visible in the module.
///
/// Does not include import statements, since its the items of the import statement that are visible.
#[derive(PartialEq, Eq, Hash, Debug, Clone, Copy, salsa::Supertype)]
pub enum ModuleDefinitionId {
    Function(FunctionId),
    GlobalVariable(GlobalVariableId),
    GlobalConstant(GlobalConstantId),
    Override(OverrideId),
    Struct(StructId),
    TypeAlias(TypeAliasId),
    GlobalAssertStatement(GlobalAssertStatementId),
}

impl ModuleDefinitionId {
    pub fn file_id(
        self,
        db: &dyn SourceDatabase,
    ) -> EditionedFileId {
        match self {
            Self::Function(id) => id.lookup(db).file_id,
            Self::GlobalVariable(id) => id.lookup(db).file_id,
            Self::GlobalConstant(id) => id.lookup(db).file_id,
            Self::GlobalAssertStatement(id) => id.lookup(db).file_id,
            Self::Override(id) => id.lookup(db).file_id,
            Self::Struct(id) => id.lookup(db).file_id,
            Self::TypeAlias(id) => id.lookup(db).file_id,
        }
    }

    pub fn resolver(
        self,
        db: &dyn SourceDatabase,
    ) -> Resolver<'_> {
        let file_id = self.file_id(db);
        Resolver::new(db, file_id)
    }

    #[must_use]
    pub const fn with_body(self) -> Option<DefinitionWithBodyId> {
        match self {
            Self::Function(id) => Some(DefinitionWithBodyId::Function(id)),
            Self::GlobalVariable(_)
            | Self::GlobalConstant(_)
            | Self::GlobalAssertStatement(_)
            | Self::Override(_)
            | Self::Struct(_)
            | Self::TypeAlias(_) => None,
        }
    }

    #[must_use]
    pub const fn with_expression_body(self) -> Option<DefinitionWithExpressionBodyId> {
        match self {
            Self::GlobalVariable(id) => Some(DefinitionWithExpressionBodyId::GlobalVariable(id)),
            Self::GlobalConstant(id) => Some(DefinitionWithExpressionBodyId::GlobalConstant(id)),
            Self::GlobalAssertStatement(id) => {
                Some(DefinitionWithExpressionBodyId::GlobalAssertStatement(id))
            },
            Self::Override(id) => Some(DefinitionWithExpressionBodyId::Override(id)),
            Self::Function(_) | Self::Struct(_) | Self::TypeAlias(_) => None,
        }
    }
}

impl From<DefinitionWithBodyId> for ModuleDefinitionId {
    fn from(value: DefinitionWithBodyId) -> Self {
        match value {
            DefinitionWithBodyId::Function(id) => Self::Function(id),
        }
    }
}

impl From<DefinitionWithExpressionBodyId> for ModuleDefinitionId {
    fn from(value: DefinitionWithExpressionBodyId) -> Self {
        match value {
            DefinitionWithExpressionBodyId::GlobalVariable(id) => Self::GlobalVariable(id),
            DefinitionWithExpressionBodyId::GlobalConstant(id) => Self::GlobalConstant(id),
            DefinitionWithExpressionBodyId::Override(id) => Self::Override(id),
            DefinitionWithExpressionBodyId::GlobalAssertStatement(id) => {
                Self::GlobalAssertStatement(id)
            },
        }
    }
}
