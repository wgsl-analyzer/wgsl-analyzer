use std::collections::VecDeque;

use hir_def::expression::ExpressionId;
use wgsl_types::{Instance, syntax::Enumerant};

use crate::ty::Type;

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
}
