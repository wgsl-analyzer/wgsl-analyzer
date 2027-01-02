//! Diagnostics rendering and fixits.

#![warn(unused)]

mod naga;
#[cfg(test)]
mod tests;
mod tint;

use std::fmt::Display;

use base_db::{EditionedFileId, FileRange, TextRange};
use hir::{
    Semantics,
    diagnostics::{AnyDiagnostic, Severity},
};
use hir_def::original_file_range;
use hir_ty::ty::{self, pretty::pretty_type};
use ide_db::RootDatabase;
use itertools::Itertools as _;
use paths::Utf8PathBuf;
use rowan::TextSize;
use syntax::{AstNode as _, Edition};
use vfs::FileId;

use crate::{naga::naga_diagnostics, tint::tint_diagnostics};

#[derive(Clone, Debug)]
// TODO: type verbosity
pub struct DiagnosticsConfig {
    /// Whether native diagnostics are enabled.
    pub enabled: bool,
    pub semantic_enabled: bool,
    pub parse_enabled: bool,
    pub naga_parsing_enabled: bool,
    pub naga_validation_enabled: bool,
    pub tint_enabled: bool,
    pub tint_path: Option<Utf8PathBuf>,
}

impl DiagnosticsConfig {
    #[cfg(test)]
    const NONE: Self = Self {
        enabled: false,
        semantic_enabled: false,
        parse_enabled: false,
        naga_parsing_enabled: false,
        naga_validation_enabled: false,
        tint_enabled: false,
        tint_path: None,
    };
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            semantic_enabled: true,
            parse_enabled: true,
            naga_parsing_enabled: true,
            naga_validation_enabled: true,
            tint_enabled: false,
            tint_path: None,
        }
    }
}

pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub message: String,
    pub range: TextRange,
    pub unused: bool,
    pub severity: Severity,
    pub related: Vec<(String, FileRange)>,
    pub source: DiagnosticSource,
}

#[derive(Default)]
pub enum DiagnosticSource {
    #[default]
    WgslAnalyzer,
    Naga,
    Tint,
    WeslRs,
}

impl Display for DiagnosticSource {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::WgslAnalyzer => write!(formatter, "wgsl-analyzer"),
            Self::Naga => write!(formatter, "naga"),
            Self::Tint => write!(formatter, "tint"),
            Self::WeslRs => write!(formatter, "wesl-rs"),
        }
    }
}

pub struct DiagnosticCode(&'static str);

impl DiagnosticCode {
    #[must_use]
    pub fn url(&self) -> String {
        self.0.to_owned()
    }

    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Diagnostic {
    #[must_use]
    pub const fn new(
        code: DiagnosticCode,
        message: String,
        range: TextRange,
    ) -> Self {
        Self {
            code,
            message,
            range,
            unused: false,
            severity: Severity::Error,
            related: Vec::new(),
            source: DiagnosticSource::WgslAnalyzer,
        }
    }

    #[must_use]
    pub fn with_severity(
        self,
        severity: Severity,
    ) -> Self {
        Self { severity, ..self }
    }

    #[must_use]
    pub fn unused(self) -> Self {
        Self {
            unused: true,
            ..self
        }
    }
}

/// Request parser level diagnostics for the given [`FileId`].
///
/// # Panics
///
/// Panics if the file is not found in the database.
pub fn syntax_diagnostics(
    db: &RootDatabase,
    config: &DiagnosticsConfig,
    file_id: FileId,
) -> Vec<Diagnostic> {
    let file_id = EditionedFileId::from_file(db, file_id);
    let parse = file_id.parse(db);

    if !config.parse_enabled {
        return Vec::new();
    }

    parse
        .errors()
        .iter()
        .map(|error| Diagnostic::new(DiagnosticCode("16"), error.message.clone(), error.range))
        .collect()
}

/// Request semantic diagnostics for the given [`FileId`].
///
/// # Panics
///
/// Panics if the file is not found in the database.
#[expect(clippy::too_many_lines, reason = "TODO")]
pub fn semantic_diagnostics(
    db: &RootDatabase,
    config: &DiagnosticsConfig,
    file_id: FileId,
) -> Vec<Diagnostic> {
    let file_id = EditionedFileId::from_file(db, file_id);

    let mut diagnostics = Vec::new();

    let semantics = Semantics::new(db);

    if config.semantic_enabled {
        semantics
            .module(file_id)
            .semantic_diagnostics(db, &mut diagnostics);
    }

    let edition = file_id.edition(db);
    if edition == Edition::Wgsl && (config.naga_parsing_enabled || config.naga_validation_enabled) {
        naga_diagnostics(db, file_id, config, &mut diagnostics);
    }

    if edition == Edition::Wgsl && config.tint_enabled {
        // TODO: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/998
        // Clean this up by turning external tool integrations into flycheck.
        // This "." is a hack to avoid adding a working_dir to the interface of ide-diagnostics.
        tint_diagnostics(db, file_id, config, ".", &mut diagnostics);
    }

    diagnostics
        .into_iter()
        .map(|diagnostic| {
            let file_id = diagnostic.file_id();
            let root = file_id.parse(db).syntax();
            match diagnostic {
                AnyDiagnostic::AssignmentNotAReference { left_side, actual } => {
                    debug_assert!(!actual.has_error(db));
                    let source = left_side.value.to_node(&root);
                    let actual = ty::pretty::pretty_type(db, actual);
                    let frange = original_file_range(db, left_side.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("1"),
                        format!(
                            "left hand side of assignment should be a reference, found {actual}"
                        ),
                        frange.range,
                    )
                },
                AnyDiagnostic::TypeMismatch {
                    expression,
                    expected,
                    actual,
                } => {
                    let source = expression.value.to_node(&root);
                    let expected_pretty = ty::pretty::pretty_type_expectation(db, expected);
                    let actual_pretty = ty::pretty::pretty_type(db, actual);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("2"),
                        format!("expected {expected_pretty}, found {actual_pretty}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::TypeSpecifierMismatch {
                    expression,
                    expected,
                    actual,
                } => {
                    let source = expression.value.to_node(&root);
                    let expected_pretty = ty::pretty::pretty_type_expectation(db, expected);
                    let actual_pretty = ty::pretty::pretty_type(db, actual);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("2"),
                        format!("expected {expected_pretty}, found {actual_pretty}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::GlobalVariableTypeMismatch {
                    variable,
                    expected,
                    actual,
                } => {
                    let source = variable.value.to_node(&root);
                    let expected_pretty = ty::pretty::pretty_type_expectation(db, expected);
                    let actual_pretty = ty::pretty::pretty_type(db, actual);
                    let frange = original_file_range(db, variable.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("2"),
                        format!("expected {expected_pretty}, found {actual_pretty}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::NoSuchField {
                    expression,
                    name,
                    r#type,
                } => {
                    debug_assert!(!r#type.has_error(db));
                    let source = expression.value.to_node(&root).syntax().parent().unwrap();
                    let r#type = ty::pretty::pretty_type(db, r#type);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("3"),
                        format!("no field `{}` on type {type}", name.as_ref()),
                        frange.range,
                    )
                },
                AnyDiagnostic::ArrayAccessInvalidType { expression, r#type } => {
                    debug_assert!(!r#type.has_error(db));
                    let source = expression.value.to_node(&root);
                    let r#type = ty::pretty::pretty_type(db, r#type);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("4"),
                        format!("cannot index into type {type}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::AssignmentNotWritable { left_side } => {
                    let source = left_side.value.to_node(&root);
                    let frange = original_file_range(db, left_side.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("1"),
                        "cannot assign to value with `read` access mode".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::FunctionCallArgCountMismatch {
                    expression,
                    n_expected,
                    n_actual,
                } => {
                    let source = expression.value.to_node(&root).syntax().parent().unwrap();
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("7"),
                        format!("expected {n_expected} parameters, found {n_actual}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::NagaValidationError {
                    message,
                    range,
                    related,
                    file_id: _,
                } => {
                    let mut message = Diagnostic::new(DiagnosticCode("15"), message, range);
                    message.related = related;
                    message.source = DiagnosticSource::Naga;
                    message
                },
                AnyDiagnostic::TintValidationError {
                    file_id: _,
                    range,
                    message,
                    severity,
                } => {
                    let mut message = Diagnostic::new(DiagnosticCode("15"), message, range);
                    message.severity = severity;
                    message.source = DiagnosticSource::Tint;
                    message
                },
                AnyDiagnostic::ParseError {
                    message,
                    range,
                    file_id: _,
                } => Diagnostic::new(DiagnosticCode("16"), message, range),
                AnyDiagnostic::NoConstructor {
                    expression,
                    r#type,
                    parameters,
                } => {
                    debug_assert!(!r#type.has_error(db));
                    let source = expression.value.to_node(&root).syntax().clone();

                    let parameters = parameters
                        .iter()
                        .map(|r#type| {
                            debug_assert!(!r#type.has_error(db));
                            ty::pretty::pretty_type(db, *r#type)
                        })
                        .join(", ");

                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("17"),
                        format!(
                            "no overload of constructor `{}` found for arguments of type ({})",
                            pretty_type(db, r#type),
                            if parameters.is_empty() {
                                "<none>"
                            } else {
                                &parameters
                            }
                        ),
                        frange.range,
                    )
                },
                AnyDiagnostic::NoOverload {
                    expression,
                    name,
                    parameters,
                } => {
                    let source = expression.value.to_node(&root).syntax().clone();
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    if parameters.is_empty() {
                        Diagnostic::new(
                            DiagnosticCode("18"),
                            format!(
                                "no overload of function `{}` found that takes no arguments",
                                name.as_str()
                            ),
                            frange.range,
                        )
                    } else {
                        let parameters = parameters
                            .iter()
                            .map(|r#type| {
                                debug_assert!(!r#type.has_error(db));
                                ty::pretty::pretty_type(db, *r#type)
                            })
                            .join(", ");

                        Diagnostic::new(
                            DiagnosticCode("18"),
                            format!(
                                "no overload of constructor `{}` found for arguments of type ({})",
                                name.as_str(),
                                if parameters.is_empty() {
                                    "<none>"
                                } else {
                                    &parameters
                                }
                            ),
                            frange.range,
                        )
                    }
                },
                AnyDiagnostic::PrecedenceParensRequired {
                    expression,
                    operation_a,
                    operation_b,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, file_id, source.syntax());
                    let symbol_a = operation_a.symbol();
                    let symbol_b = operation_b.symbol();

                    Diagnostic::new(
                        DiagnosticCode("19"),
                        format!("mixing '{symbol_a}' and '{symbol_b}' requires parenthesis `()`"),
                        frange.range,
                    )
                },
                AnyDiagnostic::CyclicItem { item } => {
                    let source = item.value.to_node(&root);
                    let frange = original_file_range(db, file_id, source.syntax());
                    Diagnostic::new(DiagnosticCode("20"), "cyclic item".to_owned(), frange.range)
                },
                AnyDiagnostic::UnexpectedTemplateArgument { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("21"),
                        "unexpected template argument".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::WgslError {
                    expression,
                    message,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    let mut message = Diagnostic::new(DiagnosticCode("22"), message, frange.range);
                    message.source = DiagnosticSource::WeslRs;
                    message
                },
                AnyDiagnostic::WgslErrorForFunction {
                    expression,
                    message,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    let mut message = Diagnostic::new(DiagnosticCode("22"), message, frange.range);
                    message.source = DiagnosticSource::WeslRs;
                    message
                },
                AnyDiagnostic::ExpectedLoweredKind {
                    expression,
                    expected,
                    actual,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("23"),
                        format!("{actual} is not a {expected}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::InvalidIdentifier {
                    name,
                    range,
                    file_id: _,
                } => Diagnostic::new(
                    DiagnosticCode("24"),
                    format!("`{}` is not a valid name for an identifier", name.as_str()),
                    range,
                ),
                AnyDiagnostic::UnnamedImport { import } => {
                    let source = import.value.to_node(&root);
                    let frange = original_file_range(db, import.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("25"),
                        "import without a name".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::UnresolvedPackage { import: id, name } => {
                    let source = id.value.to_node(&root);
                    let frange = original_file_range(db, id.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("26"),
                        format!("could not find package `{}`", name.as_str()),
                        frange.range,
                    )
                },
                AnyDiagnostic::UnresolvedImport { import: id, name } => {
                    let source = id.value.to_node(&root);
                    let frange = original_file_range(db, id.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("27"),
                        format!("could not resolve import to `{}`", name.as_str()),
                        frange.range,
                    )
                },
                AnyDiagnostic::TooManySupers { import: id } => {
                    let source = id.value.to_node(&root);
                    let frange = original_file_range(db, id.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("29"),
                        "too many leading `super` keywords".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::DetachedFile { import: id } => {
                    let source = id.value.to_node(&root);
                    let frange = original_file_range(db, id.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("30"),
                        "file is detached. Include it with a wesl.toml".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::NameConflict {
                    item,
                    name: previous,
                } => {
                    let source = item.value.to_node(&root);
                    let frange = original_file_range(db, item.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("31"),
                        format!("Duplicate identifier `{}`", previous.as_str()),
                        frange.range,
                    )
                },
                AnyDiagnostic::UnexpectedReturnValue { expression, actual } => {
                    debug_assert!(!actual.has_error(db));
                    let source = expression.value.to_node(&root);
                    let r#type = ty::pretty::pretty_type(db, actual);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("33"),
                        format!("unexpected return value of type `{type}`"),
                        frange.range,
                    )
                },
                AnyDiagnostic::InvalidAddressOf { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("34"),
                        "cannot take the address of a vector component".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::UnexpectedRuntimeInitializer { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("35"),
                        "var initializer must be a const- or override-expression".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::InvalidLiteralOverflow { literal } => {
                    let source = literal.value.to_node(&root);
                    let frange = original_file_range(db, literal.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("36"),
                        "number overflowed".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::InvalidInexactLiteral { literal } => {
                    let source = literal.value.to_node(&root);
                    let frange = original_file_range(db, literal.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("37"),
                        "number cannot be represented exactly in target type".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::MissingEnableExtension {
                    expression,
                    enable_extension,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("38"),
                        format!("missing enable extension: {enable_extension}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::MissingEnableExtensionForExpression {
                    expression,
                    enable_extension,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("38"),
                        format!("missing enable extension: {enable_extension}"),
                        frange.range,
                    )
                },
                AnyDiagnostic::FunctionCallMissing { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("39"),
                        "function call is missing the `(arguments)`".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::FunctionHasNoReturnValue { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("40"),
                        "function returns void".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::TemplateMismatch {
                    expression,
                    expected,
                    actual,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    let expected_pretty =
                        ty::pretty::pretty_type_or_value_expectation(db, expected);
                    let actual_pretty = actual;
                    Diagnostic::new(
                        DiagnosticCode("41"),
                        format!("expected `{expected_pretty}`, found `{actual_pretty}`"),
                        frange.range,
                    )
                },
                AnyDiagnostic::TemplateCountMismatch {
                    expression,
                    expected,
                    actual,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    if expected.start == expected.last {
                        Diagnostic::new(
                            DiagnosticCode("42"),
                            format!(
                                "expected {} template arguments but got {actual}",
                                expected.start,
                            ),
                            frange.range,
                        )
                    } else {
                        Diagnostic::new(
                            DiagnosticCode("42"),
                            format!(
                                "expected {} to {} template arguments but got {actual}",
                                expected.start, expected.last,
                            ),
                            frange.range,
                        )
                    }
                },
                AnyDiagnostic::ResolutionDiagnostic {
                    expression,
                    diagnostic,
                } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    // TODO: This duplicates some error reporting from further above.
                    // Adopt a pattern like SpanAst from r-a.
                    match diagnostic {
                        hir_def::resolver::ResolutionDiagnostic::UnresolvedName { name } => {
                            Diagnostic::new(
                                DiagnosticCode("42"),
                                format!("`{}` not found in scope", name.as_str()),
                                frange.range,
                            )
                        },
                        hir_def::resolver::ResolutionDiagnostic::UnresolvedFile {
                            package,
                            path,
                        } => Diagnostic::new(
                            DiagnosticCode("43"),
                            format!(
                                "could not find file for `{path}` in package `{}`",
                                package
                                    .package(db)
                                    .data(db)
                                    .display_name
                                    .as_deref()
                                    .unwrap_or("[unnamed package]")
                            ),
                            frange.range,
                        ),
                        hir_def::resolver::ResolutionDiagnostic::UnresolvedPackage { name } => {
                            Diagnostic::new(
                                DiagnosticCode("26"),
                                format!("package `{}` not found", name.as_str()),
                                frange.range,
                            )
                        },
                        hir_def::resolver::ResolutionDiagnostic::UnresolvedItem {
                            file_id,
                            name,
                        } => {
                            let mut message = Diagnostic::new(
                                DiagnosticCode("44"),
                                format!("`{}` not found", name.as_str()),
                                frange.range,
                            );
                            let related_range = FileRange {
                                file_id: file_id.file_id(db),
                                range: TextRange::empty(TextSize::new(0)),
                            };
                            message.related = vec![(
                                format!("`{}` not found in this file", name.as_str()),
                                related_range,
                            )];
                            message
                        },
                        hir_def::resolver::ResolutionDiagnostic::PrivateItem {
                            name,
                            visibility,
                        } => Diagnostic::new(
                            DiagnosticCode("45"),
                            format!("`{}` is {visibility}", name.as_str()),
                            frange.range,
                        ),
                        hir_def::resolver::ResolutionDiagnostic::TooManySupers => Diagnostic::new(
                            DiagnosticCode("46"),
                            "too many leading `super` keywords".to_owned(),
                            frange.range,
                        ),
                        hir_def::resolver::ResolutionDiagnostic::DetachedFile => Diagnostic::new(
                            DiagnosticCode("47"),
                            "file is detached. Include it with a wesl.toml".to_owned(),
                            frange.range,
                        ),
                        hir_def::resolver::ResolutionDiagnostic::MissingName => Diagnostic::new(
                            DiagnosticCode("48"),
                            "path is missing a name".to_owned(),
                            frange.range,
                        ),
                        hir_def::resolver::ResolutionDiagnostic::UnsupportedBuiltin { name } => {
                            Diagnostic::new(
                                DiagnosticCode("49"),
                                format!(
                                    "builtin type `{}` not yet supported in wgsl-analyzer",
                                    name.as_str()
                                ),
                                frange.range,
                            )
                        },
                    }
                },
                AnyDiagnostic::MissingInitializer { statement } => {
                    let source = statement.value.to_node(&root);
                    let frange = original_file_range(db, statement.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("39"),
                        "declaration is missing initializer".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::NotAConstantExpression { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("40"),
                        "expression is not a const-expression".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::NotAnOverrideExpression { expression } => {
                    let source = expression.value.to_node(&root);
                    let frange = original_file_range(db, expression.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("41"),
                        "expression is not an override-expression".to_owned(),
                        frange.range,
                    )
                },
                AnyDiagnostic::MissingBody { node, kind: _ } => {
                    let source = node.value.to_node(&root);
                    let frange = original_file_range(db, node.file_id, source.syntax());
                    Diagnostic::new(
                        DiagnosticCode("42"),
                        "missing required body".to_owned(),
                        frange.range,
                    )
                },
            }
        })
        .collect()
}

/// Request both syntax and semantic diagnostics for the given [`FileId`].
///
/// # Panics
///
/// Panics if the file is not found in the database.
pub fn full_diagnostics(
    db: &RootDatabase,
    config: &DiagnosticsConfig,
    file_id: FileId,
) -> Vec<Diagnostic> {
    let mut result = syntax_diagnostics(db, config, file_id);
    let semanatic_diagnostics = semantic_diagnostics(db, config, file_id);
    result.extend(semanatic_diagnostics);
    result
}
