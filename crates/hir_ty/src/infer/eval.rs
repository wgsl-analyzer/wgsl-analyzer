use std::collections::VecDeque;

use base_db::Intern as _;
use hir_def::{
    expression::{BinaryOperation, Expression, ExpressionId, UnaryOperator},
    resolver::Resolver,
};
use wgsl_types::inst::Instance;

use crate::{
    diagnostics::InferenceDiagnosticKind,
    infer::{
        ExpressionOrType, InferenceResult,
        generics::{TemplateParameters, TypeOrValue},
        infer_expression::{ExpressionInferenceContext, Lowered},
    },
    ty::TypeKind,
};

impl<'db> ExpressionInferenceContext<'db> {
    /// Used for template checking.
    /// There, many expressions are guaranteed to evaluate to a type, or a scalar.
    /// For example, `array<f32, 3 + 5>`.
    /// `None` is returned for the "error" instance.
    fn eval_expression(
        &self,
        expression: ExpressionId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Instance {
        let instance: Instance = match &self.store[expression] {
            Expression::Missing => {
                return Instance::Unknown; // missing expression are a parser error
            },
            Expression::BinaryOperation {
                left_side,
                right_side,
                operation,
            } => self.eval_binary_op(*left_side, *right_side, *operation, resolver, result),
            Expression::UnaryOperator {
                expression,
                operator,
            } => self.eval_unary_op(*expression, *operator, resolver, result),
            #[expect(
                clippy::match_same_arms,
                reason = "TODO: const evaluation not implemented, see https://github.com/wgsl-analyzer/wgsl-analyzer/issues/670"
            )]
            Expression::Field {
                expression: _,
                name: _,
            }
            | Expression::Index {
                left_side: _,
                index: _,
            }
            | Expression::Call {
                ident_expression: _,
                arguments: _,
            }
            | Expression::IdentExpression(_) => {
                return Instance::Unknown;
            },
            Expression::Literal(literal) => Instance::Literal(*literal),
        };

        instance
    }

    #[expect(
        clippy::needless_pass_by_ref_mut,
        clippy::unused_self,
        clippy::missing_const_for_fn,
        reason = "TODO, see below"
    )]
    fn eval_binary_op(
        &self,
        _left: ExpressionId,
        _right: ExpressionId,
        _operation: BinaryOperation,
        _resolver: &Resolver<'_>,
        _result: &mut InferenceResult,
    ) -> Instance {
        // TODO: const evaluation not implemented
        // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/670
        // Implement according to `impl Eval for BinaryExpression` in wesl-rs
        Instance::Unknown
    }

    fn eval_unary_op(
        &self,
        expression: ExpressionId,
        operator: UnaryOperator,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Instance {
        let operator: wgsl_types::syntax::UnaryOperator = match operator {
            UnaryOperator::Negation => wgsl_types::syntax::UnaryOperator::Negation,
            UnaryOperator::LogicalNegation => wgsl_types::syntax::UnaryOperator::LogicalNegation,
            UnaryOperator::AddressOf => wgsl_types::syntax::UnaryOperator::AddressOf,
            UnaryOperator::Indirection => wgsl_types::syntax::UnaryOperator::Indirection,
            UnaryOperator::BitwiseComplement => {
                wgsl_types::syntax::UnaryOperator::BitwiseComplement
            },
        };

        // Copied from wesl-rs
        let operand = self.eval_expression(expression, resolver, result);
        if operator == wgsl_types::syntax::UnaryOperator::AddressOf {
            match operand.op_ref() {
                Ok(operand) => operand,
                Err(error) => {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::WgslError {
                            expression,
                            message: error.to_string(),
                        },
                    );
                    return Instance::Unknown;
                },
            }
        } else {
            match operand.loaded() {
                Ok(operand) => match wgsl_types::builtin::call_unary_op(operator, &operand) {
                    Ok(operand) => operand,
                    Err(error) => {
                        result.push_diagnostic(
                            self.store.store_source,
                            InferenceDiagnosticKind::WgslError {
                                expression,
                                message: error.to_string(),
                            },
                        );
                        return Instance::Unknown;
                    },
                },
                Err(error) => {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::WgslError {
                            expression,
                            message: error.to_string(),
                        },
                    );
                    return Instance::Unknown;
                },
            }
        }
    }

    pub fn evaluate_template_argument(
        &self,
        template_argument: ExpressionId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> TypeOrValue {
        match &self.store[template_argument] {
            Expression::IdentExpression(ident_expression) => {
                let resolved_type = self.lower_expression_or_type(
                    ExpressionOrType::Expression(template_argument),
                    &ident_expression.path,
                    &ident_expression.template_parameters,
                    resolver,
                    result,
                );
                match resolved_type {
                    Lowered::Type(r#type) => TypeOrValue::Type(r#type),
                    Lowered::ConstructibleTypeGenerator(_) => {
                        // Expressions like `foo<vec3>`, where one should be writing `foo<vec3<f32>>` or `foo<vec3f>`
                        result.push_diagnostic(
                            self.store.store_source,
                            InferenceDiagnosticKind::MissingTemplateArgument {
                                expression: ExpressionOrType::Expression(template_argument),
                            },
                        );
                        TypeOrValue::Type(TypeKind::Error.intern(self.db))
                    },
                    Lowered::Enumerant(enumerant) => TypeOrValue::Enumerant(enumerant),
                    Lowered::Function(_) | Lowered::BuiltinFunction(_, _) => {
                        // Expressions like `foo<another_function>`, where one should be writing `foo<another_function()>`
                        result.push_diagnostic(
                            self.store.store_source,
                            InferenceDiagnosticKind::FunctionCallMissing {
                                expression: template_argument,
                            },
                        );
                        TypeOrValue::Type(TypeKind::Error.intern(self.db))
                    },
                    Lowered::GlobalConstant(_)
                    | Lowered::GlobalVariable(_)
                    | Lowered::Override(_)
                    | Lowered::Local(_) => TypeOrValue::Instance(self.eval_expression(
                        template_argument,
                        resolver,
                        result,
                    )),
                    Lowered::BuiltinDeclaration(_, value) => TypeOrValue::Instance(value),
                }
            },
            Expression::Missing
            | Expression::BinaryOperation {
                left_side: _,
                right_side: _,
                operation: _,
            }
            | Expression::UnaryOperator {
                expression: _,
                operator: _,
            }
            | Expression::Field {
                expression: _,
                name: _,
            }
            | Expression::Call {
                ident_expression: _,
                arguments: _,
            }
            | Expression::Index {
                left_side: _,
                index: _,
            }
            | Expression::Literal(_) => {
                TypeOrValue::Instance(self.eval_expression(template_argument, resolver, result))
            },
        }
    }

    pub fn eval_template_args(
        &self,
        template_parameters: &[ExpressionId],
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> TemplateParameters {
        let template_parameters: VecDeque<_> = template_parameters
            .iter()
            .map(|argument| {
                (
                    self.evaluate_template_argument(*argument, resolver, result),
                    *argument,
                )
            })
            .collect();
        TemplateParameters::new(template_parameters)
    }
}
