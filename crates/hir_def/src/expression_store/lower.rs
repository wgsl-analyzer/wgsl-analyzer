use base_db::{EditionedFileId, SourceDatabase};
use la_arena::Arena;
use syntax::{
    AstNode as _, ExtensionsConfig, HasAttributes as _, HasName as _, HasTemplateParameters as _,
    ast, pointer::AstPointer,
};
use triomphe::Arc;
use wgsl_types::inst::LiteralInstance;

use crate::{
    InFile,
    attributes::{self, Attribute, AttributeId, AttributeList},
    body::ExpressionBody,
    expression::{Expression, ExpressionId},
    expression_store::{
        ExpressionSourceMap, ExpressionStoreBuilder, ExpressionStoreDiagnostic,
        ExpressionStoreSource, SyntheticSyntax, literal, path::Path,
        precedence::associates_with_parent,
    },
    item_tree::Name,
    mod_path::ModPath,
    signature::{
        AssertStatementSignature, ConstantSignature, FieldData, FunctionSignature,
        OverrideSignature, ParamData, StructSignature, TypeAliasSignature, VariableSignature,
    },
    type_specifier::{IdentExpression, IdentExpressionId, TypeSpecifier, TypeSpecifierId},
};

pub struct ExprCollector<'db> {
    db: &'db dyn SourceDatabase,
    file: EditionedFileId,
    extensions: &'db ExtensionsConfig,
    store: ExpressionStoreBuilder,
}

impl ExprCollector<'_> {
    pub fn new(
        db: &dyn SourceDatabase,
        file: EditionedFileId,
        store_source: ExpressionStoreSource,
    ) -> ExprCollector<'_> {
        let extensions = file.extensions(db);

        ExprCollector {
            db,
            file,
            extensions,
            store: ExpressionStoreBuilder {
                store_source,
                ..Default::default()
            },
        }
    }

    pub fn collect_global_variable_declaration(
        mut self,
        declaration: &ast::VariableDeclaration,
    ) -> (ExpressionBody, ExpressionSourceMap) {
        let root = self.collect_expression_opt(declaration.init());
        let (store, source_map) = self.finish();
        let body = ExpressionBody { store, root };
        (body, source_map)
    }

    pub fn collect_global_constant_declaration(
        mut self,
        declaration: &ast::ConstantDeclaration,
    ) -> (ExpressionBody, ExpressionSourceMap) {
        let root = self.collect_expression_opt(declaration.init());
        let (store, source_map) = self.finish();
        let body = ExpressionBody { store, root };
        (body, source_map)
    }

    pub fn collect_global_assert_statement(
        mut self,
        declaration: &ast::AssertStatement,
    ) -> (ExpressionBody, ExpressionSourceMap) {
        let root = self.collect_expression_opt(declaration.expression());
        let (store, source_map) = self.finish();
        let body = ExpressionBody { store, root };
        (body, source_map)
    }

    pub fn collect_override_declaration(
        mut self,
        declaration: &ast::OverrideDeclaration,
    ) -> (ExpressionBody, ExpressionSourceMap) {
        let root = self.collect_expression_opt(declaration.init());
        let (store, source_map) = self.finish();
        let body = ExpressionBody { store, root };
        (body, source_map)
    }

    pub fn collect_expression(
        &mut self,
        expression: ast::Expression,
    ) -> ExpressionId {
        let syntax_pointer = AstPointer::new(&expression);
        let expression = match expression {
            ast::Expression::InfixExpression(expression) => {
                let left_side = self.collect_expression_opt(expression.left_side());
                let right_side = self.collect_expression_opt(expression.right_side());

                if let Some(self_operator) = expression.operator_kind()
                    && let Some(parent_operator) = expression
                        .syntax()
                        .parent()
                        .and_then(ast::InfixExpression::cast)
                        .and_then(|parent| parent.operator_kind())
                    && !associates_with_parent(self_operator, parent_operator)
                {
                    self.push_diagnostic(ExpressionStoreDiagnostic::PrecedenceParensRequired {
                        expression: InFile::new(self.file, syntax_pointer.clone()),
                        operation_a: self_operator,
                        operation_b: parent_operator,
                    });
                }

                expression
                    .operator_kind()
                    .map_or(Expression::Missing, |operator| {
                        Expression::BinaryOperation {
                            left_side,
                            right_side,
                            operation: operator,
                        }
                    })
            },
            ast::Expression::PrefixExpression(prefix_expression) => {
                let expression = self.collect_expression_opt(prefix_expression.expression());
                prefix_expression
                    .operator_kind()
                    .map_or(Expression::Missing, |operator| Expression::UnaryOperator {
                        expression,
                        operator,
                    })
            },
            ast::Expression::Literal(literal_node) => {
                let literal = self.collect_literal(literal_node);
                Expression::Literal(literal)
            },
            ast::Expression::ParenthesisExpression(expression) => {
                let inner = self.collect_expression_opt(expression.inner());
                // make the paren expression point to the inner expression as well
                self.store.expression_map.insert(syntax_pointer, inner);
                return inner;
            },
            ast::Expression::FieldExpression(field) => {
                let expression = self.collect_expression_opt(field.expression());
                let name = field
                    .field()
                    .map_or_else(Name::missing, |field| Name::from(field.text()));

                Expression::Field { expression, name }
            },
            ast::Expression::FunctionCall(call) => {
                let identifier = self.collect_ident_expression_opt(call.ident_expression());
                let arguments = call
                    .parameters()
                    .into_iter()
                    .flat_map(|parameters| parameters.arguments())
                    .map(|expression| self.collect_expression(expression))
                    .collect();
                Expression::Call {
                    identifier,
                    arguments,
                }
            },
            ast::Expression::IdentExpression(identifier) => {
                let ident_expression = self.collect_ident_expression(&identifier);
                Expression::Ident(ident_expression)
            },
            ast::Expression::IndexExpression(index) => {
                let left_side = self.collect_expression_opt(index.expression());
                let index = self.collect_expression_opt(index.index());
                Expression::Index { left_side, index }
            },
        };

        self.alloc_expression(expression, syntax_pointer)
    }
    pub fn collect_literal(
        &mut self,
        literal_node: ast::Literal,
    ) -> LiteralInstance {
        let (literal, error) = match literal_node.kind() {
            ast::LiteralToken::IntLiteral(literal) => literal::parse_int(literal.text()),
            ast::LiteralToken::HexIntLiteral(literal) => literal::parse_hex_int(literal.text()),
            ast::LiteralToken::FloatLiteral(literal) => literal::parse_float(literal.text()),
            ast::LiteralToken::HexFloatLiteral(literal) => literal::parse_hex_float(literal.text()),
            ast::LiteralToken::True(_) => (LiteralInstance::Bool(true), None),
            ast::LiteralToken::False(_) => (LiteralInstance::Bool(false), None),
        };
        if let Some(error) = error {
            self.push_diagnostic(ExpressionStoreDiagnostic::from_parse_literal_error(
                error,
                InFile::new(self.file, AstPointer::new(&literal_node)),
            ));
        }

        match literal {
            LiteralInstance::F16(f16) => {
                if !self.extensions.f16 {
                    self.push_diagnostic(ExpressionStoreDiagnostic::MissingF16Extension {
                        node: InFile::new(
                            self.file,
                            AstPointer::new(&ast::Expression::Literal(literal_node)),
                        ),
                    });
                }
            },
            LiteralInstance::I64(_) | LiteralInstance::U64(_) => {
                if !self.extensions.wgpu_int64 {
                    self.push_diagnostic(ExpressionStoreDiagnostic::MissingInt64Extension {
                        node: InFile::new(
                            self.file,
                            AstPointer::new(&ast::Expression::Literal(literal_node)),
                        ),
                    });
                }
            },
            LiteralInstance::F64(_) => {
                if !self.extensions.wgpu_f64 {
                    self.push_diagnostic(ExpressionStoreDiagnostic::MissingF64Extension {
                        node: InFile::new(
                            self.file,
                            AstPointer::new(&ast::Expression::Literal(literal_node)),
                        ),
                    });
                }
            },
            LiteralInstance::Bool(_)
            | LiteralInstance::AbstractInt(_)
            | LiteralInstance::AbstractFloat(_)
            | LiteralInstance::I32(_)
            | LiteralInstance::U32(_)
            | LiteralInstance::F32(_) => (),
        }

        literal
    }

    pub fn collect_type_specifier(
        &mut self,
        type_specifier: &ast::TypeSpecifier,
    ) -> TypeSpecifierId {
        let syntax_pointer = AstPointer::new(type_specifier);
        let type_specifier = TypeSpecifier {
            path: as_path_opt(type_specifier.path().as_ref()),
            template_parameters: self
                .collect_template_parameters(type_specifier.template_parameters()),
        };
        self.alloc_type_specifier(type_specifier, syntax_pointer)
    }

    pub fn collect_ident_expression(
        &mut self,
        ident_expression: &ast::IdentExpression,
    ) -> IdentExpressionId {
        let syntax_pointer = AstPointer::new(ident_expression);
        let ident_expression = IdentExpression {
            path: as_path_opt(ident_expression.path().as_ref()),
            template_parameters: self
                .collect_template_parameters(ident_expression.template_parameters()),
        };
        self.alloc_ident_expression(ident_expression, syntax_pointer)
    }

    pub fn collect_template_parameters(
        &mut self,
        template_parameters: Option<ast::TemplateList>,
    ) -> Box<[ExpressionId]> {
        if let Some(template_parameters) = template_parameters {
            template_parameters
                .parameters()
                .map(|expression| self.collect_expression(expression))
                .collect()
        } else {
            Box::new([])
        }
    }

    pub fn collect_attributes_opt(
        &mut self,
        attributes: Option<ast::AttributeList>,
    ) -> AttributeList {
        if let Some(attributes) = attributes {
            self.collect_attributes(&attributes)
        } else {
            AttributeList::default()
        }
    }

    pub fn collect_attributes(
        &mut self,
        attributes: &ast::AttributeList,
    ) -> AttributeList {
        let attributes = attributes
            .attributes()
            .map(|attribute| self.collect_attribute(&attribute))
            .collect::<Vec<_>>();
        self.alloc_attributes(attributes)
    }

    fn collect_attribute(
        &mut self,
        attribute: &ast::Attribute,
    ) -> Attribute {
        let name = attribute
            .name()
            .map_or_else(Name::missing, |attribute| Name::from(attribute.text()));

        let parameters: Box<[_]> = match attribute.kind() {
            // TODO: Hmmmm their arguments are not expressions
            ast::AttributeKind::Diagnostic
            | ast::AttributeKind::Builtin
            | ast::AttributeKind::Interpolate => Box::new([]),
            ast::AttributeKind::Align
            | ast::AttributeKind::Binding
            | ast::AttributeKind::BlendSrc
            | ast::AttributeKind::Const
            | ast::AttributeKind::Group
            | ast::AttributeKind::Id
            | ast::AttributeKind::Invariant
            | ast::AttributeKind::Location
            | ast::AttributeKind::MustUse
            | ast::AttributeKind::Size
            | ast::AttributeKind::SubgroupSize
            | ast::AttributeKind::WorkgroupSize
            | ast::AttributeKind::Entrypoint(_)
            | ast::AttributeKind::Conditional(_)
            | ast::AttributeKind::Other => {
                if let Some(arguments) = attribute.arguments() {
                    arguments
                        .arguments()
                        .map(|argument| self.collect_expression(argument))
                        .collect()
                } else {
                    Box::new([])
                }
            },
        };
        Attribute { name, parameters }
    }

    pub fn collect_function_param_list(
        &mut self,
        function_param_list: &ast::FunctionParameters,
    ) -> Arena<ParamData> {
        function_param_list
            .parameters()
            .map(|parameter| {
                let attributes = self.collect_attributes_opt(parameter.attributes());
                let name = parameter.name().map_or_else(Name::missing, Name::from);
                let r#type = self.collect_type_specifier_opt(parameter.r#type());
                ParamData {
                    attributes,
                    name,
                    r#type,
                }
            })
            .collect()
    }

    fn alloc_expression(
        &mut self,
        expression: Expression,
        source: AstPointer<ast::Expression>,
    ) -> ExpressionId {
        let id = self.make_expression(expression, Ok(source.clone()));
        self.store.expression_map.insert(source, id);
        id
    }

    fn alloc_type_specifier(
        &mut self,
        type_specifier: TypeSpecifier,
        source: AstPointer<ast::TypeSpecifier>,
    ) -> TypeSpecifierId {
        let id = self.make_type_specifier(type_specifier, Ok(source.clone()));
        self.store.type_map.insert(source, id);
        id
    }

    fn alloc_ident_expression(
        &mut self,
        ident_expression: IdentExpression,
        source: AstPointer<ast::IdentExpression>,
    ) -> IdentExpressionId {
        let id = self.make_ident_expression(ident_expression, Ok(source.clone()));
        self.store.ident_map.insert(source, id);
        id
    }

    fn alloc_attributes<II: IntoIterator<Item = Attribute>>(
        &mut self,
        attributes: II,
    ) -> AttributeList {
        AttributeList::from(self.store.attributes.alloc_many(attributes))
    }

    fn make_expression(
        &mut self,
        expression: Expression,
        source: Result<AstPointer<ast::Expression>, SyntheticSyntax>,
    ) -> ExpressionId {
        let id = self.store.exprs.alloc(expression);
        self.store.expression_map_back.insert(id, source);
        id
    }

    fn make_type_specifier(
        &mut self,
        type_specifier: TypeSpecifier,
        source: Result<AstPointer<ast::TypeSpecifier>, SyntheticSyntax>,
    ) -> TypeSpecifierId {
        let id = self.store.types.alloc(type_specifier);
        self.store.type_map_back.insert(id, source);
        id
    }

    fn make_ident_expression(
        &mut self,
        ident_expression: IdentExpression,
        source: Result<AstPointer<ast::IdentExpression>, SyntheticSyntax>,
    ) -> IdentExpressionId {
        let id = self.store.idents.alloc(ident_expression);
        self.store.ident_map_back.insert(id, source);
        id
    }

    fn missing_expression(&mut self) -> ExpressionId {
        self.make_expression(Expression::Missing, Err(SyntheticSyntax))
    }

    fn missing_type_specifier(&mut self) -> TypeSpecifierId {
        self.make_type_specifier(
            TypeSpecifier {
                path: Path::missing(),
                template_parameters: Box::new([]),
            },
            Err(SyntheticSyntax),
        )
    }

    fn missing_ident_expression(&mut self) -> IdentExpressionId {
        self.make_ident_expression(
            IdentExpression {
                path: Path::missing(),
                template_parameters: Box::new([]),
            },
            Err(SyntheticSyntax),
        )
    }

    fn push_diagnostic(
        &mut self,
        diagnostic: ExpressionStoreDiagnostic,
    ) {
        self.store.diagnostics.push(diagnostic);
    }

    pub fn collect_expression_opt(
        &mut self,
        expression: Option<ast::Expression>,
    ) -> ExpressionId {
        match expression {
            Some(expression) => self.collect_expression(expression),
            None => self.missing_expression(),
        }
    }

    pub fn collect_type_specifier_opt(
        &mut self,
        type_specifier: Option<ast::TypeSpecifier>,
    ) -> TypeSpecifierId {
        match type_specifier {
            Some(type_specifier) => self.collect_type_specifier(&type_specifier),
            None => self.missing_type_specifier(),
        }
    }

    pub fn collect_ident_expression_opt(
        &mut self,
        ident_expression: Option<ast::IdentExpression>,
    ) -> IdentExpressionId {
        match ident_expression {
            Some(ident_expression) => self.collect_ident_expression(&ident_expression),
            None => self.missing_ident_expression(),
        }
    }

    #[must_use]
    pub fn finish(self) -> (super::ExpressionStore, ExpressionSourceMap) {
        self.store.finish()
    }
}

pub(crate) fn lower_function(
    db: &dyn SourceDatabase,
    function: &InFile<ast::FunctionDeclaration>,
) -> (FunctionSignature, ExpressionSourceMap) {
    let name = as_name_opt(function.value.name());

    let mut collector = ExprCollector::new(db, function.file_id, ExpressionStoreSource::Signature);
    let attributes = collector.collect_attributes_opt(function.value.attributes());
    let parameters = function
        .value
        .parameter_list()
        .map_or_else(Arena::new, |parameters| {
            collector.collect_function_param_list(&parameters)
        });
    let return_type = function.value.return_type().and_then(|return_type| {
        let attributes = collector.collect_attributes_opt(return_type.attributes());
        let r#type = collector.collect_type_specifier(&return_type.r#type()?);
        Some((attributes, r#type))
    });

    let (store, source_map) = collector.finish();
    let specifier = FunctionSignature {
        attributes,
        name,
        store: Arc::new(store),
        parameters,
        return_type,
    };
    (specifier, source_map)
}

pub(crate) fn lower_struct(
    db: &dyn SourceDatabase,
    struct_declaration: &InFile<ast::StructDeclaration>,
) -> (StructSignature, ExpressionSourceMap) {
    let name = as_name_opt(struct_declaration.value.name());

    let mut collector = ExprCollector::new(
        db,
        struct_declaration.file_id,
        ExpressionStoreSource::Signature,
    );
    let attributes = collector.collect_attributes_opt(struct_declaration.value.attributes());
    let mut fields = Arena::new();
    if let Some(body) = struct_declaration.value.body() {
        fields.alloc_many(body.fields().map(|field| FieldData {
            attributes: collector.collect_attributes_opt(field.attributes()),
            name: as_name_opt(field.name()),
            r#type: collector.collect_type_specifier_opt(field.r#type()),
        }));
    }

    let (store, source_map) = collector.finish();
    let specifier = StructSignature {
        attributes,
        name,
        store: Arc::new(store),
        fields,
    };
    (specifier, source_map)
}

pub(crate) fn lower_type_alias(
    db: &dyn SourceDatabase,
    type_alias: &InFile<ast::TypeAliasDeclaration>,
) -> (TypeAliasSignature, ExpressionSourceMap) {
    let name = as_name_opt(type_alias.value.name());

    let mut collector =
        ExprCollector::new(db, type_alias.file_id, ExpressionStoreSource::Signature);
    let r#type = collector.collect_type_specifier_opt(type_alias.value.type_declaration());

    let (store, source_map) = collector.finish();
    let specifier = TypeAliasSignature {
        name,
        store: Arc::new(store),
        r#type,
    };
    (specifier, source_map)
}

pub(crate) fn lower_variable(
    db: &dyn SourceDatabase,
    global_variable: &InFile<ast::VariableDeclaration>,
) -> (VariableSignature, ExpressionSourceMap) {
    let name = as_name_opt(global_variable.value.name());

    let mut collector = ExprCollector::new(
        db,
        global_variable.file_id,
        ExpressionStoreSource::Signature,
    );
    let attributes = collector.collect_attributes_opt(global_variable.value.attributes());
    let r#type = global_variable
        .value
        .r#type()
        .map(|r#type| collector.collect_type_specifier(&r#type));

    let template_parameters =
        if let Some(template_parameters) = global_variable.value.template_parameters() {
            template_parameters
                .parameters()
                .map(|expression| collector.collect_expression(expression))
                .collect()
        } else {
            Vec::new()
        };

    let (store, source_map) = collector.finish();
    let specifier = VariableSignature {
        attributes,
        name,
        store: Arc::new(store),
        r#type,
        template_parameters,
    };
    (specifier, source_map)
}

pub(crate) fn lower_constant(
    db: &dyn SourceDatabase,
    global_constant: &InFile<ast::ConstantDeclaration>,
) -> (ConstantSignature, ExpressionSourceMap) {
    let name = as_name_opt(global_constant.value.name());

    let mut collector = ExprCollector::new(
        db,
        global_constant.file_id,
        ExpressionStoreSource::Signature,
    );
    let r#type = global_constant
        .value
        .r#type()
        .map(|r#type| collector.collect_type_specifier(&r#type));

    let (store, source_map) = collector.finish();
    let specifier = ConstantSignature {
        name,
        store: Arc::new(store),
        r#type,
    };
    (specifier, source_map)
}

pub(crate) fn lower_global_assert_statement(
    db: &dyn SourceDatabase,
    global_assert_statement: &InFile<ast::AssertStatement>,
) -> (AssertStatementSignature, ExpressionSourceMap) {
    let collector = ExprCollector::new(
        db,
        global_assert_statement.file_id,
        ExpressionStoreSource::Signature,
    );

    let (store, source_map) = collector.finish();
    let specifier = AssertStatementSignature {
        store: Arc::new(store),
    };
    (specifier, source_map)
}

pub(crate) fn lower_override(
    db: &dyn SourceDatabase,
    global_override: &InFile<ast::OverrideDeclaration>,
) -> (OverrideSignature, ExpressionSourceMap) {
    let name = as_name_opt(global_override.value.name());

    let mut collector = ExprCollector::new(
        db,
        global_override.file_id,
        ExpressionStoreSource::Signature,
    );
    let attributes = collector.collect_attributes_opt(global_override.value.attributes());
    let r#type = global_override
        .value
        .r#type()
        .map(|r#type| collector.collect_type_specifier(&r#type));

    let (store, source_map) = collector.finish();
    let specifier = OverrideSignature {
        attributes,
        name,
        store: Arc::new(store),
        r#type,
    };
    (specifier, source_map)
}

fn as_name_opt<Namelike>(name: Option<Namelike>) -> Name
where
    Name: From<Namelike>,
{
    name.map_or_else(Name::missing, Name::from)
}

fn as_path_opt(path: Option<&ast::Path>) -> Path {
    path.map(ModPath::from_src).map_or_else(Path::missing, Path)
}
