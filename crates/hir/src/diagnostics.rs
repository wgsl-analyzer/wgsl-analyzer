pub mod global_variable;

use std::range::RangeInclusive;

use base_db::{EditionedFileId, FileRange, TextRange};
use either::Either;
use hir_def::{
    HasSource as _, InFile,
    expression::BinaryOperation,
    expression_store::{ExpressionSourceMap, ExpressionStoreDiagnostic},
    item_tree::Name,
    name_resolution::{DefDiagnostic, DefDiagnosticKind},
};
use hir_ty::{
    db::HirDatabase, diagnostics::InferenceDiagnosticKind, infer::TypeExpectation,
    lower::LoweredKind, ty::Type, validate::AddressSpaceError,
};
use syntax::{EnableExtension, ast, pointer::AstPointer};

use self::global_variable::GlobalVariableDiagnostic;

pub enum AnyDiagnostic {
    ParseError {
        message: String,
        range: TextRange,
        file_id: EditionedFileId,
    },

    // Module system errors
    UnnamedImport {
        id: InFile<AstPointer<ast::ImportStatement>>,
    },
    UnresolvedPackage {
        id: InFile<AstPointer<ast::ImportStatement>>,
        name: Name,
    },
    UnresolvedImport {
        id: InFile<AstPointer<ast::ImportStatement>>,
        name: Name,
    },
    TooManySupers {
        id: InFile<AstPointer<ast::ImportStatement>>,
    },
    DetachedFile {
        id: InFile<AstPointer<ast::ImportStatement>>,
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
    NoSuchField {
        expression: InFile<AstPointer<ast::Expression>>,
        name: Name,
        r#type: Type,
    },
    ArrayAccessInvalidType {
        expression: InFile<AstPointer<ast::Expression>>,
        r#type: Type,
    },
    NotConstructible {
        expression: InFile<AstPointer<ast::IdentExpression>>,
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
    StoreTypeMustBeStorable {
        expression: InFile<AstPointer<ast::Expression>>,
        actual: Type,
    },
    MissingAddressSpace {
        variable: InFile<AstPointer<ast::VariableDeclaration>>,
    },
    InvalidAddressSpace {
        variable: InFile<AstPointer<ast::VariableDeclaration>>,
        error: AddressSpaceError,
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
    CyclicType {
        file_id: EditionedFileId,
        name: Name,
        range: TextRange,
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

            Self::TypeMismatch { expression, expected: _, actual: _  }
            | Self::NoSuchField { expression, name: _, r#type: _  }
            | Self::ArrayAccessInvalidType { expression, r#type: _  }
            | Self::FunctionCallMissing { expression }
            | Self::FunctionHasNoReturnValue { expression }
            | Self::StoreTypeMustBeStorable { expression, actual: _  }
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
            Self::NotConstructible { expression, r#type: _ }
            | Self::FunctionCallArgCountMismatch { expression, n_expected: _, n_actual: _  }
            | Self::NoConstructor { expression, r#type: _, parameters: _  }
            | Self::NoOverload { expression, name: _, parameters: _ }
            | Self::WgslErrorForFunction { expression, message: _ } => {
                expression.file_id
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

            Self::MissingAddressSpace { variable }
            | Self::InvalidAddressSpace { variable, error: _ } => {
                variable.file_id
            },

            Self::NagaValidationError { file_id, range: _, message: _, related: _  }
            | Self::TintValidationError { file_id, range: _, message: _, severity: _  }
            | Self::ParseError { file_id, message: _, range: _ }
            | Self::CyclicType { file_id, name: _, range: _ }
            | Self::InvalidIdentifier { file_id, name: _, range: _ } => {
                *file_id
            },

            Self::UnnamedImport { id }
            | Self::UnresolvedPackage { id, name: _ }
            | Self::UnresolvedImport { id, name:_ }
            | Self::TooManySupers { id }
            | Self::DetachedFile { id } => {
                id.file_id
            },

            Self::NameConflict { item, name: _ } => {
                item.file_id
            },
        }
    }
}

#[expect(clippy::too_many_lines, reason = "long but simple match")]
pub(crate) fn to_any_diagnostic(
    infer_diagnostic: &InferenceDiagnosticKind,
    source_map: &ExpressionSourceMap,
    file_id: EditionedFileId,
) -> Option<AnyDiagnostic> {
    Some(match infer_diagnostic {
        InferenceDiagnosticKind::AssignmentNotAReference { left_side, actual } => {
            let pointer = source_map.expression_to_source(*left_side).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::AssignmentNotAReference {
                left_side: source,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::AssignmentNotWritable { left_side } => {
            let pointer = source_map.expression_to_source(*left_side).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::AssignmentNotWritable { left_side: source }
        },
        InferenceDiagnosticKind::TypeMismatch {
            expression,
            expected,
            actual,
        } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::TypeMismatch {
                expression: source,
                expected: *expected,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::TemplateMismatch {
            expression,
            expected,
            actual,
        } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::TemplateMismatch {
                expression: source,
                expected: *expected,
                actual: actual.clone(),
            }
        },
        InferenceDiagnosticKind::TemplateCountMismatch {
            expression,
            expected,
            actual,
        } => {
            let pointer = source_map.ident_or_type_to_source(*expression).ok()?;
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::TemplateCountMismatch {
                expression: source,
                expected: *expected,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::UnexpectedTemplateArgument { expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::UnexpectedTemplateArgument { expression: source }
        },
        InferenceDiagnosticKind::NoSuchField {
            expression,
            name,
            r#type,
        } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::NoSuchField {
                expression: source,
                name: name.clone(),
                r#type: *r#type,
            }
        },
        InferenceDiagnosticKind::ArrayAccessInvalidType { expression, r#type } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::ArrayAccessInvalidType {
                expression: source,
                r#type: *r#type,
            }
        },
        InferenceDiagnosticKind::NotConstructible { expression, r#type } => {
            let pointer = source_map
                .ident_expression_to_source(*expression)
                .ok()?
                .clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::NotConstructible {
                expression: source,
                r#type: *r#type,
            }
        },
        InferenceDiagnosticKind::NoConstructor {
            expression,
            r#type,
            parameters,
        } => {
            let pointer = source_map
                .ident_expression_to_source(*expression)
                .ok()?
                .clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::NoConstructor {
                expression: source,
                r#type: *r#type,
                parameters: parameters.clone(),
            }
        },
        InferenceDiagnosticKind::FunctionCallArgCountMismatch {
            expression,
            n_expected,
            n_actual,
        } => {
            let pointer = source_map
                .ident_expression_to_source(*expression)
                .ok()?
                .clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::FunctionCallArgCountMismatch {
                expression: source,
                n_expected: *n_expected,
                n_actual: *n_actual,
            }
        },
        InferenceDiagnosticKind::FunctionCallMissing { expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::FunctionCallMissing { expression: source }
        },
        InferenceDiagnosticKind::FunctionHasNoReturnValue { expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::FunctionHasNoReturnValue { expression: source }
        },
        InferenceDiagnosticKind::NoOverload {
            expression,
            parameters,
            name,
        } => {
            let pointer = source_map
                .ident_expression_to_source(*expression)
                .ok()?
                .clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::NoOverload {
                expression: source,
                name: name.clone(),
                parameters: parameters.clone(),
            }
        },
        InferenceDiagnosticKind::CyclicType { name, range } => AnyDiagnostic::CyclicType {
            file_id,
            name: name.clone(),
            range: *range,
        },
        InferenceDiagnosticKind::StoreTypeMustBeStorable { actual, expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::StoreTypeMustBeStorable {
                expression: source,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::WgslError {
            expression,
            message,
        } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::WgslError {
                expression: source,
                message: message.clone(),
            }
        },
        InferenceDiagnosticKind::WgslErrorForFunction {
            expression,
            message,
        } => {
            let pointer = source_map
                .ident_expression_to_source(*expression)
                .ok()?
                .clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::WgslErrorForFunction {
                expression: source,
                message: message.clone(),
            }
        },
        InferenceDiagnosticKind::UnexpectedLoweredKind {
            expression,
            expected,
            actual,
        } => {
            let pointer = source_map.ident_or_type_to_source(*expression).ok()?;
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::ExpectedLoweredKind {
                expression: source,
                expected: *expected,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::UnexpectedReturnValue { expression, actual } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::UnexpectedReturnValue {
                expression: source,
                actual: *actual,
            }
        },
        InferenceDiagnosticKind::InvalidAddressOf { expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::InvalidAddressOf { expression: source }
        },
        InferenceDiagnosticKind::UnexpectedRuntimeInitializer { expression } => {
            let pointer = source_map.expression_to_source(*expression).ok()?.clone();
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::UnexpectedRuntimeInitializer { expression: source }
        },
        InferenceDiagnosticKind::ResolutionDiagnostic {
            expression,
            diagnostic,
        } => {
            let pointer = source_map.ident_or_type_to_source(*expression).ok()?;
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::ResolutionDiagnostic {
                expression: source,
                diagnostic: diagnostic.clone(),
            }
        },
        InferenceDiagnosticKind::MissingEnableExtension {
            expression,
            extension,
        } => {
            let pointer = source_map.ident_or_type_to_source(*expression).ok()?;
            let source = InFile::new(file_id, pointer);
            AnyDiagnostic::MissingEnableExtension {
                expression: source,
                enable_extension: *extension,
            }
        },
    })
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
    }
}

pub(crate) fn any_diag_from_def_diagnostic(
    db: &dyn HirDatabase,
    def_diagnostic: &DefDiagnostic,
) -> AnyDiagnostic {
    match &def_diagnostic.kind {
        DefDiagnosticKind::UnnamedImport { id } => {
            AnyDiagnostic::UnnamedImport { id: id.ast_ptr(db) }
        },
        DefDiagnosticKind::UnresolvedPackage { id, name } => AnyDiagnostic::UnresolvedPackage {
            id: id.ast_ptr(db),
            name: name.clone(),
        },
        DefDiagnosticKind::UnresolvedImport { id, name } => AnyDiagnostic::UnresolvedImport {
            id: id.ast_ptr(db),
            name: name.clone(),
        },
        DefDiagnosticKind::TooManySupers { id } => {
            AnyDiagnostic::TooManySupers { id: id.ast_ptr(db) }
        },
        DefDiagnosticKind::DetachedFile { id } => {
            AnyDiagnostic::DetachedFile { id: id.ast_ptr(db) }
        },
        DefDiagnosticKind::NameConflict { item, previous } => AnyDiagnostic::NameConflict {
            item: item.ast_ptr(db),
            name: previous.clone(),
        },
    }
}

pub(crate) fn any_diag_from_global_var(
    variable_diagnostic: GlobalVariableDiagnostic,
    variable: InFile<AstPointer<ast::VariableDeclaration>>,
) -> AnyDiagnostic {
    match variable_diagnostic {
        GlobalVariableDiagnostic::MissingAddressSpace => {
            AnyDiagnostic::MissingAddressSpace { variable }
        },
        GlobalVariableDiagnostic::AddressSpaceError(error) => {
            AnyDiagnostic::InvalidAddressSpace { variable, error }
        },
    }
}
