#![expect(clippy::use_debug, reason = "tests")]

mod big;
mod builtins;
mod conditional_compilation;
mod control_flow;
mod imports;
mod incremental;
mod language_extensions;
mod layout;
mod operators;
mod simple;
mod single_diagnostics_on_errors;
use std::{fmt::Write as _, range::RangeInclusive};

use base_db::{EditionedFileId, Lookup, TextRange};
use expect_test::Expect;
use hir_def::{
    HasSource,
    body::{Body, BodySourceMap},
    db::{DefinitionWithBodyId, GlobalVariableId, ModuleDefinitionId},
    expression,
    expression_store::{ExpressionSourceMap, SyntheticSyntax},
    item_scope::ItemScope,
    item_tree::Name,
    resolver::ResolutionDiagnostic,
    signature::{
        AssertStatementSignature, ConstantSignature, FunctionSignature, OverrideSignature,
        StructSignature, TypeAliasSignature, VariableSignature,
    },
    type_specifier::{IdentExpressionId, IdentOrTypeId, TypeSpecifierId},
};
use syntax::{AstNode as _, Diagnostic, HasName as _, SyntaxNode, ast};
use test_fixture::WithFixture as _;

use crate::{
    diagnostics::InferenceDiagnostic,
    infer::{
        AssertStatementInference, ConstantInference, FunctionInference, InferenceResult,
        OverrideInference, StructInference, TypeAliasInference, TypeExpectation,
        TypeOrValueExpectation, VariableInference, get_name_and_range,
    },
    lower::LoweredKind,
    test_db::TestDatabase,
    ty::{
        Type,
        pretty::{
            TypeVerbosity, pretty_type, pretty_type_expectation_with_verbosity,
            pretty_type_or_value_expectation_with_verbosity, pretty_type_with_verbosity,
        },
    },
};

fn infer(
    verbosity: TypeVerbosity,
    wa_fixture: &str,
) -> String {
    let (db, files) = TestDatabase::with_many_files(wa_fixture);
    let mut buffer = String::new();

    for (index, file_id) in files.into_iter().enumerate() {
        if index > 0 {
            buffer.push_str("---\n");
        }
        InferPrinter::new(&db, file_id, verbosity).infer_file(&mut buffer);
    }
    buffer.truncate(buffer.trim_end().len());
    buffer
}

struct InferPrinter<'db> {
    db: &'db TestDatabase,
    file_id: EditionedFileId,
    root: SyntaxNode,
    verbosity: TypeVerbosity,
}

impl<'db> InferPrinter<'db> {
    fn new(
        db: &'db TestDatabase,
        file_id: EditionedFileId,
        verbosity: TypeVerbosity,
    ) -> Self {
        let parse = file_id.parse(db);
        assert_eq!(<&[Diagnostic]>::default(), parse.errors());
        let root = parse.syntax();
        Self {
            db,
            file_id,
            root,
            verbosity,
        }
    }

    fn infer_file(
        &self,
        buffer: &mut String,
    ) {
        let module_info = ItemScope::of(self.db, self.file_id);
        let mut definitions = module_info.definitions.clone();
        definitions.sort_by_key(|definition| text_range_start(*definition, self.db));
        for definition in definitions {
            self.infer_signature(definition, buffer);
            if let Some(definition_with_body) = definition.with_body() {
                self.infer_body(definition_with_body, buffer);
            }
        }
    }

    fn infer_signature(
        &self,
        definition: ModuleDefinitionId,
        buffer: &mut String,
    ) {
        match definition {
            ModuleDefinitionId::Function(id) => {
                let (_, signature_map) = FunctionSignature::with_source_map(self.db, id);
                let signature_inference = FunctionInference::of(self.db, id);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
            ModuleDefinitionId::GlobalVariable(id) => {
                let (_, signature_map) = VariableSignature::with_source_map(self.db, id);
                let signature_inference = VariableInference::of(self.db, id);
                self.print_return_type(definition, signature_inference.return_type, buffer);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
            ModuleDefinitionId::GlobalConstant(id) => {
                let (_, signature_map) = ConstantSignature::with_source_map(self.db, id);
                let signature_inference = ConstantInference::of(self.db, id);
                self.print_return_type(definition, signature_inference.return_type, buffer);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
            ModuleDefinitionId::Override(id) => {
                let (_, signature_map) = OverrideSignature::with_source_map(self.db, id);
                let signature_inference = OverrideInference::of(self.db, id);
                self.print_return_type(definition, signature_inference.return_type, buffer);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
            ModuleDefinitionId::GlobalAssertStatement(id) => {
                let (_, signature_map) = AssertStatementSignature::with_source_map(self.db, id);
                let signature_inference = AssertStatementInference::of(self.db, id);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
            ModuleDefinitionId::Struct(id) => {
                let (_, signature_map) = StructSignature::with_source_map(self.db, id);
                let diagnostics = StructInference::of(self.db, id).inference.diagnostics();
                for diagnostic in diagnostics {
                    self.print_diagnostic(diagnostic, signature_map, None, buffer);
                }
            },
            ModuleDefinitionId::TypeAlias(id) => {
                let (_, signature_map) = TypeAliasSignature::with_source_map(self.db, id);
                let signature_inference = TypeAliasInference::of(self.db, id);
                self.print_return_type(definition, signature_inference.return_type, buffer);
                self.print_signature_inference_result(
                    &signature_inference.inference,
                    signature_map,
                    buffer,
                );
            },
        }
    }

    fn infer_body(
        &self,
        id: DefinitionWithBodyId,
        buffer: &mut String,
    ) {
        let (_, body_source_map) = Body::with_source_map(self.db, id);
        let (body_inference, _) = InferenceResult::of_body(self.db, id);
        self.print_body_inference_result(body_inference, body_source_map, buffer);
    }

    fn print_return_type(
        &self,
        definition: ModuleDefinitionId,
        return_type: Type,
        buffer: &mut String,
    ) {
        let (name, range) = get_name_and_range(self.db, definition);
        let text = name.as_str().to_owned();
        let pretty = pretty_type_with_verbosity(self.db, return_type, self.verbosity);
        writeln!(buffer, "{range:?} '{}': {pretty}", ellipsize(text, 15)).unwrap();
    }

    fn print_signature_inference_result(
        &self,
        inference_result: &InferenceResult<'db>,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
    ) {
        let mut types: Vec<(SyntaxNode, Type)> = Vec::new();

        assert_eq!(inference_result.type_of_binding.iter().next(), None);

        for (expr, r#type) in inference_result.type_of_expression.iter() {
            let node = match source_map.expression_to_source(expr) {
                Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
                Err(SyntheticSyntax) => continue,
            };
            types.push((node, *r#type));
        }

        // sort ranges for consistency
        types.sort_by_key(|(node, _)| {
            let range = node.text_range();
            (range.start(), range.end())
        });

        for (node, r#type) in types {
            self.print_type(&node, r#type, buffer);
        }

        for diagnostic in inference_result.diagnostics() {
            self.print_diagnostic(diagnostic, source_map, None, buffer);
        }
    }

    fn print_body_inference_result(
        &self,
        inference_result: &InferenceResult<'db>,
        source_map: &BodySourceMap,
        buffer: &mut String,
    ) {
        let mut types: Vec<(SyntaxNode, Type)> = Vec::new();

        for (binding, r#type) in inference_result.type_of_binding.iter() {
            let node = match source_map.binding_to_source(binding) {
                Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
                Err(SyntheticSyntax) => continue,
            };
            types.push((node, *r#type));
        }

        for (expr, r#type) in inference_result.type_of_expression.iter() {
            let node = match source_map.expression_to_source(expr) {
                Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
                Err(SyntheticSyntax) => continue,
            };
            types.push((node, *r#type));
        }

        // sort ranges for consistency
        types.sort_by_key(|(node, _)| {
            let range = node.text_range();
            (range.start(), range.end())
        });

        for (node, r#type) in types {
            self.print_type(&node, r#type, buffer);
        }

        for diagnostic in inference_result.diagnostics() {
            self.print_diagnostic(
                diagnostic,
                source_map.expression_source_map(),
                Some(source_map),
                buffer,
            );
        }
    }

    fn print_type(
        &self,
        node: &SyntaxNode,
        r#type: Type,
        buffer: &mut String,
    ) {
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        let pretty = pretty_type_with_verbosity(self.db, r#type, self.verbosity);
        writeln!(buffer, "{range:?} '{}': {pretty}", ellipsize(text, 15)).unwrap();
    }

    #[expect(clippy::too_many_lines, reason = "long match")]
    fn print_diagnostic(
        &self,
        diagnostic: &InferenceDiagnostic,
        source_map: &ExpressionSourceMap,
        body_source_map: Option<&BodySourceMap>,
        buffer: &mut String,
    ) {
        match &diagnostic {
            InferenceDiagnostic::AssignmentNotAReference { actual, left_side } => {
                debug_assert!(
                    !actual.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_assignment_not_a_reference(source_map, buffer, *actual, *left_side);
            },
            InferenceDiagnostic::AssignmentNotWritable { left_side } => {
                self.print_assignment_not_writable(source_map, buffer, *left_side);
            },
            InferenceDiagnostic::TypeMismatch {
                expression,
                expected,
                actual,
            } => {
                debug_assert!(
                    !actual.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_type_mismatch(source_map, buffer, *expression, *expected, *actual);
            },
            InferenceDiagnostic::TypeSpecifierMismatch {
                expression,
                expected,
                actual,
            } => {
                debug_assert!(
                    !actual.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_type_specifier_mismatch(
                    source_map,
                    buffer,
                    *expression,
                    *expected,
                    *actual,
                );
            },
            InferenceDiagnostic::GlobalVariableTypeMismatch {
                variable,
                expected,
                actual,
            } => {
                debug_assert!(
                    !actual.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_global_variable_type_mismatch(buffer, *variable, *expected, *actual);
            },
            InferenceDiagnostic::TemplateMismatch {
                expression,
                expected,
                actual,
            } => self.print_template_mismatch(source_map, buffer, *expression, *expected, actual),
            InferenceDiagnostic::TemplateCountMismatch {
                expression,
                expected,
                actual,
            } => self.print_template_count_mismatch(
                source_map,
                buffer,
                *expression,
                *expected,
                *actual,
            ),
            InferenceDiagnostic::CyclicDefinition { definition } => {
                self.print_cyclic_definition(buffer, *definition);
            },
            InferenceDiagnostic::WgslError {
                expression,
                message,
            } => {
                self.print_wgsl_error(source_map, buffer, *expression, message);
            },
            InferenceDiagnostic::WgslErrorForFunction {
                expression,
                message,
            } => {
                self.print_wgsl_error_for_function(source_map, buffer, *expression, message);
            },
            InferenceDiagnostic::UnexpectedTemplateArgument { expression } => {
                self.print_unexpected_template_argument(source_map, buffer, *expression);
            },
            InferenceDiagnostic::UnexpectedLoweredKind {
                actual,
                expected,
                expression,
            } => {
                self.print_unexpected_lower_kind(
                    source_map,
                    buffer,
                    *actual,
                    *expected,
                    *expression,
                );
            },

            InferenceDiagnostic::NoConstructor {
                expression,
                parameters,
                r#type,
            } => {
                self.print_no_constructor(source_map, buffer, *expression, parameters, *r#type);
            },
            InferenceDiagnostic::NoOverload {
                expression,
                parameters,
                name,
            } => {
                self.print_no_overload(source_map, buffer, *expression, parameters, name);
            },
            InferenceDiagnostic::NoSuchField {
                expression,
                name,
                r#type,
            } => {
                debug_assert!(
                    !r#type.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_no_such_field(source_map, buffer, *expression, name, *r#type);
            },
            InferenceDiagnostic::ArrayAccessInvalidType { expression, r#type } => {
                debug_assert!(
                    !r#type.has_error(self.db),
                    "don't give a diagnostic for downstream issues"
                );
                self.print_array_access_invalid(source_map, buffer, *expression, *r#type);
            },
            InferenceDiagnostic::UnexpectedReturnValue { actual, expression } => {
                self.print_unexpected_return_value(source_map, buffer, *actual, *expression);
            },
            InferenceDiagnostic::FunctionCallArgCountMismatch {
                expression,
                n_actual,
                n_expected,
            } => {
                self.print_function_call_argument_count_mismatch(
                    source_map,
                    buffer,
                    *expression,
                    *n_actual,
                    *n_expected,
                );
            },
            InferenceDiagnostic::FunctionCallMissing { expression } => {
                self.print_function_call_missing(source_map, buffer, *expression);
            },
            InferenceDiagnostic::FunctionHasNoReturnValue { expression } => {
                self.print_function_returns_void(source_map, buffer, *expression);
            },
            InferenceDiagnostic::InvalidAddressOf { expression } => {
                self.print_invalid_address_of(source_map, buffer, *expression);
            },
            InferenceDiagnostic::UnexpectedRuntimeInitializer { expression } => {
                self.print_unexpected_runtime_initializer(source_map, buffer, *expression);
            },
            InferenceDiagnostic::ResolutionDiagnostic {
                expression,
                diagnostic,
            } => self.print_resolution_diagnostic(source_map, buffer, *expression, diagnostic),
            InferenceDiagnostic::MissingEnableExtension {
                expression,
                extension,
            } => self.print_missing_enable_extension(source_map, buffer, *expression, *extension),
            InferenceDiagnostic::MissingInitializer { statement } => {
                self.print_missing_initializer(body_source_map.unwrap(), buffer, *statement);
            },
            InferenceDiagnostic::NotAConstantExpression { expression } => {
                self.print_not_a_constant_expression(source_map, buffer, *expression);
            },
            InferenceDiagnostic::NotAnOverrideExpression { expression } => {
                self.print_not_an_override_expression(source_map, buffer, *expression);
            },
        }
    }

    fn print_assignment_not_a_reference(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        actual: Type,
        left_side: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, left_side) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': cannot assign to non-reference `{}`",
            ellipsize(text, 15),
            pretty_type(self.db, actual),
        )
        .unwrap();
    }

    fn print_assignment_not_writable(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        left_side: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, left_side) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': cannot assign to value with `read` access mode",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_unexpected_template_argument(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': unexpected template argument `{text}`",
            ellipsize(text.clone(), 15),
        )
        .unwrap();
    }

    fn print_unexpected_lower_kind(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        actual: LoweredKind,
        expected: LoweredKind,
        expression: IdentOrTypeId,
    ) {
        let Some((range, text)) = self.get_ident_or_type_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expected {expected}, but got {actual}",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_type_mismatch(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
        expected: TypeExpectation,
        actual: Type,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expected {} but got {}",
            ellipsize(text, 15),
            pretty_type_expectation_with_verbosity(self.db, expected, self.verbosity),
            pretty_type_with_verbosity(self.db, actual, self.verbosity)
        )
        .unwrap();
    }

    fn print_type_specifier_mismatch(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: TypeSpecifierId,
        expected: TypeExpectation,
        actual: Type,
    ) {
        let Some((range, text)) = self.get_type_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expected {} but got {}",
            ellipsize(text, 15),
            pretty_type_expectation_with_verbosity(self.db, expected, self.verbosity),
            pretty_type_with_verbosity(self.db, actual, self.verbosity)
        )
        .unwrap();
    }

    fn print_global_variable_type_mismatch(
        &self,
        buffer: &mut String,
        id: GlobalVariableId,
        expected: TypeExpectation,
        actual: Type,
    ) {
        let (name, range) = get_name_and_range(self.db, ModuleDefinitionId::GlobalVariable(id));
        let text = name.as_str().to_owned();
        writeln!(
            buffer,
            "{range:?} '{}': expected {} but got {}",
            ellipsize(text, 15),
            pretty_type_expectation_with_verbosity(self.db, expected, self.verbosity),
            pretty_type_with_verbosity(self.db, actual, self.verbosity)
        )
        .unwrap();
    }

    fn print_template_mismatch(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
        expected: TypeOrValueExpectation,
        actual: &String,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expected {} but got {actual}",
            ellipsize(text, 15),
            pretty_type_or_value_expectation_with_verbosity(self.db, expected, self.verbosity),
        )
        .unwrap();
    }

    fn print_template_count_mismatch(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentOrTypeId,
        expected: RangeInclusive<usize>,
        actual: usize,
    ) {
        let Some((range, text)) = self.get_ident_or_type_range_text(source_map, expression) else {
            return;
        };
        if expected.start == expected.last {
            writeln!(
                buffer,
                "{range:?} '{}': expected {} template arguments but got {actual}",
                ellipsize(text, 15),
                expected.start
            )
            .unwrap();
        } else {
            writeln!(
                buffer,
                "{range:?} '{}': expected {} to {} template arguments but got {actual}",
                ellipsize(text, 15),
                expected.start,
                expected.last,
            )
            .unwrap();
        }
    }

    fn print_no_constructor(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentExpressionId,
        parameters: &[Type],
        r#type: Type,
    ) {
        let Some((range, text)) = self.get_ident_range_text(source_map, expression) else {
            return;
        };
        if parameters.is_empty() {
            writeln!(
                buffer,
                "{range:?} '{}': no overload of constructor `{}` found that takes no arguments",
                ellipsize(text, 15),
                pretty_type(self.db, r#type),
            )
            .unwrap();
        } else {
            let parameters =
                join_display(parameters.iter().map(|parameter| {
                    pretty_type_with_verbosity(self.db, *parameter, self.verbosity)
                }));
            writeln!(
                buffer,
                "{range:?} '{}': no overload of constructor `{}` found for arguments of type ({parameters})",
                ellipsize(text, 15),
                pretty_type(self.db, r#type),
            )
            .unwrap();
        }
    }

    fn print_no_overload(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentExpressionId,
        parameters: &[Type],
        name: &Name,
    ) {
        let Some((range, text)) = self.get_ident_range_text(source_map, expression) else {
            return;
        };
        if parameters.is_empty() {
            writeln!(
                buffer,
                "{range:?} '{}': no overload of function `{}` found that takes no arguments",
                ellipsize(text, 15),
                name.as_str(),
            )
            .unwrap();
        } else {
            let parameters =
                join_display(parameters.iter().map(|parameter| {
                    pretty_type_with_verbosity(self.db, *parameter, self.verbosity)
                }));
            writeln!(
                buffer,
                "{range:?} '{}': no overload of function `{}` found for arguments of type ({parameters})",
                ellipsize(text, 15),
                name.as_str(),
            )
            .unwrap();
        }
    }

    fn print_cyclic_definition(
        &self,
        buffer: &mut String,
        definition: ModuleDefinitionId,
    ) {
        let (range, text) = self.get_definition_range_text(definition);
        let name = self.get_definition_name(definition);
        writeln!(
            buffer,
            "{range:?}: cyclic definition for {} `{}`",
            definition.kind(),
            name.map_or(text, |name| name.text().to_string())
        )
        .unwrap();
    }

    fn print_wgsl_error(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
        message: &str,
    ) {
        let node = match source_map.expression_to_source(expression) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        writeln!(buffer, "{range:?} '{}': {message}", ellipsize(text, 15)).unwrap();
    }

    fn print_wgsl_error_for_function(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentExpressionId,
        message: &str,
    ) {
        let node = match source_map.ident_expression_to_source(expression) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        writeln!(buffer, "{range:?} '{}': {message}", ellipsize(text, 15)).unwrap();
    }

    fn print_no_such_field(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
        name: &Name,
        r#type: Type,
    ) {
        let node = match source_map.expression_to_source(expression) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return,
        };
        let (range, text) = (
            node.parent().unwrap().text_range(),
            node.parent().unwrap().text().to_string().replace('\n', " "),
        );
        writeln!(
            buffer,
            "{range:?} '{}': no such field `{}` on type `{}`",
            ellipsize(text, 15),
            name.as_str(),
            pretty_type_with_verbosity(self.db, r#type, self.verbosity),
        )
        .unwrap();
    }

    fn print_array_access_invalid(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
        r#type: Type,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': cannot index into type {}",
            ellipsize(text, 15),
            pretty_type_with_verbosity(self.db, r#type, self.verbosity),
        )
        .unwrap();
    }

    fn print_unexpected_return_value(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        actual: Type,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': unexpected return value of type `{}` in function with no return type",
            ellipsize(text, 15),
            pretty_type_with_verbosity(self.db, actual, self.verbosity),
        )
        .unwrap();
    }

    fn print_function_call_argument_count_mismatch(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentExpressionId,
        n_actual: usize,
        n_expected: usize,
    ) {
        let Some((range, text)) = self.get_ident_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expected `{n_expected}` arguments, but received `{n_actual}`",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_function_call_missing(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': function call (arguments) is missing",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_function_returns_void(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': function returns void",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_invalid_address_of(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': cannot take the address of a vector component",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_unexpected_runtime_initializer(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': var initializer must be a const- or override-expression",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn get_ident_or_type_range_text(
        &self,
        source_map: &ExpressionSourceMap,
        expression: IdentOrTypeId,
    ) -> Option<(base_db::TextRange, String)> {
        match expression {
            IdentOrTypeId::Ident(expression) => self.get_ident_range_text(source_map, expression),
            IdentOrTypeId::Type(r#type) => self.get_type_range_text(source_map, r#type),
        }
    }

    fn print_missing_initializer(
        &self,
        source_map: &BodySourceMap,
        buffer: &mut String,
        statement: expression::StatementId,
    ) {
        let Some((range, text)) = self.get_statement_range_text(source_map, statement) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': declaration is missing initializer",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_not_a_constant_expression(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expression is not a const-expression",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn print_not_an_override_expression(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: expression::ExpressionId,
    ) {
        let Some((range, text)) = self.get_expression_range_text(source_map, expression) else {
            return;
        };
        writeln!(
            buffer,
            "{range:?} '{}': expression is not an override-expression",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn get_expression_range_text(
        &self,
        source_map: &ExpressionSourceMap,
        expression: expression::ExpressionId,
    ) -> Option<(base_db::TextRange, String)> {
        let node = match source_map.expression_to_source(expression) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return None,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        Some((range, text))
    }

    fn get_type_range_text(
        &self,
        source_map: &ExpressionSourceMap,
        r#type: TypeSpecifierId,
    ) -> Option<(base_db::TextRange, String)> {
        let node = match source_map.type_specifier_to_source(r#type) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return None,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        Some((range, text))
    }

    fn get_ident_range_text(
        &self,
        source_map: &ExpressionSourceMap,
        ident: IdentExpressionId,
    ) -> Option<(base_db::TextRange, String)> {
        let node = match source_map.ident_expression_to_source(ident) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return None,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        Some((range, text))
    }

    fn print_resolution_diagnostic(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentOrTypeId,
        diagnostic: &ResolutionDiagnostic,
    ) {
        let Some((range, text)) = self.get_ident_or_type_range_text(source_map, expression) else {
            return;
        };

        match diagnostic {
            ResolutionDiagnostic::UnresolvedName { name } => writeln!(
                buffer,
                "{range:?} '{}': `{}` not found in scope",
                ellipsize(text, 15),
                name.as_str()
            )
            .unwrap(),
            ResolutionDiagnostic::UnresolvedFile { package: _, path } => writeln!(
                buffer,
                "{range:?} '{}': could not find file for {path}",
                ellipsize(text, 15),
            )
            .unwrap(),
            ResolutionDiagnostic::UnresolvedPackage { name } => writeln!(
                buffer,
                "{range:?} '{}': package `{}` not found",
                ellipsize(text, 15),
                name.as_str()
            )
            .unwrap(),
            ResolutionDiagnostic::UnresolvedItem { file_id: _, name } => writeln!(
                buffer,
                "{range:?} '{}': `{}` not found in other file",
                ellipsize(text, 15),
                name.as_str()
            )
            .unwrap(),
            ResolutionDiagnostic::PrivateItem {
                name,
                visibility: _,
            } => writeln!(
                buffer,
                "{range:?} '{}': `{}` is private",
                ellipsize(text, 15),
                name.as_str()
            )
            .unwrap(),
            ResolutionDiagnostic::TooManySupers => writeln!(
                buffer,
                "{range:?} '{}': too many `super::`s",
                ellipsize(text, 15),
            )
            .unwrap(),
            ResolutionDiagnostic::DetachedFile => writeln!(
                buffer,
                "{range:?} '{}': current file is detached",
                ellipsize(text, 15),
            )
            .unwrap(),
            ResolutionDiagnostic::MissingName => writeln!(
                buffer,
                "{range:?} '{}': path is missing a name",
                ellipsize(text, 15),
            )
            .unwrap(),
            ResolutionDiagnostic::UnsupportedBuiltin { name } => writeln!(
                buffer,
                "{range:?} '{}': builtin type `{}` not yet supported in wgsl-analyzer",
                ellipsize(text, 15),
                name.as_str()
            )
            .unwrap(),
        }
    }

    fn print_missing_enable_extension(
        &self,
        source_map: &ExpressionSourceMap,
        buffer: &mut String,
        expression: IdentOrTypeId,
        extension: syntax::EnableExtension,
    ) {
        let Some((range, text)) = self.get_ident_or_type_range_text(source_map, expression) else {
            return;
        };

        writeln!(
            buffer,
            "{range:?} '{}': is missing enable extension `{extension}`",
            ellipsize(text, 15),
        )
        .unwrap();
    }

    fn get_statement_range_text(
        &self,
        source: &BodySourceMap,
        statement: expression::StatementId,
    ) -> Option<(base_db::TextRange, String)> {
        let node = match source.statement_to_source(statement) {
            Ok(sp) => sp.value.to_node(&self.root).syntax().clone(),
            Err(SyntheticSyntax) => return None,
        };
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        Some((range, text))
    }

    fn get_lookup_range_text(
        &self,
        lookup: impl Lookup<Data = impl HasSource> + Copy,
    ) -> (base_db::TextRange, String) {
        let node = lookup.lookup(self.db).ast_ptr(self.db).file_syntax(self.db);
        let (range, text) = (
            node.text_range(),
            node.text().to_string().replace('\n', " "),
        );
        (range, text)
    }

    pub fn get_definition_range_text(
        &self,
        definition: ModuleDefinitionId,
    ) -> (base_db::TextRange, String) {
        match definition {
            ModuleDefinitionId::Function(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::GlobalVariable(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::GlobalConstant(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::Override(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::Struct(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::TypeAlias(id) => self.get_lookup_range_text(id),
            ModuleDefinitionId::GlobalAssertStatement(id) => self.get_lookup_range_text(id),
        }
    }

    pub fn get_definition_name(
        &self,
        definition: ModuleDefinitionId,
    ) -> Option<ast::Name> {
        match definition {
            ModuleDefinitionId::Function(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
            ModuleDefinitionId::GlobalVariable(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
            ModuleDefinitionId::GlobalConstant(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
            ModuleDefinitionId::GlobalAssertStatement(_) => None,
            ModuleDefinitionId::Override(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
            ModuleDefinitionId::Struct(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
            ModuleDefinitionId::TypeAlias(id) => id
                .lookup(self.db)
                .ast_ptr(self.db)
                .value
                .to_node(&self.root)
                .name(),
        }
    }
}

fn text_range_start(
    definition: ModuleDefinitionId,
    db: &TestDatabase,
) -> base_db::TextSize {
    match definition {
        ModuleDefinitionId::Function(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::GlobalConstant(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::GlobalVariable(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::Override(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::GlobalAssertStatement(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::Struct(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
        ModuleDefinitionId::TypeAlias(item) => item
            .lookup(db)
            .source(db)
            .value
            .syntax()
            .text_range()
            .start(),
    }
}

fn ellipsize(
    mut text: String,
    max_length: usize,
) -> String {
    if text.len() <= max_length {
        return text;
    }
    const ELLIPSIS: &str = "...";
    let e_length = ELLIPSIS.len();
    #[expect(clippy::integer_division, reason = "precision loss is not a concern")]
    let mut prefix_length = (max_length - e_length) / 2;
    while !text.is_char_boundary(prefix_length) {
        prefix_length += 1;
    }
    let mut suffix_length = max_length - e_length - prefix_length;
    while !text.is_char_boundary(text.len() - suffix_length) {
        suffix_length += 1;
    }
    text.replace_range(prefix_length..text.len() - suffix_length, ELLIPSIS);
    text
}

#[expect(clippy::semicolon_if_nothing_returned, reason = "wrapper")]
fn check_infer(
    wa_fixture: &str,
    expect: Expect,
) {
    check_infer_with_verbosity(TypeVerbosity::Full, wa_fixture, expect)
}

#[expect(clippy::needless_pass_by_value, reason = "matches expect! macro")]
fn check_infer_with_verbosity(
    verbosity: TypeVerbosity,
    wa_fixture: &str,
    expect: Expect,
) {
    let mut actual = infer(verbosity, wa_fixture);
    actual.push('\n');
    expect.assert_eq(&actual);
}

fn join_display<I, T>(iter: I) -> String
where
    I: IntoIterator<Item = T>,
    T: std::fmt::Display,
{
    iter.into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
