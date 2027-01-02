use std::range::RangeInclusive;

use base_db::{EditionedFileId, FileRange, Lookup as _, TextRange};
use either::Either;
use hir_def::{
    FileAstId, HasSource as _, InFile,
    body::BodySourceMap,
    db::ModuleDefinitionId,
    expression::{BinaryOperation, ExpressionId, StatementId},
    expression_store::{ExpressionSourceMap, ExpressionStoreDiagnostic},
    item_tree::Name,
    name_resolution::{DefDiagnostic, DefDiagnosticKind},
    type_specifier::{IdentExpressionId, IdentOrTypeId, TypeSpecifierId},
};
use hir_ty::{
    db::HirDatabase, diagnostics::InferenceDiagnostic, infer::TypeExpectation, lower::LoweredKind,
    ty::Type,
};
use syntax::{EnableExtension, ast, pointer::AstPointer};

pub enum AnyDiagnostic {
    ParseError {
        message: String,
        range: TextRange,
        file_id: EditionedFileId,
    },

    // Module system errors
    UnnamedImport {
        import: InFile<AstPointer<ast::ImportStatement>>,
    },
    UnresolvedPackage {
        import: InFile<AstPointer<ast::ImportStatement>>,
        name: Name,
    },
    UnresolvedImport {
        import: InFile<AstPointer<ast::ImportStatement>>,
        name: Name,
    },
    TooManySupers {
        import: InFile<AstPointer<ast::ImportStatement>>,
    },
    DetachedFile {
        import: InFile<AstPointer<ast::ImportStatement>>,
    },
    NameConflict {
        item: InFile<AstPointer<ast::Item>>,
        name: Name,
    },

    // TODO: This duplicates the module system errors above
    ResolutionDiagnostic {
        expression: InFile<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>>,
        diagnostic: hir_def::resolver::ResolutionDiagnostic,
    },

    // Type checking errors
    AssignmentNotAReference {
        left_side: InFile<AstPointer<ast::Expression>>,
        actual: Type,
    },
    AssignmentNotWritable {
        left_side: InFile<AstPointer<ast::Expression>>,
    },
    TypeMismatch {
        expression: InFile<AstPointer<ast::Expression>>,
        expected: TypeExpectation,
        actual: Type,
    },
    TypeSpecifierMismatch {
        expression: InFile<AstPointer<ast::TypeSpecifier>>,
        expected: TypeExpectation,
        actual: Type,
    },
    GlobalVariableTypeMismatch {
        variable: InFile<AstPointer<ast::VariableDeclaration>>,
        expected: TypeExpectation,
        actual: Type,
    },
    NoSuchField {
        expression: InFile<AstPointer<ast::Expression>>,
        name: Name,
        r#type: Type,
    },
    ArrayAccessInvalidType {
        expression: InFile<AstPointer<ast::Expression>>,
        r#type: Type,
    },
    FunctionCallArgCountMismatch {
        expression: InFile<AstPointer<ast::IdentExpression>>,
        n_expected: usize,
        n_actual: usize,
    },
    FunctionCallMissing {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    FunctionHasNoReturnValue {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    PrecedenceParensRequired {
        expression: InFile<AstPointer<ast::Expression>>,
        operation_a: BinaryOperation,
        operation_b: BinaryOperation,
    },
    NagaValidationError {
        file_id: EditionedFileId,
        range: TextRange,
        message: String,
        related: Vec<(String, FileRange)>,
    },
    TintValidationError {
        file_id: EditionedFileId,
        range: TextRange,
        message: String,
        severity: Severity,
    },
    NoConstructor {
        expression: InFile<AstPointer<ast::IdentExpression>>,
        r#type: Type,
        parameters: Vec<Type>,
    },
    NoOverload {
        expression: InFile<AstPointer<ast::IdentExpression>>,
        parameters: Vec<Type>,
        name: Name,
    },
    CyclicItem {
        item: InFile<AstPointer<ast::Item>>,
    },
    TemplateMismatch {
        expression: InFile<AstPointer<ast::Expression>>,
        expected: hir_ty::infer::TypeOrValueExpectation,
        actual: String,
    },
    TemplateCountMismatch {
        expression: InFile<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>>,
        expected: RangeInclusive<usize>,
        actual: usize,
    },
    UnexpectedTemplateArgument {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    WgslError {
        expression: InFile<AstPointer<ast::Expression>>,
        message: String,
    },
    WgslErrorForFunction {
        expression: InFile<AstPointer<ast::IdentExpression>>,
        message: String,
    },
    InvalidIdentifier {
        file_id: EditionedFileId,
        name: Name,
        range: TextRange,
    },
    ExpectedLoweredKind {
        // TODO: Consider unify-ing ast::IdentExpression and ast::TypeSpecifier.
        // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1722
        expression: InFile<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>>,
        expected: LoweredKind,
        actual: LoweredKind,
    },
    UnexpectedReturnValue {
        expression: InFile<AstPointer<ast::Expression>>,
        actual: Type,
    },
    InvalidAddressOf {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    UnexpectedRuntimeInitializer {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    InvalidLiteralOverflow {
        literal: InFile<AstPointer<ast::Literal>>,
    },
    InvalidInexactLiteral {
        literal: InFile<AstPointer<ast::Literal>>,
    },
    MissingEnableExtension {
        expression: InFile<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>>,
        enable_extension: EnableExtension,
    },
    MissingEnableExtensionForExpression {
        expression: InFile<AstPointer<ast::Expression>>,
        enable_extension: EnableExtension,
    },
    MissingInitializer {
        statement: InFile<AstPointer<ast::Statement>>,
    },
    NotAConstantExpression {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    NotAnOverrideExpression {
        expression: InFile<AstPointer<ast::Expression>>,
    },
    MissingBody {
        node: InFile<syntax::pointer::SyntaxNodePointer>,
        kind: hir_def::expression_store::MissingBodyItemKind,
    },
}

#[derive(Clone, Copy)]
pub enum Severity {
    Error,
    Warning,
    Information,
    Hint,
}

impl AnyDiagnostic {
    #[must_use]
    #[rustfmt::skip]
    pub const fn file_id(&self) -> EditionedFileId {
        match self {
            Self::AssignmentNotAReference { left_side, actual: _  }
            | Self::AssignmentNotWritable { left_side  } => {
                left_side.file_id
            },
            Self::CyclicItem { item: declaration } => declaration.file_id,

            Self::TypeMismatch { expression, expected: _, actual: _  }
            | Self::NoSuchField { expression, name: _, r#type: _  }
            | Self::ArrayAccessInvalidType { expression, r#type: _  }
            | Self::FunctionCallMissing { expression }
            | Self::NotAConstantExpression { expression }
            | Self::NotAnOverrideExpression { expression }
            | Self::FunctionHasNoReturnValue { expression }
            | Self::PrecedenceParensRequired { expression, operation_a: _, operation_b: _ }
            | Self::UnexpectedTemplateArgument { expression }
            | Self::TemplateMismatch { expression, expected:_, actual:_ }
            | Self::WgslError { expression, message: _ }
            | Self::UnexpectedReturnValue { expression, actual: _ }
            | Self::InvalidAddressOf { expression }
            | Self::MissingEnableExtensionForExpression { expression, enable_extension: _ }
            | Self::UnexpectedRuntimeInitializer { expression } => {
                expression.file_id
            },

             Self::FunctionCallArgCountMismatch { expression, n_expected: _, n_actual: _  }
            | Self::NoConstructor { expression, r#type: _, parameters: _  }
            | Self::NoOverload { expression, name: _, parameters: _ }
            | Self::WgslErrorForFunction { expression, message: _ } => {
                expression.file_id
            },

            Self::TypeSpecifierMismatch { expression, expected: _, actual: _  } => {
                expression.file_id
            },

            Self::GlobalVariableTypeMismatch { variable, expected: _, actual: _  } => {
                variable.file_id
            },

            Self::TemplateCountMismatch { expression, expected: _, actual: _  }
            | Self::ExpectedLoweredKind { expression, expected: _, actual: _  }
            | Self::ResolutionDiagnostic { expression, diagnostic: _}
            | Self::MissingEnableExtension { expression, enable_extension: _ } => {
                expression.file_id
            },

            Self::InvalidLiteralOverflow { literal }
            | Self::InvalidInexactLiteral { literal } => {
                literal.file_id
            },

            Self::NagaValidationError { file_id, range: _, message: _, related: _  }
            | Self::TintValidationError { file_id, range: _, message: _, severity: _  }
            | Self::ParseError { file_id, message: _, range: _ }
            | Self::InvalidIdentifier { file_id, name: _, range: _ } => {
                *file_id
            },

            Self::UnnamedImport { import }
            | Self::UnresolvedPackage { import, name: _ }
            | Self::UnresolvedImport { import, name:_ }
            | Self::TooManySupers { import }
            | Self::DetachedFile { import } => {
                import.file_id
            },

            Self::NameConflict { item, name: _ } => {
                item.file_id
            },
            Self::MissingInitializer { statement } => statement.file_id,
            Self::MissingBody { kind: _, node } => node.file_id,
            }
    }

    /// # Panics
    ///
    /// Panics if it feels like it.
    pub fn inference_diagnostic<'db>(
        db: &'db dyn HirDatabase,
        // infer_diagnostic: &InferenceDiagnostic,
        inference_diagnostic: &'db InferenceDiagnostic,
        source_map: &ExpressionSourceMap,
        body_source_map: Option<&BodySourceMap>,
    ) -> Option<Self> {
        let ident_expression_syntax =
            |ident_expression| Self::ident_expression_syntax(ident_expression, source_map);
        let expression_syntax = |expression| Self::expression_syntax(expression, source_map);
        let type_ref_syntax = |type_ref| Self::type_ref_syntax(type_ref, source_map);
        let statement_syntax =
            |statement| Self::statement_syntax(statement, body_source_map.unwrap());
        let ident_or_type_syntax = |expression| Self::ident_or_type_syntax(expression, source_map);

        Some(match inference_diagnostic {
            InferenceDiagnostic::AssignmentNotAReference { left_side, actual } => {
                Self::AssignmentNotAReference {
                    left_side: expression_syntax(*left_side)?,
                    actual: *actual,
                }
            },
            InferenceDiagnostic::AssignmentNotWritable { left_side } => {
                Self::AssignmentNotWritable {
                    left_side: expression_syntax(*left_side)?,
                }
            },
            InferenceDiagnostic::TypeMismatch {
                expression,
                expected,
                actual,
            } => Self::TypeMismatch {
                expression: expression_syntax(*expression)?,
                expected: *expected,
                actual: *actual,
            },
            InferenceDiagnostic::TypeSpecifierMismatch {
                expression,
                expected,
                actual,
            } => Self::TypeSpecifierMismatch {
                expression: type_ref_syntax(*expression)?,
                expected: *expected,
                actual: *actual,
            },
            InferenceDiagnostic::GlobalVariableTypeMismatch {
                variable,
                expected,
                actual,
            } => {
                let source = variable
                    .lookup(db)
                    .source(db)
                    .map(|declaration| AstPointer::new(&declaration));
                Self::GlobalVariableTypeMismatch {
                    variable: source,
                    expected: *expected,
                    actual: *actual,
                }
            },
            InferenceDiagnostic::TemplateMismatch {
                expression,
                expected,
                actual,
            } => Self::TemplateMismatch {
                expression: expression_syntax(*expression)?,
                expected: *expected,
                actual: actual.clone(),
            },
            InferenceDiagnostic::TemplateCountMismatch {
                expression,
                expected,
                actual,
            } => Self::TemplateCountMismatch {
                expression: ident_or_type_syntax(*expression)?,
                expected: *expected,
                actual: *actual,
            },
            InferenceDiagnostic::UnexpectedTemplateArgument { expression } => {
                Self::UnexpectedTemplateArgument {
                    expression: expression_syntax(*expression)?,
                }
            },
            InferenceDiagnostic::NoSuchField {
                expression,
                name,
                r#type,
            } => Self::NoSuchField {
                expression: expression_syntax(*expression)?,
                name: name.clone(),
                r#type: *r#type,
            },
            InferenceDiagnostic::ArrayAccessInvalidType { expression, r#type } => {
                Self::ArrayAccessInvalidType {
                    expression: expression_syntax(*expression)?,
                    r#type: *r#type,
                }
            },
            InferenceDiagnostic::NoConstructor {
                expression,
                r#type,
                parameters,
            } => Self::NoConstructor {
                expression: ident_expression_syntax(*expression)?,
                r#type: *r#type,
                parameters: parameters.clone(),
            },
            InferenceDiagnostic::FunctionCallArgCountMismatch {
                expression,
                n_expected,
                n_actual,
            } => Self::FunctionCallArgCountMismatch {
                expression: ident_expression_syntax(*expression)?,
                n_expected: *n_expected,
                n_actual: *n_actual,
            },
            InferenceDiagnostic::FunctionCallMissing { expression } => Self::FunctionCallMissing {
                expression: expression_syntax(*expression)?,
            },
            InferenceDiagnostic::FunctionHasNoReturnValue { expression } => {
                Self::FunctionHasNoReturnValue {
                    expression: expression_syntax(*expression)?,
                }
            },
            InferenceDiagnostic::NoOverload {
                expression,
                parameters,
                name,
            } => Self::NoOverload {
                expression: ident_expression_syntax(*expression)?,
                name: name.clone(),
                parameters: parameters.clone(),
            },
            InferenceDiagnostic::CyclicDefinition { definition } => {
                let item = match definition {
                    ModuleDefinitionId::Function(id) => id.lookup(db).map(FileAstId::upcast),
                    ModuleDefinitionId::GlobalVariable(id) => id.lookup(db).map(FileAstId::upcast),
                    ModuleDefinitionId::GlobalConstant(id) => id.lookup(db).map(FileAstId::upcast),
                    ModuleDefinitionId::GlobalAssertStatement(id) => {
                        id.lookup(db).map(FileAstId::upcast)
                    },
                    ModuleDefinitionId::Override(id) => id.lookup(db).map(FileAstId::upcast),
                    ModuleDefinitionId::Struct(id) => id.lookup(db).map(FileAstId::upcast),
                    ModuleDefinitionId::TypeAlias(id) => id.lookup(db).map(FileAstId::upcast),
                }
                .ast_ptr(db);
                Self::CyclicItem { item }
            },
            InferenceDiagnostic::WgslError {
                expression,
                message,
            } => Self::WgslError {
                expression: expression_syntax(*expression)?,
                message: message.clone(),
            },
            InferenceDiagnostic::WgslErrorForFunction {
                expression,
                message,
            } => Self::WgslErrorForFunction {
                expression: ident_expression_syntax(*expression)?,
                message: message.clone(),
            },
            InferenceDiagnostic::UnexpectedLoweredKind {
                expression,
                expected,
                actual,
            } => Self::ExpectedLoweredKind {
                expression: ident_or_type_syntax(*expression)?,
                expected: *expected,
                actual: *actual,
            },
            InferenceDiagnostic::UnexpectedReturnValue { expression, actual } => {
                Self::UnexpectedReturnValue {
                    expression: expression_syntax(*expression)?,
                    actual: *actual,
                }
            },
            InferenceDiagnostic::InvalidAddressOf { expression } => Self::InvalidAddressOf {
                expression: expression_syntax(*expression)?,
            },
            InferenceDiagnostic::UnexpectedRuntimeInitializer { expression } => {
                Self::UnexpectedRuntimeInitializer {
                    expression: expression_syntax(*expression)?,
                }
            },
            InferenceDiagnostic::ResolutionDiagnostic {
                expression,
                diagnostic,
            } => Self::ResolutionDiagnostic {
                expression: ident_or_type_syntax(*expression)?,
                diagnostic: diagnostic.clone(),
            },
            InferenceDiagnostic::MissingEnableExtension {
                expression,
                extension,
            } => Self::MissingEnableExtension {
                expression: ident_or_type_syntax(*expression)?,
                enable_extension: *extension,
            },
            InferenceDiagnostic::MissingInitializer { statement } => Self::MissingInitializer {
                statement: statement_syntax(*statement)?,
            },
            InferenceDiagnostic::NotAConstantExpression { expression } => {
                Self::NotAConstantExpression {
                    expression: expression_syntax(*expression)?,
                }
            },
            InferenceDiagnostic::NotAnOverrideExpression { expression } => {
                Self::NotAnOverrideExpression {
                    expression: expression_syntax(*expression)?,
                }
            },
        })
    }

    fn ident_expression_syntax(
        ident_expression: IdentExpressionId,
        source_map: &ExpressionSourceMap,
    ) -> Option<InFile<AstPointer<ast::IdentExpression>>> {
        source_map
            .ident_expression_to_source(ident_expression)
            .inspect_err(|_| stdx::never!("inference diagnostic in desugared expr"))
            .ok()
    }

    fn expression_syntax(
        expression: ExpressionId,
        source_map: &ExpressionSourceMap,
    ) -> Option<InFile<AstPointer<ast::Expression>>> {
        source_map
            .expression_to_source(expression)
            .inspect_err(|_| stdx::never!("inference diagnostic in desugared expr"))
            .ok()
    }

    fn type_ref_syntax(
        type_ref: TypeSpecifierId,
        source_map: &ExpressionSourceMap,
    ) -> Option<InFile<AstPointer<ast::TypeSpecifier>>> {
        source_map
            .type_specifier_to_source(type_ref)
            .inspect_err(|_| stdx::never!("inference diagnostic in desugared expr"))
            .ok()
    }

    fn statement_syntax(
        statement: StatementId,
        source_map: &BodySourceMap,
    ) -> Option<InFile<AstPointer<ast::Statement>>> {
        source_map
            .statement_to_source(statement)
            .inspect_err(|_| stdx::never!("inference diagnostic in desugared expr"))
            .ok()
    }

    fn ident_or_type_syntax(
        ident_or_type: IdentOrTypeId,
        source_map: &ExpressionSourceMap,
    ) -> Option<InFile<AstPointer<Either<ast::IdentExpression, ast::TypeSpecifier>>>> {
        source_map
            .ident_or_type_to_source(ident_or_type)
            .inspect_err(|_| stdx::never!("inference diagnostic in desugared expr"))
            .ok()
    }
}

pub(crate) fn any_diag_from_expression_store_diagnostic(
    expression_store_diagnostic: &ExpressionStoreDiagnostic
) -> AnyDiagnostic {
    match expression_store_diagnostic {
        ExpressionStoreDiagnostic::NumberOverflowed { node } => {
            AnyDiagnostic::InvalidLiteralOverflow {
                literal: node.clone(),
            }
        },
        ExpressionStoreDiagnostic::InexactHexFloat { node } => {
            AnyDiagnostic::InvalidInexactLiteral {
                literal: node.clone(),
            }
        },
        ExpressionStoreDiagnostic::MissingF16Extension { node } => {
            AnyDiagnostic::MissingEnableExtensionForExpression {
                expression: node.clone(),
                enable_extension: EnableExtension::F16,
            }
        },
        ExpressionStoreDiagnostic::MissingF64Extension { node } => {
            AnyDiagnostic::MissingEnableExtensionForExpression {
                expression: node.clone(),
                enable_extension: EnableExtension::WgpuF64,
            }
        },
        ExpressionStoreDiagnostic::MissingInt64Extension { node } => {
            AnyDiagnostic::MissingEnableExtensionForExpression {
                expression: node.clone(),
                enable_extension: EnableExtension::WgpuInt64,
            }
        },
        ExpressionStoreDiagnostic::PrecedenceParensRequired {
            expression,
            operation_a,
            operation_b,
        } => AnyDiagnostic::PrecedenceParensRequired {
            expression: expression.clone(),
            operation_a: *operation_a,
            operation_b: *operation_b,
        },
        ExpressionStoreDiagnostic::MissingBody { node, kind } => AnyDiagnostic::MissingBody {
            node: node.clone(),
            kind: *kind,
        },
    }
}

pub(crate) fn any_diag_from_def_diagnostic(
    db: &dyn HirDatabase,
    def_diagnostic: &DefDiagnostic,
) -> AnyDiagnostic {
    match &def_diagnostic.kind {
        DefDiagnosticKind::UnnamedImport { id } => AnyDiagnostic::UnnamedImport {
            import: id.ast_ptr(db),
        },
        DefDiagnosticKind::UnresolvedPackage { id, name } => AnyDiagnostic::UnresolvedPackage {
            import: id.ast_ptr(db),
            name: name.clone(),
        },
        DefDiagnosticKind::UnresolvedImport { id, name } => AnyDiagnostic::UnresolvedImport {
            import: id.ast_ptr(db),
            name: name.clone(),
        },
        DefDiagnosticKind::TooManySupers { id } => AnyDiagnostic::TooManySupers {
            import: id.ast_ptr(db),
        },
        DefDiagnosticKind::DetachedFile { id } => AnyDiagnostic::DetachedFile {
            import: id.ast_ptr(db),
        },
        DefDiagnosticKind::NameConflict { item, previous } => AnyDiagnostic::NameConflict {
            item: item.ast_ptr(db),
            name: previous.clone(),
        },
    }
}
