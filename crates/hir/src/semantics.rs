use std::{fmt, ops};

use base_db::{EditionedFileId, Intern as _};
use hir_def::{
    AstIdMap, InFile,
    body::{Body, scope::ExprScopes},
    db::{
        DefinitionWithBodyId, FunctionId, GlobalAssertStatementId, GlobalConstantId,
        GlobalVariableId, ImportId, Location, OverrideId, StructId, TypeAliasId,
    },
    resolver::{Resolver, resolver_for_scope},
};
use hir_ty::lower::ResolvedCall;
pub use hir_ty::{AddressSpace, db::HirDatabase};
use syntax::{AstNode as _, SyntaxNode, ast};

use crate::{
    ChildContainer, Field, Module, is_node_in_body,
    source_analyzer::{SourceAnalyzer, scope_for},
};

/// Primary API to get semantic information, like types, from syntax trees.
#[expect(clippy::partial_pub_fields, reason = "matches rust-analyzer")]
pub struct Semantics<'db, DB: ?Sized> {
    pub db: &'db DB,
    implementation: SemanticsImpl<'db>,
}

pub struct SemanticsImpl<'db> {
    pub db: &'db dyn HirDatabase,
    // s2d_cache: RefCell<SourceToDefCache<'db>>,
}

impl<DB: ?Sized> fmt::Debug for Semantics<'_, DB> {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(formatter, "Semantics {{ ... }}")
    }
}

impl<'db, DB: ?Sized> ops::Deref for Semantics<'db, DB> {
    type Target = SemanticsImpl<'db>;

    fn deref(&self) -> &Self::Target {
        &self.implementation
    }
}

impl<DB: HirDatabase> Semantics<'_, DB> {
    /// Creates an instance that is strongly coupled to its underlying database type.
    pub fn new(db: &DB) -> Semantics<'_, DB> {
        let implementation = SemanticsImpl::new(db);
        Semantics { db, implementation }
    }
}

impl<'db> SemanticsImpl<'db> {
    fn new(db: &'db dyn HirDatabase) -> Self {
        SemanticsImpl {
            db,
            // s2d_cache: Default::default(),
        }
    }

    #[must_use]
    pub fn parse(
        &self,
        file_id: EditionedFileId,
    ) -> ast::SourceFile {
        let tree = file_id.parse(self.db).tree();
        // self.cache(tree.syntax().clone(), file_id);
        tree
    }

    // TODO: move resolver function into here to match rust-analyzer when adding support for signature inference
    fn analyze_impl(
        &self,
        node: InFile<&SyntaxNode>,
    ) -> Option<SourceAnalyzer<'db>> {
        let _p = tracing::info_span!("SemanticsImpl::analyze_impl").entered();

        let container = self.find_container(node)?;
        match container {
            ChildContainer::DefinitionWithBodyId(id) => {
                Some(SourceAnalyzer::new_for_body(self.db, id, node))
            },
            ChildContainer::ImportId(_)
            | ChildContainer::FunctionId(_)
            | ChildContainer::GlobalVariableId(_)
            | ChildContainer::GlobalConstantId(_)
            | ChildContainer::OverrideId(_)
            | ChildContainer::StructId(_)
            | ChildContainer::GlobalAssertStatementId(_)
            | ChildContainer::TypeAliasId(_) => None,
        }
    }

    // fn cache(
    //     &self,
    //     root_node: SyntaxNode,
    //     file_id: HirFileId,
    // ) {
    //     SourceToDefCache::cache(
    //         &mut self.s2d_cache.borrow_mut().root_to_file_cache,
    //         root_node,
    //         file_id,
    //     );
    // }

    /// Returns none if the file of the node is not part of a package.
    #[must_use]
    pub fn analyze(
        &self,
        node: &SyntaxNode,
        file_id: EditionedFileId,
    ) -> Option<SourceAnalyzer<'db>> {
        let node = self.find_file(node, file_id); // TODO: find file via root node
        self.analyze_impl(node)
    }

    #[must_use]
    pub fn resolver(
        &self,
        file_id: EditionedFileId,
        source: &SyntaxNode,
    ) -> Resolver<'db> {
        let source = InFile::new(file_id, source);
        if let Some(definition) = self.find_container(source) {
            match definition {
                ChildContainer::DefinitionWithBodyId(id @ DefinitionWithBodyId::Function(_)) => {
                    let (_, source_map) = Body::with_source_map(self.db, id);
                    let scopes = ExprScopes::of(self.db, id.into());
                    let scope = scope_for(scopes, source_map, source);
                    let (scope, _expr) = scope.unzip();
                    resolver_for_scope(self.db, id, scope)
                },
                ChildContainer::DefinitionWithBodyId(id) => id.resolver(self.db),
                ChildContainer::ImportId(_)
                | ChildContainer::FunctionId(_)
                | ChildContainer::GlobalVariableId(_)
                | ChildContainer::GlobalConstantId(_)
                | ChildContainer::OverrideId(_)
                | ChildContainer::StructId(_)
                | ChildContainer::GlobalAssertStatementId(_)
                | ChildContainer::TypeAliasId(_) => {
                    let file_id = definition.file_id(self.db);
                    Resolver::module(self.db, file_id)
                },
            }
        } else {
            Resolver::module(self.db, file_id)
        }
    }

    #[must_use]
    pub fn scope(
        &self,
        node: &SyntaxNode,
        file_id: EditionedFileId,
    ) -> Option<SemanticsScope<'db>> {
        self.analyze(node, file_id).map(
            |SourceAnalyzer {
                 file_id,
                 resolver,
                 infer_body,
                 body_or_signature: _,
             }| SemanticsScope {
                db: self.db,
                infer_body,
                file_id,
                resolver,
            },
        )
    }

    /// Wraps the node in a [`InFile`] with the file id it belongs to.
    #[expect(clippy::unused_self, reason = "TODO: find file using the root node")]
    const fn find_file<'node>(
        &self,
        node: &'node SyntaxNode,
        file_id: EditionedFileId,
    ) -> InFile<&'node SyntaxNode> {
        InFile::new(file_id, node)
    }

    /// Finds the root level container for a given node.
    #[must_use]
    pub fn find_container(
        &self,
        source: InFile<&SyntaxNode>,
    ) -> Option<ChildContainer> {
        source
            .value
            .ancestors()
            .find_map(|syntax| -> Option<ChildContainer> {
                let item = ast::Item::cast(syntax)?;
                let is_in_body = is_node_in_body(source.value, &item);
                let container = self.item_to_container(source.file_id, item, is_in_body)?;
                Some(container)
            })
    }

    fn item_to_container(
        &self,
        file_id: EditionedFileId,
        item: ast::Item,
        is_in_body: bool,
    ) -> Option<ChildContainer> {
        let child_container = match item {
            ast::Item::ImportStatement(import) => {
                let definition = self.import_to_def(&InFile::new(file_id, import))?;
                ChildContainer::ImportId(definition)
            },
            ast::Item::FunctionDeclaration(function_declaration) => {
                let definition =
                    self.function_to_def(&InFile::new(file_id, function_declaration))?;
                if is_in_body {
                    DefinitionWithBodyId::Function(definition).into()
                } else {
                    ChildContainer::FunctionId(definition)
                }
            },
            ast::Item::VariableDeclaration(variable_declaration) => {
                let definition =
                    self.global_variable_to_def(&InFile::new(file_id, variable_declaration))?;
                if is_in_body {
                    DefinitionWithBodyId::GlobalVariable(definition).into()
                } else {
                    ChildContainer::GlobalVariableId(definition)
                }
            },
            ast::Item::ConstantDeclaration(constant_declaration) => {
                let definition =
                    self.global_constant_to_def(&InFile::new(file_id, constant_declaration))?;
                if is_in_body {
                    DefinitionWithBodyId::GlobalConstant(definition).into()
                } else {
                    ChildContainer::GlobalConstantId(definition)
                }
            },
            ast::Item::OverrideDeclaration(override_declaration) => {
                let definition =
                    self.global_override_to_def(&InFile::new(file_id, override_declaration))?;
                if is_in_body {
                    DefinitionWithBodyId::Override(definition).into()
                } else {
                    ChildContainer::OverrideId(definition)
                }
            },
            ast::Item::TypeAliasDeclaration(type_alias_declaration) => {
                let definition =
                    self.global_type_alias_to_def(&InFile::new(file_id, type_alias_declaration))?;
                ChildContainer::TypeAliasId(definition)
            },
            ast::Item::StructDeclaration(struct_declaration) => {
                let definition =
                    self.global_struct_to_def(&InFile::new(file_id, struct_declaration))?;
                ChildContainer::StructId(definition)
            },
            ast::Item::AssertStatement(assert_statement) => {
                let definition =
                    self.global_assert_statement_to_def(&InFile::new(file_id, assert_statement))?;
                if is_in_body {
                    DefinitionWithBodyId::GlobalAssertStatement(definition).into()
                } else {
                    ChildContainer::GlobalAssertStatementId(definition)
                }
            },
            ast::Item::GlobalCompoundDeclaration(global_compound_declaration) => {
                global_compound_declaration
                    .items()
                    .find_map(|item| self.item_to_container(file_id, item, is_in_body))?
            },
        };
        Some(child_container)
    }

    #[must_use]
    #[expect(clippy::unused_self, reason = "intentional API")]
    pub const fn module(
        &self,
        file_id: EditionedFileId,
    ) -> Module {
        Module { file_id }
    }

    fn import_to_def(
        &self,
        source: &InFile<ast::ImportStatement>,
    ) -> Option<ImportId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn function_to_def(
        &self,
        source: &InFile<ast::FunctionDeclaration>,
    ) -> Option<FunctionId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_constant_to_def(
        &self,
        source: &InFile<ast::ConstantDeclaration>,
    ) -> Option<GlobalConstantId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_variable_to_def(
        &self,
        source: &InFile<ast::VariableDeclaration>,
    ) -> Option<GlobalVariableId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_override_to_def(
        &self,
        source: &InFile<ast::OverrideDeclaration>,
    ) -> Option<OverrideId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_type_alias_to_def(
        &self,
        source: &InFile<ast::TypeAliasDeclaration>,
    ) -> Option<TypeAliasId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_struct_to_def(
        &self,
        source: &InFile<ast::StructDeclaration>,
    ) -> Option<StructId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    fn global_assert_statement_to_def(
        &self,
        source: &InFile<ast::AssertStatement>,
    ) -> Option<GlobalAssertStatementId> {
        let ast_id_map = AstIdMap::of(self.db, source.file_id);
        let id = ast_id_map.try_ast_id(&source.value)?;
        Some(Location::new(source.file_id, id).intern(self.db))
    }

    #[must_use]
    pub fn resolve_as_callable(
        &self,
        call: &ast::IdentExpression,
        file_id: EditionedFileId, // TODO get container from root node
    ) -> Option<ResolvedCall> {
        self.analyze(call.syntax(), file_id)?
            .resolve_callable(self.db, call)
    }

    #[must_use]
    pub fn resolve_field(
        &self,
        field: &ast::FieldExpression,
        file_id: EditionedFileId, // TODO get container from root node
    ) -> Option<Field> {
        self.analyze(field.syntax(), file_id)?.resolve_field(field)
    }

    // pub fn resolve_name(
    //     &self,
    //     name: &ast::Name,
    //     file_id: EditionedFileId, // TODO get container from root node
    // ) -> Option<Name> {
    //     self.analyze(name.syntax(), file_id)?.resolve_name(name)
    // }
}

#[expect(clippy::partial_pub_fields, unused, reason = "matches rust-analyzer")]
#[derive(Debug)]
pub struct SemanticsScope<'db> {
    pub db: &'db dyn HirDatabase,
    infer_body: Option<DefinitionWithBodyId>,
    file_id: EditionedFileId,
    resolver: Resolver<'db>,
}
