use base_db::EditionedFileId;
use either::Either;
use hir_def::{
    InFile,
    body::{
        BindingId, Body, BodySourceMap,
        scope::{ExprScopes, ScopeId},
    },
    db::{DefinitionWithBodyId, ModuleDefinitionId},
    expression::{ExpressionId, StatementId},
    expression_store::{ExpressionSourceMap, ExpressionStore, ExpressionStoreOwnerId},
    type_specifier::IdentExpressionId,
};
pub use hir_ty::{AddressSpace, db::HirDatabase};
use hir_ty::{infer::InferenceResult, lower::ResolvedCall, ty::Type};
use syntax::{AstNode as _, SyntaxNode, ast};

use crate::ExprOrStatement;
pub use crate::{
    diagnostics::*,
    semantics::{Semantics, SemanticsScope},
    *,
};

pub struct SourceAnalyzer<'db> {
    pub(crate) file_id: EditionedFileId,
    pub(crate) resolver: Resolver<'db>,
    pub(crate) body_or_signature: Option<BodyOrSignature<'db>>,
    pub(crate) infer_body: Option<DefinitionWithBodyId>,
}

#[derive(Debug)]
pub(crate) enum BodyOrSignature<'db> {
    Body {
        definition: DefinitionWithBodyId,
        body: &'db Body,
        source_map: &'db BodySourceMap,
        infer: Option<&'db InferenceResult<'db>>,
    },
    Signature {
        definition: ModuleDefinitionId,
        store: &'db ExpressionStore,
        source_map: &'db ExpressionSourceMap,
        infer: Option<&'db InferenceResult<'db>>,
    },
}

impl<'db> SourceAnalyzer<'db> {
    pub(crate) fn new_for_body(
        db: &'db dyn HirDatabase,
        definition: DefinitionWithBodyId,
        node: InFile<&SyntaxNode>,
    ) -> Self {
        let (inference_result, _) = InferenceResult::of_body(db, definition);
        Self::new_for_body_(db, definition, node, Some(inference_result))
    }

    pub fn new_for_body_(
        db: &'db dyn HirDatabase,
        definition: DefinitionWithBodyId,
        node @ InFile { file_id, value: _ }: InFile<&SyntaxNode>,
        infer: Option<&'db InferenceResult<'db>>,
    ) -> Self {
        let (body, source_map) = Body::with_source_map(db, definition);
        let scopes = ExprScopes::of(db, definition.into());
        let scope = scope_for(db, scopes, source_map, node);
        let (_scope, _expr) = scope.unzip();
        let resolver = definition.resolver(db);
        SourceAnalyzer {
            file_id,
            resolver,
            body_or_signature: Some(BodyOrSignature::Body {
                definition,
                body,
                source_map,
                infer,
            }),
            infer_body: Some(definition),
        }
    }

    fn owner(&self) -> Option<ExpressionStoreOwnerId> {
        self.body_or_signature
            .as_ref()
            .map(|body_or_signature| match *body_or_signature {
                BodyOrSignature::Signature {
                    definition,
                    store: _,
                    source_map: _,
                    infer: _,
                } => definition.into(),
                BodyOrSignature::Body {
                    definition,
                    body: _,
                    source_map: _,
                    infer: _,
                } => definition.into(),
            })
    }

    fn infer(&self) -> Option<&'db InferenceResult<'db>> {
        match *self.body_or_signature.as_ref()? {
            BodyOrSignature::Signature {
                infer,
                definition: _,
                store: _,
                source_map: _,
            }
            | BodyOrSignature::Body {
                infer,
                definition: _,
                body: _,
                source_map: _,
            } => infer,
        }
    }

    pub(crate) fn store(&self) -> Option<&'db ExpressionStore> {
        self.body_or_signature
            .as_ref()
            .map(|body_or_signature| match *body_or_signature {
                BodyOrSignature::Signature {
                    store,
                    definition: _,
                    source_map: _,
                    infer: _,
                } => store,
                BodyOrSignature::Body {
                    body,
                    definition: _,
                    source_map: _,
                    infer: _,
                } => &body.store,
            })
    }

    pub(crate) fn store_source_map(
        &self
    ) -> Option<Either<&'db BodySourceMap, &'db ExpressionSourceMap>> {
        self.body_or_signature
            .as_ref()
            .map(|body_or_signature| match *body_or_signature {
                BodyOrSignature::Body {
                    source_map,
                    definition: _,
                    body: _,
                    infer: _,
                } => Either::Left(source_map),
                BodyOrSignature::Signature {
                    source_map,
                    definition: _,
                    store: _,
                    infer: _,
                } => Either::Right(source_map),
            })
    }

    #[must_use]
    pub fn type_of_expression(
        &self,
        expression: &ast::Expression,
    ) -> Option<Type> {
        let id = self.expression_id(expression)?;
        let infer = self.infer()?;
        Some(infer[id])
    }

    #[must_use]
    pub fn type_of_binding(
        &self,
        binding: &ast::Name,
    ) -> Option<Type> {
        let id = self.binding_id(binding)?;
        let infer = self.infer()?;
        Some(infer[id])
    }

    #[must_use]
    pub fn resolve_field(
        &self,
        field: &ast::FieldExpression,
    ) -> Option<Field> {
        let expression = self.expression_id(&ast::Expression::FieldExpression(field.clone()))?;
        let field = self.infer()?.field_resolution(expression)?;

        Some(Field { id: field })
    }

    // #[must_use]
    // pub fn resolve_name(
    //     &self,
    //     name: &ast::Name,
    // ) -> Option<Name> {
    //     let binding = self.binding_id(name)?;
    //     let field = self.infer()?.(binding)?;

    //     Some(Field { id: field })
    // }

    #[must_use]
    pub fn binding_id(
        &self,
        source: &ast::Name,
    ) -> Option<BindingId> {
        self.store_source_map()?
            .unwrap_left()
            .node_binding(InFile::new(self.file_id, source))
    }

    #[must_use]
    pub fn expression_id(
        &self,
        source: &ast::Expression,
    ) -> Option<ExpressionId> {
        self.store_source_map()?
            .unwrap_left()
            .node_expression(InFile::new(self.file_id, source))
    }

    #[must_use]
    pub fn ident_expression_id(
        &self,
        source: &ast::IdentExpression,
    ) -> Option<IdentExpressionId> {
        self.store_source_map()?
            .unwrap_left()
            .lookup_ident_expression(InFile::new(self.file_id, source))
    }

    #[must_use]
    pub fn statement_id(
        &self,
        source: &ast::Statement,
    ) -> Option<StatementId> {
        self.store_source_map()?
            .unwrap_left()
            .lookup_statement(InFile::new(self.file_id, source))
    }

    pub(crate) fn resolve_callable(
        &self,
        _db: &'db dyn SourceDatabase,
        call: &ast::IdentExpression,
    ) -> Option<ResolvedCall> {
        let expression_id = self.ident_expression_id(call)?;
        let resolved = self.infer()?.call_resolution(expression_id)?;
        Some(resolved)
    }

    #[must_use]
    pub fn resolver_for_scope(
        &self,
        db: &'db dyn SourceDatabase,
        scope: ExprOrStatement,
    ) -> Resolver<'db> {
        let store_owner = self.owner().unwrap();
        let mut resolver = match store_owner {
            ExpressionStoreOwnerId::Signature(module_definition_id) => {
                module_definition_id.resolver(db)
            },
            ExpressionStoreOwnerId::Body(definition_with_body_id) => {
                definition_with_body_id.resolver(db)
            },
        };
        let scopes = ExprScopes::of(db, store_owner);

        let scope_id = scope
            .map_left(|expression| {
                let id = self.expression_id(&expression)?;
                scopes.scope_for_expression(id)
            })
            .map_right(|statement| {
                let id = self.statement_id(&statement)?;
                scopes.scope_for_statement(id)
            })
            .into_inner();
        let Some(scope_id) = scope_id else {
            return resolver;
        };

        if let ExpressionStoreOwnerId::Body(DefinitionWithBodyId::Function(function)) = store_owner
        {
            resolver = resolver.push_expression_scope(function, scopes, scope_id);
        }

        resolver
    }
}

// Note: the `ExpressionId` here does not need to be accurate. What is important is that it points at the same inference root.
fn scope_for(
    db: &dyn SourceDatabase,
    scopes: &ExprScopes,
    source_map: &BodySourceMap,
    node: InFile<&SyntaxNode>,
) -> Option<(ScopeId, ExpressionId)> {
    node.ancestors(db)
        .take_while(|node| {
            let kind = node.kind();
            !ast::Item::can_cast(kind) || ast::ImportStatement::can_cast(kind)
        })
        .filter_map(|node| node.map(ast::Expression::cast).transpose())
        .filter_map(|expression| source_map.node_expression(expression.as_ref()))
        .find_map(|expression| {
            scopes
                .scope_for_expression(expression)
                .map(|scope| (scope, expression))
        })
}
