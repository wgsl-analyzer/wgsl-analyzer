use std::range::RangeInclusive;

use hir_def::{
    db::{GlobalConstantId, GlobalVariableId, ModuleDefinitionId, OverrideId},
    expression::{ExpressionId, StatementId},
    item_tree::Name,
    resolver::ResolutionDiagnostic,
    type_specifier::{IdentExpressionId, IdentOrTypeId, TypeSpecifierId},
};
use syntax::EnableExtension;

use crate::{
    infer::{TypeExpectation, TypeOrValueExpectation},
    lower::LoweredKind,
    ty::Type,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InferenceDiagnostic {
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
    TypeSpecifierMismatch {
        expression: TypeSpecifierId,
        expected: TypeExpectation,
        actual: Type,
    },
    GlobalVariableTypeMismatch {
        variable: GlobalVariableId,
        expected: TypeExpectation,
        actual: Type,
    },
    TemplateMismatch {
        expression: ExpressionId,
        expected: TypeOrValueExpectation,
        // TODO: Instances cannot be printed, see: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1720
        actual: String, //TypeOrValue,
    },
    TemplateCountMismatch {
        expression: IdentOrTypeId,
        expected: RangeInclusive<usize>,
        actual: usize,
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
    NoConstructor {
        expression: IdentExpressionId,
        r#type: Type,
        parameters: Vec<Type>,
    },
    FunctionCallArgCountMismatch {
        expression: IdentExpressionId,
        n_expected: usize,
        n_actual: usize,
    },
    FunctionCallMissing {
        expression: ExpressionId,
    },
    FunctionHasNoReturnValue {
        expression: ExpressionId,
    },
    NoOverload {
        expression: IdentExpressionId,
        name: Name,
        parameters: Vec<Type>,
    },
    CyclicDefinition {
        definition: ModuleDefinitionId,
    },
    WgslError {
        expression: ExpressionId,
        message: String,
    },
    WgslErrorForFunction {
        expression: IdentExpressionId,
        message: String,
    },
    UnexpectedLoweredKind {
        expression: IdentOrTypeId,
        expected: LoweredKind,
        actual: LoweredKind,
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
        expression: IdentOrTypeId,
        diagnostic: ResolutionDiagnostic,
    },
    MissingEnableExtension {
        expression: IdentOrTypeId,
        extension: EnableExtension,
    },
    MissingInitializer {
        statement: StatementId,
    },
    NotAConstantExpression {
        expression: ExpressionId,
    },
    NotAnOverrideExpression {
        expression: ExpressionId,
    },
}
