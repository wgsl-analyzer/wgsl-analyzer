//! A high-level object-oriented access to code.
#![warn(unused)]

pub mod db;
pub mod definition;
pub mod diagnostics;
mod from_id;
pub mod semantics;
pub mod source_analyzer;

use base_db::{EditionedFileId, Lookup as _, SourceDatabase};
use either::Either;
use hir_def::{
    AstIdMap, DefinitionWithBodyId, FunctionId, GlobalAssertStatementId, GlobalConstantId,
    GlobalVariableId, HasSource as _, ImportId, InFile, ModuleDefinitionId, OverrideId, StructId,
    TypeAliasId,
    body::{BindingId, Body},
    expression_store::{ExpressionStore, ExpressionStoreOwnerId},
    item_scope::ItemScope,
    item_tree::{ItemTree, ModuleItemId},
    signature::{FieldId, FunctionSignature, ParameterId, StructSignature},
};
pub use hir_def::{
    expression_store::path::Path,
    item_tree::Name,
    mod_path::ModPath,
    resolver::{ResolveKind, Resolver},
};
use hir_ty::infer::InferenceResult;
pub use hir_ty::{AddressSpace, db::HirDatabase};
use stdx::impl_from;
use syntax::{AstNode as _, HasName as _, SyntaxNode, ast};

pub use crate::{
    diagnostics::*,
    semantics::{Semantics, SemanticsScope},
};

/// Describes a single WESL package. It is the main interface with which a packages's dependencies interact.
/// Mostly, it should be just a proxy for the root module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Package {
    pub(crate) id: base_db::Package,
}

pub trait HasSource {
    type Ast;
    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>>;
}

type ExprOrStatement = Either<ast::Expression, ast::Statement>;

#[must_use]
pub fn nearest_scope(node: &SyntaxNode) -> Option<ExprOrStatement> {
    node.siblings(syntax::Direction::Prev)
        .find_map(|sib| {
            if ExprOrStatement::can_cast(sib.kind()) {
                ExprOrStatement::cast(sib)
            } else {
                None
            }
        })
        .or_else(|| node.ancestors().find_map(ExprOrStatement::cast))
}

fn is_node_in_body(
    node: &SyntaxNode,
    item: &ast::Item,
) -> bool {
    let child_offset = node.text_range().start();
    match item {
        ast::Item::FunctionDeclaration(function_declaration) => function_declaration
            .body()
            .is_some_and(|compound_statement| {
                compound_statement
                    .syntax()
                    .text_range()
                    .contains(child_offset)
            }),
        ast::Item::VariableDeclaration(variable_declaration) => variable_declaration
            .init()
            .is_some_and(|expression| expression.syntax().text_range().contains(child_offset)),
        ast::Item::ConstantDeclaration(constant_declaration) => constant_declaration
            .init()
            .is_some_and(|expression| expression.syntax().text_range().contains(child_offset)),
        ast::Item::OverrideDeclaration(override_declaration) => override_declaration
            .init()
            .is_some_and(|expression| expression.syntax().text_range().contains(child_offset)),
        ast::Item::AssertStatement(assert_statement) => assert_statement
            .expression()
            .is_some_and(|expression| expression.syntax().text_range().contains(child_offset)),
        ast::Item::ImportStatement(_)
        | ast::Item::TypeAliasDeclaration(_)
        | ast::Item::StructDeclaration(_) => false,
        ast::Item::GlobalCompoundDeclaration(global_compound_declaration) => {
            global_compound_declaration
                .items()
                .any(|item| is_node_in_body(node, &item))
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[expect(clippy::enum_variant_names, reason = "Suffix makes sense")]
pub enum ChildContainer {
    /// This variant is for when the expression is inside the body.
    DefinitionWithBodyId(DefinitionWithBodyId),
    ImportId(ImportId),
    FunctionId(FunctionId),
    GlobalVariableId(GlobalVariableId),
    GlobalConstantId(GlobalConstantId),
    OverrideId(OverrideId),
    StructId(StructId),
    TypeAliasId(TypeAliasId),
    GlobalAssertStatementId(GlobalAssertStatementId),
}

impl_from!(
    DefinitionWithBodyId,
    ImportId,
    FunctionId,
    GlobalVariableId,
    GlobalConstantId,
    OverrideId,
    StructId,
    TypeAliasId
    for ChildContainer
);

impl ChildContainer {
    pub fn file_id(
        self,
        db: &dyn SourceDatabase,
    ) -> EditionedFileId {
        match self {
            Self::DefinitionWithBodyId(id) => id.file_id(db),
            Self::ImportId(id) => id.lookup(db).file_id,
            Self::FunctionId(id) => id.lookup(db).file_id,
            Self::GlobalVariableId(id) => id.lookup(db).file_id,
            Self::GlobalConstantId(id) => id.lookup(db).file_id,
            Self::OverrideId(id) => id.lookup(db).file_id,
            Self::StructId(id) => id.lookup(db).file_id,
            Self::TypeAliasId(id) => id.lookup(db).file_id,
            Self::GlobalAssertStatementId(id) => id.lookup(db).file_id,
        }
    }

    #[must_use]
    pub const fn as_def_with_body_id(self) -> Option<DefinitionWithBodyId> {
        if let Self::DefinitionWithBodyId(id) = self {
            Some(id)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Local {
    pub parent: FunctionId,
    pub binding: BindingId,
}

impl HasSource for Local {
    type Ast = ast::Name;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        let file_id = self.parent.lookup(db).file_id;
        let (_, source_map) =
            Body::with_source_map(db, DefinitionWithBodyId::Function(self.parent));
        let binding = source_map.binding_to_source(self.binding).ok()?;
        let root = file_id.parse(db).syntax();
        Some(InFile::new(file_id, binding.value.to_node(&root)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct Parameter {
    pub id: ParameterId,
}

impl HasSource for Parameter {
    type Ast = ast::Parameter;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        let function_data = FunctionSignature::of(db, self.id.function);
        let parameter_data = &function_data.parameters[self.id.param];
        let parameter_name = &parameter_data.name;

        let function = self.id.function.lookup(db).source(db);

        let parameter = function
            .value
            .parameter_list()?
            .parameters()
            .find_map(|parameter| {
                let name = parameter.name()?;
                (name.ident_token()?.text() == parameter_name.as_str()).then_some(parameter)
            })?;

        Some(InFile::new(function.file_id, parameter))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Function {
    id: FunctionId,
}

impl HasSource for Function {
    type Ast = ast::FunctionDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct GlobalVariable {
    id: GlobalVariableId,
}

impl HasSource for GlobalVariable {
    type Ast = ast::VariableDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct GlobalConstant {
    id: GlobalConstantId,
}

impl HasSource for GlobalConstant {
    type Ast = ast::ConstantDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Override {
    id: OverrideId,
}

impl HasSource for Override {
    type Ast = ast::OverrideDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Struct {
    id: StructId,
}

impl HasSource for Struct {
    type Ast = ast::StructDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct TypeAlias {
    id: TypeAliasId,
}

impl HasSource for TypeAlias {
    type Ast = ast::TypeAliasDeclaration;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct GlobalAssertStatement {
    id: GlobalAssertStatementId,
}

impl HasSource for GlobalAssertStatement {
    type Ast = ast::AssertStatement;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        Some(self.id.lookup(db).source(db))
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, Hash)]
pub struct Field {
    pub id: FieldId,
}

impl HasSource for Field {
    type Ast = ast::StructMember;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        let struct_data = StructSignature::of(db, self.id.r#struct);
        let field_data = &struct_data.fields()[self.id.field];
        let field_name = &field_data.name;

        let r#struct = self.id.r#struct.lookup(db).source(db);

        let field = r#struct.value.body()?.fields().find_map(|field| {
            let name = field.name()?;
            (name.ident_token()?.text() == field_name.as_str()).then_some(field)
        })?;

        Some(InFile::new(r#struct.file_id, field))
    }
}

/// The defs which can be visible in the module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleDefinition {
    Function(Function),
    GlobalVariable(GlobalVariable),
    GlobalConstant(GlobalConstant),
    Override(Override),
    Struct(Struct),
    TypeAlias(TypeAlias),
    GlobalAssertStatement(GlobalAssertStatement),
}

impl ModuleDefinition {
    #[must_use]
    pub const fn as_def_id(self) -> ModuleDefinitionId {
        match self {
            Self::Function(function) => ModuleDefinitionId::Function(function.id),
            Self::GlobalVariable(variable) => ModuleDefinitionId::GlobalVariable(variable.id),
            Self::GlobalConstant(constant) => ModuleDefinitionId::GlobalConstant(constant.id),
            Self::Override(override_declaration) => {
                ModuleDefinitionId::Override(override_declaration.id)
            },
            Self::Struct(r#struct) => ModuleDefinitionId::Struct(r#struct.id),
            Self::TypeAlias(type_alias) => ModuleDefinitionId::TypeAlias(type_alias.id),
            Self::GlobalAssertStatement(global_assert_statement) => {
                ModuleDefinitionId::GlobalAssertStatement(global_assert_statement.id)
            },
        }
    }

    #[must_use]
    pub const fn as_def_with_body_id(self) -> Option<DefinitionWithBodyId> {
        match self {
            Self::Function(function) => Some(DefinitionWithBodyId::Function(function.id)),
            Self::GlobalVariable(variable) => {
                Some(DefinitionWithBodyId::GlobalVariable(variable.id))
            },
            Self::GlobalConstant(constant) => {
                Some(DefinitionWithBodyId::GlobalConstant(constant.id))
            },
            Self::Override(override_declaration) => {
                Some(DefinitionWithBodyId::Override(override_declaration.id))
            },
            Self::GlobalAssertStatement(global_assert_statement) => Some(
                DefinitionWithBodyId::GlobalAssertStatement(global_assert_statement.id),
            ),
            Self::Struct(_) | Self::TypeAlias(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Module {
    pub file_id: EditionedFileId,
}

impl HasSource for Module {
    type Ast = ast::SourceFile;

    fn source(
        self,
        db: &dyn SourceDatabase,
    ) -> Option<InFile<Self::Ast>> {
        let source_file = self.file_id.parse(db).tree();
        Some(InFile::new(self.file_id, source_file))
    }
}

impl<'db> Module {
    pub fn definitions(
        self,
        db: &'db dyn HirDatabase,
    ) -> Vec<ModuleDefinition> {
        let item_scope = ItemScope::of(db, self.file_id);
        item_scope
            .definitions
            .iter()
            .copied()
            .map(ModuleDefinition::from)
            .collect()
    }

    pub fn semantic_diagnostics(
        self,
        db: &'db dyn HirDatabase,
        accumulator: &mut Vec<AnyDiagnostic>,
    ) {
        validate_identifiers(self.file_id, db, accumulator);

        for item in self.definitions(db) {
            semantic_diagnostics_for(db, item, accumulator);
        }

        for diagnostic in &ItemScope::of(db, self.file_id).diagnostics {
            accumulator.push(diagnostics::any_diag_from_def_diagnostic(db, diagnostic));
        }
    }
}

fn semantic_diagnostics_for(
    db: &dyn HirDatabase,
    item: ModuleDefinition,
    accumulator: &mut Vec<AnyDiagnostic>,
) {
    check_expression_errors(db, accumulator, item);
    check_type_errors(db, accumulator, item);
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "clippy bug")]
/// Check for identifiers starting with "__". These are invalid according the WGSL specification.
///
/// See: <https://www.w3.org/TR/WGSL/#identifiers>
fn validate_identifiers(
    file_id: EditionedFileId,
    db: &dyn HirDatabase,
    accumulator: &mut Vec<AnyDiagnostic>,
) {
    let item_tree = ItemTree::of(db, file_id);
    let ast_id_map = AstIdMap::of(db, file_id);
    let root = file_id.parse(db).syntax();

    macro_rules! validate {
        (
            $id:expr,
            $item_tree:expr,
            $ast_id_map:expr,
            $root:expr,
            $accumulator:expr,
            $file_id:expr
        ) => {{
            let data = &$item_tree[*$id];
            if data.name.as_str().starts_with("__") {
                let ast_ptr = $ast_id_map.get(*$id);
                let node = ast_ptr.to_node(&$root);
                if let Some(name_node) = node.name() {
                    $accumulator.push(AnyDiagnostic::InvalidIdentifier {
                        file_id: $file_id,
                        name: data.name.clone(),
                        range: name_node.syntax().text_range(),
                    });
                }
            }
        }};
    }

    for item in item_tree.top_level_items() {
        match item {
            ModuleItemId::Function(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::GlobalVariable(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::GlobalConstant(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::Override(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::Struct(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::TypeAlias(id) => {
                validate!(id, item_tree, ast_id_map, root, accumulator, file_id);
            },
            ModuleItemId::ImportStatement(_) | ModuleItemId::GlobalAssertStatement(_) => {},
        }
    }
}

fn check_expression_errors(
    db: &dyn HirDatabase,
    accumulator: &mut Vec<AnyDiagnostic>,
    item: ModuleDefinition,
) {
    let (_, signature_map) =
        ExpressionStore::with_source_map(db, ExpressionStoreOwnerId::Signature(item.as_def_id()));
    for diagnostic in signature_map.diagnostics() {
        accumulator.push(any_diag_from_expression_store_diagnostic(diagnostic));
    }

    if let Some(definition) = item.as_def_with_body_id() {
        let (_, body_map) =
            ExpressionStore::with_source_map(db, ExpressionStoreOwnerId::Body(definition));
        for diagnostic in body_map.diagnostics() {
            accumulator.push(any_diag_from_expression_store_diagnostic(diagnostic));
        }
    }
}

fn check_type_errors(
    db: &dyn HirDatabase,
    accumulator: &mut Vec<AnyDiagnostic>,
    item: ModuleDefinition,
) {
    let (_, signature_map) =
        ExpressionStore::with_source_map(db, ExpressionStoreOwnerId::Signature(item.as_def_id()));
    let signature_inference = InferenceResult::of_signature(db, item.as_def_id());
    for diagnostic in signature_inference.diagnostics() {
        match AnyDiagnostic::inference_diagnostic(db, diagnostic, signature_map, None) {
            Some(diagnostic) => accumulator.push(diagnostic),
            None => {
                tracing::warn!("could not create diagnostic from {:?}", diagnostic);
            },
        }
    }

    if let Some(definition) = item.as_def_with_body_id() {
        let (_, body_source_map) = Body::with_source_map(db, definition);
        let (body_inference, _) = InferenceResult::of_body(db, definition);
        for diagnostic in body_inference.diagnostics() {
            match AnyDiagnostic::inference_diagnostic(
                db,
                diagnostic,
                body_source_map.expression_source_map(),
                Some(body_source_map),
            ) {
                Some(diagnostic) => accumulator.push(diagnostic),
                None => {
                    tracing::warn!("could not create diagnostic from {:?}", diagnostic);
                },
            }
        }
    }
}

pub use hir_ty::setup_tracing;
