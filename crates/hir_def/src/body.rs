#![warn(unused)]
mod lower;
pub mod scope;

use base_db::{Lookup as _, SourceDatabase};
use either::Either;
use la_arena::{Arena, ArenaMap, Idx};
use rustc_hash::FxHashMap;
use syntax::{ast, pointer::AstPointer};
use triomphe::Arc;

use crate::{
    HasSource as _, InFile,
    db::DefinitionWithBodyId,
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

    pub root: Either<StatementId, ExpressionId>,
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

    statement_map: FxHashMap<InFile<AstPointer<ast::Statement>>, StatementId>,
    statement_map_back: ArenaMap<StatementId, InFile<AstPointer<ast::Statement>>>,

    binding_map: FxHashMap<InFile<AstPointer<ast::Name>>, BindingId>,
    binding_map_back: ArenaMap<BindingId, InFile<AstPointer<ast::Name>>>,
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
            DefinitionWithBodyId::GlobalVariable(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_variable_declaration(db, file_id, &source.value)
            },
            DefinitionWithBodyId::GlobalConstant(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_constant_declaration(db, file_id, &source.value)
            },
            DefinitionWithBodyId::Override(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_override_declaration(db, file_id, &source.value)
            },
            DefinitionWithBodyId::GlobalAssertStatement(id) => {
                let location = id.lookup(db);
                let source = location.source(db);

                lower::lower_global_assert_statement(db, file_id, &source.value)
            },
        };

        (Arc::new(body), Arc::new(source_map))
    }

    // #[salsa::tracked(lru = 512, returns(ref))]
    // pub fn with_source_map(
    //     db: &dyn SourceDatabase,
    //     definition: DefinitionWithBodyId,
    // ) -> (Arc<Self>, Arc<BodySourceMap>) {
    //     let _p = ::tracing::info_span!("body_with_source_map_query").entered();
    //     let mut parameters = None;
    //     let mut name = None;
    //     let file_id = definition.file_id(db);
    //     let (root, syntax_node) = {
    //         match definition {
    //             DefinitionWithBodyId::Function(id) => {
    //                 let location = id.lookup(db);
    //                 let source = location.source(db);
    //                 parameters = source.value.parameter_list();
    //                 let syntax_node = SyntaxNodePointer::new(&source.file_syntax(db));

    //                 (source.value.body().map(Either::Left), syntax_node)
    //             },
    //             DefinitionWithBodyId::GlobalVariable(id) => {
    //                 let location = id.lookup(db);
    //                 let source = location.source(db);
    //                 let syntax_node = SyntaxNodePointer::new(&source.file_syntax(db));

    //                 name = source.value.name();
    //                 (source.value.init().map(Either::Right), syntax_node)
    //             },
    //             DefinitionWithBodyId::GlobalConstant(id) => {
    //                 let location = id.lookup(db);
    //                 let source = location.source(db);
    //                 let syntax_node = SyntaxNodePointer::new(&source.file_syntax(db));

    //                 name = source.value.name();
    //                 (source.value.init().map(Either::Right), syntax_node)
    //             },
    //             DefinitionWithBodyId::Override(id) => {
    //                 let location = id.lookup(db);
    //                 let source = location.source(db);
    //                 let syntax_node = SyntaxNodePointer::new(&source.file_syntax(db));

    //                 name = source.value.name();
    //                 (source.value.init().map(Either::Right), syntax_node)
    //             },
    //             DefinitionWithBodyId::GlobalAssertStatement(id) => {
    //                 let location = id.lookup(db);
    //                 let source = location.source(db);
    //                 let syntax_node = SyntaxNodePointer::new(&source.file_syntax(db));

    //                 (source.value.expression().map(Either::Right), syntax_node)
    //             },
    //         }
    //     };
    //     let (body, source_map) =
    //         lower::lower_body(db, definition, syntax_node, file_id, parameters, name, root);

    //     (Arc::new(body), Arc::new(source_map))
    // }
}

impl BodySourceMap {
    #[must_use]
    pub fn node_expression(
        &self,
        source: InFile<&ast::Expression>,
    ) -> Option<ExpressionId> {
        self.expressions.node_expression(source)
    }

    #[must_use]
    pub fn lookup_statement(
        &self,
        source: InFile<&ast::Statement>,
    ) -> Option<StatementId> {
        let source = &source.map(AstPointer::new);
        self.statement_map.get(source).copied()
    }

    #[must_use]
    pub fn node_binding(
        &self,
        source: InFile<&ast::Name>,
    ) -> Option<BindingId> {
        let source = &source.map(AstPointer::new);
        self.binding_map.get(source).copied()
    }

    #[must_use]
    pub fn lookup_ident_expression(
        &self,
        source: InFile<&ast::IdentExpression>,
    ) -> Option<IdentExpressionId> {
        let source = &source.map(AstPointer::new);
        self.expressions.lookup_ident_expression(source)
    }

    pub fn binding_to_source(
        &self,
        binding: BindingId,
    ) -> Result<InFile<AstPointer<ast::Name>>, SyntheticSyntax> {
        self.binding_map_back
            .get(binding)
            .cloned()
            .ok_or(SyntheticSyntax)
    }

    pub fn expression_to_source(
        &self,
        expression: ExpressionId,
    ) -> Result<InFile<AstPointer<ast::Expression>>, SyntheticSyntax> {
        self.expressions.expression_to_source(expression)
    }

    pub fn statement_to_source(
        &self,
        statement: StatementId,
    ) -> Result<InFile<AstPointer<ast::Statement>>, SyntheticSyntax> {
        self.statement_map_back
            .get(statement)
            .cloned()
            .ok_or(SyntheticSyntax)
    }

    #[must_use]
    pub const fn expression_source_map(&self) -> &ExpressionSourceMap {
        &self.expressions
    }
}
