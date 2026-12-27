mod lower;
pub mod scope;

use base_db::{Lookup as _, SourceDatabase};
use either::Either;
use la_arena::{Arena, ArenaMap, Idx};
use rustc_hash::FxHashMap;
use syntax::{ast, pointer::AstPointer};
use triomphe::Arc;

use crate::{
    HasSource as _,
    attributes::Attribute,
    db::{DefinitionWithBodyId, DefinitionWithExpressionBodyId},
    expression::{ExpressionId, Statement, StatementId},
    expression_store::{ExpressionSourceMap, ExpressionStore, SyntheticSyntax},
    item_tree::Name,
    type_specifier::IdentExpressionId,
};

pub type BindingId = Idx<Binding>;
/// A local or parameter binding.
#[derive(Debug, PartialEq, Eq)]
pub struct Binding {
    pub name: Name,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Body {
    pub store: ExpressionStore,
    pub statements: Arena<Statement>,
    pub bindings: Arena<Binding>,
    // for functions
    pub parameters: Vec<BindingId>,
    pub root: StatementId,
}

impl std::ops::Deref for Body {
    type Target = ExpressionStore;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.store
    }
}

/// An item body together with the mapping from syntax nodes to HIR expression
/// IDs.
///
/// This is needed to go from, for example, a position in a file to the HIR
/// expression containing it; but for type inference etc., we want to operate on
/// a structure that is agnostic to the actual positions of expressions in the
/// file, so that we do not recompute types whenever some whitespace is typed.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct BodySourceMap {
    expressions: ExpressionSourceMap,

    statement_map: FxHashMap<AstPointer<ast::Statement>, StatementId>,
    statement_map_back: ArenaMap<StatementId, Result<AstPointer<ast::Statement>, SyntheticSyntax>>,

    binding_map: FxHashMap<AstPointer<ast::Name>, BindingId>,
    binding_map_back: ArenaMap<BindingId, Result<AstPointer<ast::Name>, SyntheticSyntax>>,
}

#[salsa::tracked]
impl Body {
    #[salsa::tracked(returns(deref))]
    pub fn of(
        db: &dyn SourceDatabase,
        definition: DefinitionWithBodyId,
    ) -> Arc<Self> {
        Self::with_source_map(db, definition).0.clone()
    }

    #[salsa::tracked(lru = 512, returns(ref))]
    pub fn with_source_map(
        db: &dyn SourceDatabase,
        definition: DefinitionWithBodyId,
    ) -> (Arc<Self>, Arc<BodySourceMap>) {
        let file_id = definition.file_id(db);
        let (body, source_map) = match definition {
            DefinitionWithBodyId::Function(id) => {
                let location = id.lookup(db);
                let source = location.source(db);
                let parameters = source.value.parameter_list();
                let body = source.value.body();

                lower::lower_function_body(db, file_id, parameters, body)
            },
        };

        (Arc::new(body), Arc::new(source_map))
    }
}

impl BodySourceMap {
    #[must_use]
    pub fn lookup_expression(
        &self,
        source: &AstPointer<ast::Expression>,
    ) -> Option<ExpressionId> {
        self.expressions.lookup_expression(source)
    }

    #[must_use]
    pub fn lookup_statement(
        &self,
        source: &AstPointer<ast::Statement>,
    ) -> Option<StatementId> {
        self.statement_map.get(source).copied()
    }

    #[must_use]
    pub fn lookup_binding(
        &self,
        source: &AstPointer<ast::Name>,
    ) -> Option<BindingId> {
        self.binding_map.get(source).copied()
    }

    #[must_use]
    pub fn lookup_ident_expression(
        &self,
        source: &AstPointer<ast::IdentExpression>,
    ) -> Option<IdentExpressionId> {
        self.expressions.lookup_ident_expression(source)
    }

    pub fn binding_to_source(
        &self,
        binding: BindingId,
    ) -> Result<&AstPointer<ast::Name>, &SyntheticSyntax> {
        self.binding_map_back[binding].as_ref()
    }

    pub fn expression_to_source(
        &self,
        expression: ExpressionId,
    ) -> Result<&AstPointer<ast::Expression>, &SyntheticSyntax> {
        self.expressions.expression_to_source(expression)
    }

    pub fn statement_to_source(
        &self,
        statement: StatementId,
    ) -> Result<&AstPointer<ast::Statement>, &SyntheticSyntax> {
        self.statement_map_back[statement].as_ref()
    }

    #[must_use]
    pub const fn expression_source_map(&self) -> &ExpressionSourceMap {
        &self.expressions
    }
}

/// A [`Body`] for items that only contain an expression, such as `var` declarations.
#[derive(Debug, PartialEq, Eq)]
pub struct ExpressionBody {
    pub store: ExpressionStore,
    pub root: ExpressionId,
}

impl std::ops::Deref for ExpressionBody {
    type Target = ExpressionStore;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.store
    }
}

#[salsa::tracked]
impl ExpressionBody {
    #[salsa::tracked(returns(deref))]
    pub fn of(
        db: &dyn SourceDatabase,
        definition: DefinitionWithExpressionBodyId,
    ) -> Arc<Self> {
        Self::with_source_map(db, definition).0.clone()
    }

    #[salsa::tracked(lru = 512, returns(ref))]
    pub fn with_source_map(
        db: &dyn SourceDatabase,
        definition: DefinitionWithExpressionBodyId,
    ) -> (Arc<Self>, Arc<ExpressionSourceMap>) {
        let file_id = definition.file_id(db);
        let (body, source_map) = match definition {
            DefinitionWithExpressionBodyId::GlobalVariable(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_variable_declaration(db, file_id, &source.value)
            },
            DefinitionWithExpressionBodyId::GlobalConstant(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_constant_declaration(db, file_id, &source.value)
            },
            DefinitionWithExpressionBodyId::Override(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_override_declaration(db, file_id, &source.value)
            },
            DefinitionWithExpressionBodyId::GlobalAssertStatement(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_assert_statement(db, file_id, &source.value)
            },
        };

        (Arc::new(body), Arc::new(source_map))
    }
}
