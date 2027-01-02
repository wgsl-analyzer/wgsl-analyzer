use std::{collections::VecDeque, range::RangeInclusive};

use hir_def::{expression::ExpressionId, type_specifier::IdentOrTypeId};
use wgsl_types::{Instance, syntax::Enumerant};

use crate::{diagnostics::InferenceDiagnostic, infer::InferenceResult, ty::Type};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TypeOrValue {
    Type(Type),
    Instance(Instance),
    Enumerant(Enumerant),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateParameters {
    inner: VecDeque<(TypeOrValue, ExpressionId)>,
    length: usize,
}

impl TemplateParameters {
    #[must_use]
    pub fn new(inner: VecDeque<(TypeOrValue, ExpressionId)>) -> Self {
        let length = inner.len();
        Self { inner, length }
    }

    #[must_use]
    pub fn has_next(&self) -> bool {
        !self.inner.is_empty()
    }

    #[must_use]
    pub fn take_next(&mut self) -> Option<(TypeOrValue, ExpressionId)> {
        self.inner.pop_front()
    }

    pub(crate) const fn len(&self) -> usize {
        self.length
    }

    pub(crate) fn expect_no_template(
        &self,
        result: &mut InferenceResult<'_>,
    ) {
        if self.len() == 0 {
            return;
        }
        let mut iter = self.clone();
        while let Some((_, template_expression)) = iter.take_next() {
            result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument {
                expression: template_expression,
            });
        }
    }

    pub(crate) fn expect_n_templates(
        &self,
        expression: IdentOrTypeId,
        expected: RangeInclusive<usize>,
        result: &mut InferenceResult<'_>,
    ) {
        if self.len() < expected.start {
            result.push_diagnostic(InferenceDiagnostic::TemplateCountMismatch {
                expression,
                expected,
                actual: self.len(),
            });
        } else if self.len() > expected.last {
            result.push_diagnostic(InferenceDiagnostic::TemplateCountMismatch {
                expression,
                expected,
                actual: self.len(),
            });
            let mut template = self.clone();
            for _ in expected {
                std::mem::drop(template.take_next());
            }
            while let Some((_, template_expression)) = template.take_next() {
                result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument {
                    expression: template_expression,
                });
            }
        }
    }
}
