mod literal;
pub mod lower;
pub mod path;
mod precedence;

use std::ops::Index;

use base_db::SourceDatabase;
use either::Either;
use la_arena::{Arena, ArenaMap};
use rustc_hash::{FxHashMap, FxHashSet};
use syntax::{
    ast,
    pointer::{AstPointer, SyntaxNodePointer},
};

use crate::{
    InFile,
    attributes::{Attribute, AttributeId},
    body::Body,
    db::{DefinitionWithBodyId, ModuleDefinitionId},
    expression::{Expression, ExpressionId},
    signature::{
        AssertStatementSignature, ConstantSignature, FunctionSignature, OverrideSignature,
        StructSignature, TypeAliasSignature, VariableSignature,
    },
    type_specifier::{
        IdentExpression, IdentExpressionId, IdentOrTypeId, TypeSpecifier, TypeSpecifierId,
    },
};

#[derive(PartialEq, Eq, Debug)]
pub struct SyntheticSyntax;

/// An arena with expressions.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct ExpressionStore {
    pub exprs: Arena<Expression>,
    pub types: Arena<TypeSpecifier>,
    pub idents: Arena<IdentExpression>,
    pub attributes: Arena<Attribute>,
    /// Used for signatures and for bodies.
    /// For example, a `const foo: vec3<f32> = vec3f(1,2,3);` will have two stores.
    /// One for the `const foo: vec3<f32>` part and another one for `vec3f(1,2,3);`.
    /// Separating them gives us more fine grained incrementality.
    pub store_source: ExpressionStoreSource,
}

#[derive(Default, Debug, PartialEq, Eq, Copy, Clone)]
pub enum ExpressionStoreSource {
    #[default]
    Body,
    Signature,
}

/// Owner of an expression store - either a body or a signature.
// NOTE: This type cannot be `salsa::Supertype` as its variants are overlapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExpressionStoreOwnerId {
    Signature(ModuleDefinitionId),
    Body(DefinitionWithBodyId),
}

impl Index<ExpressionId> for ExpressionStore {
    type Output = Expression;

    #[inline]
    fn index(
        &self,
        index: ExpressionId,
    ) -> &Expression {
        &self.exprs[index]
    }
}

impl Index<TypeSpecifierId> for ExpressionStore {
    type Output = TypeSpecifier;

    #[inline]
    fn index(
        &self,
        index: TypeSpecifierId,
    ) -> &TypeSpecifier {
        &self.types[index]
    }
}

impl Index<IdentExpressionId> for ExpressionStore {
    type Output = IdentExpression;

    #[inline]
    fn index(
        &self,
        index: IdentExpressionId,
    ) -> &IdentExpression {
        &self.idents[index]
    }
}

impl Index<AttributeId> for ExpressionStore {
    type Output = Attribute;

    #[inline]
    fn index(
        &self,
        index: AttributeId,
    ) -> &Attribute {
        &self.attributes[index]
    }
}

impl ExpressionStore {
    pub fn of(
        db: &dyn SourceDatabase,
        owner: ExpressionStoreOwnerId,
    ) -> &Self {
        match owner {
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Function(id)) => {
                &FunctionSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalVariable(id)) => {
                &VariableSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalConstant(id)) => {
                &ConstantSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Override(id)) => {
                &OverrideSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Struct(id)) => {
                &StructSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::TypeAlias(id)) => {
                &TypeAliasSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalAssertStatement(id)) => {
                &AssertStatementSignature::of(db, id).store
            },
            ExpressionStoreOwnerId::Body(definition) => &Body::of(db, definition).store,
        }
    }

    pub fn with_source_map(
        db: &dyn SourceDatabase,
        owner: ExpressionStoreOwnerId,
    ) -> (&Self, &ExpressionSourceMap) {
        match owner {
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Function(id)) => {
                let (data, source_map) = FunctionSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalVariable(id)) => {
                let (data, source_map) = VariableSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalConstant(id)) => {
                let (data, source_map) = ConstantSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Override(id)) => {
                let (data, source_map) = OverrideSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::Struct(id)) => {
                let (data, source_map) = StructSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::TypeAlias(id)) => {
                let (data, source_map) = TypeAliasSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Signature(ModuleDefinitionId::GlobalAssertStatement(id)) => {
                let (data, source_map) = AssertStatementSignature::with_source_map(db, id);
                (&data.store, source_map)
            },
            ExpressionStoreOwnerId::Body(definition) => {
                let (body, source_map) = Body::with_source_map(db, definition);
                (&body.store, source_map.expression_source_map())
            },
        }
    }
}

#[derive(Default, Debug, Eq)]
pub struct ExpressionSourceMap {
    expression_map: FxHashMap<AstPointer<ast::Expression>, ExpressionId>,
    expression_map_back:
        ArenaMap<ExpressionId, Result<AstPointer<ast::Expression>, SyntheticSyntax>>,
    type_map: FxHashMap<AstPointer<ast::TypeSpecifier>, TypeSpecifierId>,
    type_map_back:
        ArenaMap<TypeSpecifierId, Result<AstPointer<ast::TypeSpecifier>, SyntheticSyntax>>,
    ident_map: FxHashMap<AstPointer<ast::IdentExpression>, IdentExpressionId>,
    ident_map_back:
        ArenaMap<IdentExpressionId, Result<AstPointer<ast::IdentExpression>, SyntheticSyntax>>,

    /// Diagnostics accumulated during lowering. These contain `AstPtr`s and so are stored in
    /// the source map (since they're just as volatile).
    diagnostics: Vec<ExpressionStoreDiagnostic>,
}

impl PartialEq for ExpressionSourceMap {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        // we only need to compare one of the two mappings
        // as the other is a reverse mapping and thus will compare
        // the same as normal mapping
        let Self {
            expression_map: _,
            expression_map_back,
            type_map: _,
            type_map_back,
            ident_map: _,
            ident_map_back,
            diagnostics,
        }: &Self = self;

        *expression_map_back == other.expression_map_back
            && *type_map_back == other.type_map_back
            && *ident_map_back == other.ident_map_back
            && *diagnostics == other.diagnostics
    }
}

/// The body of an item (function, const etc.).
#[derive(Debug, Eq, PartialEq, Default)]
pub struct ExpressionStoreBuilder {
    exprs: Arena<Expression>,
    types: Arena<TypeSpecifier>,
    idents: Arena<IdentExpression>,
    attributes: Arena<Attribute>,

    store_source: ExpressionStoreSource,

    expression_map: FxHashMap<AstPointer<ast::Expression>, ExpressionId>,
    expression_map_back:
        ArenaMap<ExpressionId, Result<AstPointer<ast::Expression>, SyntheticSyntax>>,
    type_map: FxHashMap<AstPointer<ast::TypeSpecifier>, TypeSpecifierId>,
    type_map_back:
        ArenaMap<TypeSpecifierId, Result<AstPointer<ast::TypeSpecifier>, SyntheticSyntax>>,
    ident_map: FxHashMap<AstPointer<ast::IdentExpression>, IdentExpressionId>,
    ident_map_back:
        ArenaMap<IdentExpressionId, Result<AstPointer<ast::IdentExpression>, SyntheticSyntax>>,

    diagnostics: Vec<ExpressionStoreDiagnostic>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ExpressionStoreDiagnostic {
    NumberOverflowed {
        node: InFile<AstPointer<ast::Literal>>,
    },
    InexactHexFloat {
        node: InFile<AstPointer<ast::Literal>>,
    },
    MissingF16Extension {
        node: InFile<AstPointer<ast::Expression>>,
    },
    MissingF64Extension {
        node: InFile<AstPointer<ast::Expression>>,
    },
    MissingInt64Extension {
        node: InFile<AstPointer<ast::Expression>>,
    },
    PrecedenceParensRequired {
        expression: InFile<AstPointer<ast::Expression>>,
        operation_a: ast::operators::BinaryOperation,
        operation_b: ast::operators::BinaryOperation,
    },
}
impl ExpressionStoreDiagnostic {
    const fn from_parse_literal_error(
        error: literal::ParseLiteralError,
        literal_node: InFile<AstPointer<ast::Literal>>,
    ) -> Self {
        match error {
            literal::ParseLiteralError::Overflow => Self::NumberOverflowed { node: literal_node },
            literal::ParseLiteralError::Inexact => Self::InexactHexFloat { node: literal_node },
        }
    }
}

impl ExpressionStoreBuilder {
    #[must_use]
    pub fn finish(self) -> (ExpressionStore, ExpressionSourceMap) {
        let Self {
            mut exprs,
            mut types,
            mut idents,
            mut attributes,
            store_source,
            mut expression_map,
            mut expression_map_back,
            mut type_map,
            mut type_map_back,
            mut ident_map,
            mut ident_map_back,
            mut diagnostics,
        } = self;
        exprs.shrink_to_fit();
        types.shrink_to_fit();
        idents.shrink_to_fit();
        attributes.shrink_to_fit();
        expression_map.shrink_to_fit();
        expression_map_back.shrink_to_fit();
        type_map.shrink_to_fit();
        type_map_back.shrink_to_fit();
        ident_map.shrink_to_fit();
        ident_map_back.shrink_to_fit();
        diagnostics.shrink_to_fit();
        (
            ExpressionStore {
                exprs,
                types,
                idents,
                attributes,
                store_source,
            },
            ExpressionSourceMap {
                expression_map,
                expression_map_back,
                type_map,
                type_map_back,
                ident_map,
                ident_map_back,
                diagnostics,
            },
        )
    }
}

impl ExpressionSourceMap {
    #[must_use]
    pub fn lookup_expression(
        &self,
        source: &AstPointer<ast::Expression>,
    ) -> Option<ExpressionId> {
        self.expression_map.get(source).copied()
    }

    pub fn expression_to_source(
        &self,
        expression: ExpressionId,
    ) -> Result<&AstPointer<ast::Expression>, &SyntheticSyntax> {
        self.expression_map_back[expression].as_ref()
    }

    #[must_use]
    pub fn lookup_type_specifier(
        &self,
        source: &AstPointer<ast::TypeSpecifier>,
    ) -> Option<TypeSpecifierId> {
        self.type_map.get(source).copied()
    }

    pub fn type_specifier_to_source(
        &self,
        expression: TypeSpecifierId,
    ) -> Result<&AstPointer<ast::TypeSpecifier>, &SyntheticSyntax> {
        self.type_map_back[expression].as_ref()
    }

    #[must_use]
    pub fn lookup_ident_expression(
        &self,
        source: &AstPointer<ast::IdentExpression>,
    ) -> Option<IdentExpressionId> {
        self.ident_map.get(source).copied()
    }

    pub fn ident_expression_to_source(
        &self,
        expression: IdentExpressionId,
    ) -> Result<&AstPointer<ast::IdentExpression>, &SyntheticSyntax> {
        self.ident_map_back[expression].as_ref()
    }

    pub fn ident_or_type_to_source(
        &self,
        ident_or_type: IdentOrTypeId,
    ) -> Result<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>, &SyntheticSyntax>
    {
        match ident_or_type {
            IdentOrTypeId::Ident(id) => self
                .ident_expression_to_source(id)
                .map(|value| value.clone().wrap_left()),
            IdentOrTypeId::Type(id) => self
                .type_specifier_to_source(id)
                .map(|value| value.clone().wrap_right()),
        }
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[ExpressionStoreDiagnostic] {
        &self.diagnostics
    }
}
