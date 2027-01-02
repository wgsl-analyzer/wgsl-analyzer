use base_db::{EditionedFileId, SourceDatabase};
use either::Either;
use la_arena::Arena;
use syntax::{
    HasAttributes as _, HasName as _, HasTemplateParameters as _, ast, pointer::AstPointer,
};

use super::{Binding, BindingId, Body, BodySourceMap};
use crate::{
    InFile,
    attributes::AttributeList,
    expression::{ExpressionId, Statement, StatementId, SwitchCaseSelector},
    expression_store::{ExpressionStoreSource, lower::ExprCollector},
    item_tree::Name,
};

// pub(super) fn lower_body(
//     db: &dyn SourceDatabase,
//     definition: DefinitionWithBodyId,
//     syntax_node: SyntaxNodePointer,
//     file_id: EditionedFileId,
//     param_list: Option<ast::FunctionParameters>,
//     name: Option<ast::Name>,
//     root: Option<Either<ast::CompoundStatement, ast::Expression>>,
// ) -> (Body, BodySourceMap) {
//     let mut collector = Collector::new(db, file_id);
//     let mut parameters = Vec::new();
//     if let Some(param_list) = param_list {
//         for parameter in param_list.parameters() {
//             let binding_id = collector.collect_name_opt(parameter.name());
//             parameters.push(binding_id);
//         }
//     }
//     let root = match root {
//         Some(Either::Left(compound_statement)) => {
//             let allocated = collector.collect_compound_statement(&compound_statement);
//             Some(Either::Left(allocated))
//         },
//         Some(Either::Right(expression)) => {
//             let allocated = collector.collect_expression(expression);
//             Some(Either::Right(allocated))
//         },
//         None => None,
//     };
//     collector.root = root;
//     collector.main_binding = name.map(|name| collector.collect_name(name));
//     let owner = definition;
//     let current_file_id = file_id;
//     validate_required_body(
//         db,
//         owner,
//         current_file_id,
//         syntax_node,
//         root,
//         &mut collector,
//     );

//     let (store, source_map) = collector.expressions.finish();
//     collector.store = store;
//     collector.source_map.expressions = source_map;
//     (collector.body, collector.source_map)
// }

// fn validate_required_body(
//     _db: &(dyn SourceDatabase + 'static),
//     owner: DefinitionWithBodyId,
//     current_file_id: EditionedFileId,
//     syntax_node: SyntaxNodePointer,
//     root: Option<Either<StatementId, ExpressionId>>,
//     collector: &mut Collector<'_>,
// ) {
//     if root.is_some() {
//         return;
//     }
//     let diagnostic_kind = match owner {
//         // FIXME: add diagnostic for missing body
//         DefinitionWithBodyId::Function(_function_id) => None,
//         DefinitionWithBodyId::GlobalConstant(_) => Some(MissingBodyItemKind::Constant),
//         DefinitionWithBodyId::GlobalAssertStatement(_) => Some(MissingBodyItemKind::Assert),
//         // disallowed except for private address space
//         DefinitionWithBodyId::GlobalVariable(_variable) => None,
//         DefinitionWithBodyId::Override(_) => None,
//     };
//     if let Some(kind) = diagnostic_kind {
//         let node = InFile::new(current_file_id, syntax_node);
//         collector
//             .expressions
//             .store
//             .diagnostics
//             .push(ExpressionStoreDiagnostic::MissingBody { node, kind });
//     }
// }

pub(super) fn lower_function_body(
    db: &dyn SourceDatabase,
    file_id: EditionedFileId,
    param_list: Option<ast::FunctionParameters>,
    body: Option<ast::CompoundStatement>,
) -> (Body, BodySourceMap) {
    Collector::new(db, file_id).collect_function(param_list, body)
}

pub(super) fn lower_global_variable_declaration(
    db: &dyn SourceDatabase,
    file_id: EditionedFileId,
    declaration: &ast::VariableDeclaration,
) -> (Body, BodySourceMap) {
    Collector::new(db, file_id).collect_global_variable_declaration(declaration)
}

pub(super) fn lower_global_constant_declaration(
    db: &dyn SourceDatabase,
    file_id: EditionedFileId,
    declaration: &ast::ConstantDeclaration,
) -> (Body, BodySourceMap) {
    Collector::new(db, file_id).collect_global_constant_declaration(declaration)
}

pub(super) fn lower_global_assert_statement(
    db: &dyn SourceDatabase,
    file_id: EditionedFileId,
    declaration: &ast::AssertStatement,
) -> (Body, BodySourceMap) {
    Collector::new(db, file_id).collect_global_assert_statement(declaration)
}

pub(super) fn lower_override_declaration(
    db: &dyn SourceDatabase,
    file_id: EditionedFileId,
    declaration: &ast::OverrideDeclaration,
) -> (Body, BodySourceMap) {
    Collector::new(db, file_id).collect_override_declaration(declaration)
}

struct Collector<'db> {
    expressions: ExprCollector<'db>,
    #[expect(unused, reason = "TODO")]
    db: &'db dyn SourceDatabase,
    statements: Arena<Statement>,
    bindings: Arena<Binding>,
    source_map: BodySourceMap,
}

impl Collector<'_> {
    pub(crate) fn new(
        db: &dyn SourceDatabase,
        file_id: EditionedFileId,
    ) -> Collector<'_> {
        Collector {
            expressions: ExprCollector::new(db, file_id, ExpressionStoreSource::Body),
            db,
            statements: Arena::default(),
            bindings: Arena::default(),
            source_map: BodySourceMap::default(),
        }
    }

    fn collect_function(
        mut self,
        param_list: Option<ast::FunctionParameters>,
        body: Option<ast::CompoundStatement>,
    ) -> (Body, BodySourceMap) {
        let mut parameters = Vec::new();
        if let Some(param_list) = param_list {
            for parameter in param_list.parameters() {
                let binding_id = self.collect_name_opt(parameter.name());
                parameters.push(binding_id);
            }
        }
        let root = Either::Left(self.collect_compound_statement_opt(body));

        self.finish(parameters, root)
    }

    // TODO: diagnostics in all collector methods
    fn collect_global_variable_declaration(
        mut self,
        declaration: &ast::VariableDeclaration,
    ) -> (Body, BodySourceMap) {
        let root = Either::Right(self.collect_expression_opt(declaration.init()));
        self.finish(Vec::new(), root)
    }

    fn collect_global_constant_declaration(
        mut self,
        declaration: &ast::ConstantDeclaration,
    ) -> (Body, BodySourceMap) {
        let root = Either::Right(self.collect_expression_opt(declaration.init()));
        self.finish(Vec::new(), root)
    }

    fn collect_global_assert_statement(
        mut self,
        declaration: &ast::AssertStatement,
    ) -> (Body, BodySourceMap) {
        let root = Either::Right(self.collect_expression_opt(declaration.expression()));
        self.finish(Vec::new(), root)
    }

    fn collect_override_declaration(
        mut self,
        declaration: &ast::OverrideDeclaration,
    ) -> (Body, BodySourceMap) {
        let root = Either::Right(self.collect_expression_opt(declaration.init()));
        self.finish(Vec::new(), root)
    }

    fn finish(
        mut self,
        parameters: Vec<BindingId>,
        root: Either<StatementId, ExpressionId>,
    ) -> (Body, BodySourceMap) {
        let (store, expression_source_map) = self.expressions.finish();
        self.source_map.expressions = expression_source_map;
        let body = Body {
            store,
            statements: self.statements,
            bindings: self.bindings,
            parameters,
            root,
        };
        (body, self.source_map)
    }

    fn collect_name(
        &mut self,
        binding: ast::Name,
    ) -> BindingId {
        let source = AstPointer::new(&binding);
        let name = Name::from(binding);
        self.allocate_name(Binding { name }, source)
    }

    pub(crate) fn collect_name_opt(
        &mut self,
        binding: Option<ast::Name>,
    ) -> BindingId {
        match binding {
            Some(binding) => self.collect_name(binding),
            None => self.missing_binding(),
        }
    }

    fn collect_compound_statement_opt(
        &mut self,
        compound_statement: Option<ast::CompoundStatement>,
    ) -> StatementId {
        match compound_statement {
            Some(statement) => self.collect_compound_statement(&statement),
            None => self.missing_statement(),
        }
    }

    pub(crate) fn collect_compound_statement(
        &mut self,
        compound_statement: &ast::CompoundStatement,
    ) -> StatementId {
        let attributes = self.collect_attributes_opt(compound_statement.attributes());
        let statements = compound_statement
            .statements()
            .filter_map(|statement| self.collect_statement(&statement))
            .collect();
        self.statements.alloc(Statement::Compound {
            attributes,
            statements,
        })
    }

    pub(crate) fn collect_conditional_compound_statement(
        &mut self,
        compound_statement: &ast::CompoundStatement,
    ) -> StatementId {
        let statements = compound_statement
            .statements()
            .filter_map(|statement| self.collect_statement(&statement))
            .collect();
        self.statements
            .alloc(Statement::ConditionalCompound { statements })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "match with many cases. maybe split arms into functions later."
    )]
    pub(crate) fn collect_statement(
        &mut self,
        statement: &ast::Statement,
    ) -> Option<StatementId> {
        let hir_statement = match statement {
            ast::Statement::VariableDeclaration(declaration_statement) => {
                let binding_id = self.collect_name_opt(declaration_statement.name());
                let initializer = declaration_statement
                    .init()
                    .map(|expression| self.collect_expression(expression));
                let type_ref = declaration_statement
                    .r#type()
                    .map(|type_specifier| self.expressions.collect_type_specifier(&type_specifier));

                let template_parameters: Box<[_]> = if let Some(template_parameters) =
                    declaration_statement.template_parameters()
                {
                    template_parameters
                        .parameters()
                        .map(|expression| self.collect_expression(expression))
                        .collect()
                } else {
                    Box::new([])
                };

                Statement::Variable {
                    binding_id,
                    type_ref,
                    initializer,
                    template_parameters,
                }
            },
            ast::Statement::ConstantDeclaration(declaration_statement) => {
                let binding_id = self.collect_name_opt(declaration_statement.name());
                let initializer = self.collect_expression_opt(declaration_statement.init());
                let type_ref = declaration_statement
                    .r#type()
                    .map(|type_specifier| self.expressions.collect_type_specifier(&type_specifier));

                Statement::Const {
                    binding_id,
                    type_ref,
                    initializer,
                }
            },

            ast::Statement::LetDeclaration(declaration_statement) => {
                let binding_id = self.collect_name_opt(declaration_statement.name());
                let initializer = declaration_statement
                    .init()
                    .map(|expression| self.collect_expression(expression));
                let type_ref = declaration_statement
                    .r#type()
                    .map(|type_specifier| self.expressions.collect_type_specifier(&type_specifier));

                Statement::Let {
                    binding_id,
                    type_ref,
                    initializer,
                }
            },
            ast::Statement::CompoundStatement(compound_statement) => {
                if let Some(attributes) = statement.attributes()
                    && attributes
                        .attributes()
                        .any(|attribute| attribute.is_conditional_compilation())
                {
                    return Some(self.collect_conditional_compound_statement(compound_statement));
                }
                return Some(self.collect_compound_statement(compound_statement));
            },
            ast::Statement::ReturnStatement(ret_statement) => {
                let expression = ret_statement
                    .expression()
                    .map(|expression| self.collect_expression(expression));
                Statement::Return { expression }
            },
            ast::Statement::AssignmentStatement(assignment) => {
                let left_side = self.collect_expression_opt(assignment.left_side());
                let right_side = self.collect_expression_opt(assignment.right_side());
                Statement::Assignment {
                    left_side,
                    right_side,
                }
            },
            ast::Statement::CompoundAssignmentStatement(assignment) => {
                let left_side = self.collect_expression_opt(assignment.left_side());
                let right_side = self.collect_expression_opt(assignment.right_side());
                let operator = assignment.operator()?;
                Statement::CompoundAssignment {
                    left_side,
                    right_side,
                    operator,
                }
            },
            ast::Statement::PhonyAssignmentStatement(assignment) => {
                let right_side = self.collect_expression_opt(assignment.right_side());
                Statement::PhonyAssignment { right_side }
            },
            ast::Statement::IncrementDecrementStatement(statement) => {
                let expression = self.collect_expression_opt(statement.expression());
                let operator = statement.increment_decrement()?;
                Statement::IncrDecr {
                    expression,
                    operator,
                }
            },
            ast::Statement::IfStatement(if_statement) => {
                let attributes = self.collect_attributes_opt(if_statement.attributes());
                let condition = self.collect_expression_opt(
                    if_statement
                        .if_block()
                        .and_then(|if_clause| if_clause.condition()),
                );
                let then_block = self.collect_compound_statement_opt(
                    if_statement
                        .if_block()
                        .and_then(|if_clause| if_clause.block()),
                );

                // Each block references the next one. So we need to go over them in reverse order.
                let else_if_statements = if_statement
                    .else_if_blocks()
                    .map(|else_if_block| {
                        let condition = self.collect_expression_opt(else_if_block.condition());
                        let then_block = self.collect_compound_statement_opt(else_if_block.block());
                        (condition, then_block)
                    })
                    .collect::<Vec<_>>();

                let else_block = if_statement
                    .else_block()
                    .map(|block| self.collect_compound_statement_opt(block.block()));

                let last_statement = else_if_statements.into_iter().rev().fold(
                    else_block,
                    |last_statement, (condition, then_block)| {
                        let hir_statement = Statement::If {
                            attributes: AttributeList::default(),
                            condition,
                            then_block,
                            else_block: last_statement,
                        };
                        Some(self.allocate_statement(hir_statement, AstPointer::new(statement)))
                    },
                );

                Statement::If {
                    attributes,
                    condition,
                    then_block,
                    else_block: last_statement,
                }
            },
            ast::Statement::SwitchStatement(statement) => {
                let attributes = self.collect_attributes_opt(statement.attributes());
                let expression = self.collect_expression_opt(statement.expression());

                let case_blocks: Box<[_]> = match statement.block() {
                    Some(block) => block
                        .cases()
                        .map(|case| {
                            let selectors: Box<[_]> = match case.selectors() {
                                Some(selectors) => selectors
                                    .exprs()
                                    .map(|expression| match expression {
                                        ast::SwitchCaseSelector::Expression(expression) => {
                                            SwitchCaseSelector::Expression(
                                                self.collect_expression(expression),
                                            )
                                        },
                                        ast::SwitchCaseSelector::SwitchDefaultSelector(_) => {
                                            SwitchCaseSelector::Default
                                        },
                                    })
                                    .collect(),
                                None => Box::new([]),
                            };
                            let block = self.collect_compound_statement_opt(case.block());
                            (selectors, block)
                        })
                        .collect(),
                    None => Box::new([]),
                };

                Statement::Switch {
                    attributes,
                    expression,
                    case_blocks,
                }
            },
            ast::Statement::ForStatement(for_statement) => {
                let attributes = self.collect_attributes_opt(for_statement.attributes());
                let initializer = for_statement
                    .initializer()
                    .and_then(|initializer| self.collect_statement(&initializer));
                let condition = for_statement
                    .condition()
                    .map(|init| self.collect_expression(init));
                let continuing_part = for_statement
                    .continuing_part()
                    .and_then(|initializer| self.collect_statement(&initializer));

                let block = self.collect_compound_statement_opt(for_statement.block());

                Statement::For {
                    attributes,
                    initializer,
                    condition,
                    continuing_part,
                    block,
                }
            },
            ast::Statement::WhileStatement(while_statement) => {
                let attributes = self.collect_attributes_opt(while_statement.attributes());
                let condition = self.collect_expression_opt(while_statement.condition());
                let block = self.collect_compound_statement_opt(while_statement.block());
                Statement::While {
                    attributes,
                    condition,
                    block,
                }
            },
            ast::Statement::AssertStatement(assert_statement) => Statement::Assert {
                expression: self.collect_expression_opt(assert_statement.expression()),
            },
            ast::Statement::DiscardStatement(_) => Statement::Discard,
            ast::Statement::BreakStatement(_) => Statement::Break,
            ast::Statement::ContinueStatement(_) => Statement::Continue,
            ast::Statement::ContinuingStatement(continuing) => Statement::Continuing {
                block: self.collect_compound_statement_opt(continuing.block()),
            },
            ast::Statement::BreakIfStatement(break_if_statement) => {
                let condition = self.collect_expression_opt(break_if_statement.condition());
                Statement::BreakIf { condition }
            },
            ast::Statement::FunctionCallStatement(function_call) => {
                let expression = self.collect_expression_opt(function_call.expression());
                Statement::FunctionCall { expression }
            },
            ast::Statement::LoopStatement(statement) => {
                let attributes = self.collect_attributes_opt(statement.attributes());
                let body = self.collect_compound_statement_opt(statement.block());
                Statement::Loop {
                    attributes,
                    block: body,
                }
            },
        };

        let id = self.allocate_statement(hir_statement, AstPointer::new(statement));
        Some(id)
    }

    pub(crate) fn collect_expression(
        &mut self,
        expression: ast::Expression,
    ) -> ExpressionId {
        self.expressions.collect_expression(expression)
    }

    fn collect_expression_opt(
        &mut self,
        expression: Option<ast::Expression>,
    ) -> ExpressionId {
        self.expressions.collect_expression_opt(expression)
    }

    fn collect_attributes_opt(
        &mut self,
        attributes: Option<ast::AttributeList>,
    ) -> AttributeList {
        self.expressions.collect_attributes_opt(attributes)
    }

    fn allocate_statement(
        &mut self,
        statement: Statement,
        syntax_pointer: AstPointer<ast::Statement>,
    ) -> StatementId {
        let source = InFile::new(self.expressions.file_id, syntax_pointer);
        let id = self.make_statement(statement, source.clone());
        self.source_map.statement_map.insert(source, id);
        id
    }

    fn make_statement(
        &mut self,
        statement: Statement,
        source: InFile<AstPointer<ast::Statement>>,
    ) -> StatementId {
        let id = self.statements.alloc(statement);
        self.source_map.statement_map_back.insert(id, source);
        id
    }

    fn allocate_name(
        &mut self,
        binding: Binding,
        syntax_pointer: AstPointer<ast::Name>,
    ) -> BindingId {
        let source = InFile::new(self.expressions.file_id, syntax_pointer);
        let id = self.bindings.alloc(binding);
        self.source_map.binding_map_back.insert(id, source.clone());
        self.source_map.binding_map.insert(source, id);
        id
    }

    fn missing_binding(&mut self) -> BindingId {
        self.bindings.alloc(Binding {
            name: Name::missing(),
        })
    }

    fn missing_statement(&mut self) -> StatementId {
        self.statements.alloc(Statement::Missing)
    }
}
