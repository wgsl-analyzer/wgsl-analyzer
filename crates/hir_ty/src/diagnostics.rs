use hir_def::{
    expression::{ExpressionId, ExpressionOrType},
    expression_store::{ExpressionStoreSource, path::Path},
    item_tree::Name,
    resolver::ResolutionDiagnostic,
};
use syntax::EnableExtension;

use crate::{
    infer::{TypeExpectation, TypeOrValueExpectation},
    lower::{LoweredKind, TypeLoweringError},
    ty::Type,
};

#[derive(PartialEq, Eq, Debug)]
pub struct InferenceDiagnostic {
    pub source: ExpressionStoreSource,
    pub kind: InferenceDiagnosticKind,
}

#[derive(PartialEq, Eq, Debug)]
pub enum InferenceDiagnosticKind {
    AssignmentNotAReference {
        left_side: ExpressionId,
        actual: Type,
    },
    AssignmentNotWritable {
        left_side: ExpressionId,
    },
    TypeMismatch {
        expression: ExpressionId,
        expected: TypeExpectation,
        actual: Type,
    },
    TemplateMismatch {
        expression: ExpressionId,
        expected: TypeOrValueExpectation,
        // TODO: Temporary hack until I fix the struct instances
        actual: String, //TypeOrValue,
    },
    MissingTemplateArgument {
        expression: ExpressionOrType,
    },
    UnexpectedTemplateArgument {
        expression: ExpressionId,
    },
    NoSuchField {
        expression: ExpressionId,
        name: Name,
        r#type: Type,
    },
    ArrayAccessInvalidType {
        expression: ExpressionId,
        r#type: Type,
    },
    NotConstructible {
        expression: ExpressionId,
        r#type: Type,
    },
    NoConstructor {
        expression: ExpressionId,
        r#type: Type,
        parameters: Vec<Type>,
    },
    FunctionCallArgCountMismatch {
        expression: ExpressionId,
        n_expected: usize,
        n_actual: usize,
    },
    FunctionCallMissing {
        expression: ExpressionId,
    },
    NoOverload {
        expression: ExpressionId,
        name: Name,
        parameters: Vec<Type>,
    },
    InvalidType {
        error: TypeLoweringError,
    },
    CyclicType {
        name: Name,
        range: base_db::TextRange,
    },
    StoreTypeMustBeStorable {
        expression: ExpressionId,
        actual: Type,
    },

    WgslError {
        expression: ExpressionId,
        message: String,
    },
    UnexpectedLoweredKind {
        expression: ExpressionOrType,
        expected: LoweredKind,
        actual: LoweredKind,
        path: Path,
    },
    UnexpectedReturnValue {
        expression: ExpressionId,
        actual: Type,
    },
    InvalidAddressOf {
        expression: ExpressionId,
    },
    UnexpectedRuntimeInitializer {
        expression: ExpressionId,
    },
    ResolutionDiagnostic {
        expression: ExpressionOrType,
        diagnostic: ResolutionDiagnostic,
    },
    MissingEnableExtension {
        expression: ExpressionOrType,
        extension: EnableExtension,
    },
}
