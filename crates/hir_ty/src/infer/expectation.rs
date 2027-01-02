use hir_def::{db::GlobalVariableId, type_specifier::ExpressionOrTypeId};
use wgsl_types::syntax::{Enumerant, EnumerantKind};

use crate::{
    db::HirDatabase,
    diagnostics::InferenceDiagnostic,
    infer::InferenceResult,
    ty::{ScalarType, Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TypeExpectation {
    Exact(Type),
    Constructible,
    Storable,
    HostShareable,
    HandleType,
    UniformBufferLayout,
    NoArrays,
    IntegerScalar,
    IntegerIndex,
    Any,
}

impl TypeExpectation {
    #[must_use]
    pub const fn from_type(r#type: Type) -> Self {
        Self::Exact(r#type)
    }

    pub fn matches(
        self,
        db: &dyn HirDatabase,
        r#type: Type,
    ) -> bool {
        // Avoid emitting duplicate errors
        if r#type.has_error(db) {
            return true;
        }
        match self {
            Self::Exact(expected_type) => {
                expected_type.has_error(db) || r#type.is_convertible_to(expected_type, db)
            },
            Self::Constructible => r#type.is_constructible(db),
            Self::Storable => r#type.is_storable(db),
            Self::HostShareable => r#type.is_host_shareable(db),
            Self::HandleType => r#type.is_handle(db),
            Self::UniformBufferLayout => r#type.is_uniform_buffer_aligned(db),
            Self::NoArrays => !r#type.is_or_contains_array(db),
            Self::IntegerScalar => r#type.is_integer_scalar(db),
            Self::IntegerIndex => r#type.is_integer_index(db),
            Self::Any => true,
        }
    }

    pub fn try_match(
        self,
        db: &dyn HirDatabase,
        r#type: Type,
    ) -> TypeExpectationResult {
        if self.matches(db, r#type) {
            TypeExpectationResult::Matched
        } else {
            TypeExpectationResult::Error {
                expected: self,
                actual: r#type,
            }
        }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum ValueExpectation {
    IntegerScalar,
    Any,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TypeOrValueExpectation {
    Type(TypeExpectation),
    Enumerant(EnumerantExpectation),
    Value(ValueExpectation),
    Any,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum EnumerantExpectation {
    Exact(Enumerant),
    Kind(EnumerantKind),
}

impl TypeOrValueExpectation {
    #[must_use]
    pub const fn from_type(r#type: Type) -> Self {
        Self::Type(TypeExpectation::Exact(r#type))
    }
}

pub enum TypeExpectationResult {
    Matched,
    Error {
        expected: TypeExpectation,
        actual: Type,
    },
}
impl TypeExpectationResult {
    #[must_use]
    pub const fn is_error(&self) -> bool {
        matches!(
            self,
            Self::Error {
                expected: _,
                actual: _
            }
        )
    }

    #[expect(clippy::return_self_not_must_use, reason = "returns self for chaining")]
    pub fn push_diagnostic(
        self,
        expression: ExpressionOrTypeId,
        result: &mut InferenceResult<'_>,
    ) -> Self {
        let Self::Error { expected, actual } = self else {
            return self;
        };
        match expression {
            ExpressionOrTypeId::Expression(id) => {
                result.push_diagnostic(InferenceDiagnostic::TypeMismatch {
                    expression: id,
                    expected,
                    actual,
                });
            },
            ExpressionOrTypeId::Type(id) => {
                result.push_diagnostic(InferenceDiagnostic::TypeSpecifierMismatch {
                    expression: id,
                    expected,
                    actual,
                });
            },
        }
        self
    }

    #[expect(clippy::return_self_not_must_use, reason = "returns self for chaining")]
    pub fn push_global_var_diagnostic(
        self,
        id: GlobalVariableId,
        result: &mut InferenceResult<'_>,
    ) -> Self {
        let Self::Error { expected, actual } = self else {
            return self;
        };
        result.push_diagnostic(InferenceDiagnostic::GlobalVariableTypeMismatch {
            variable: id,
            expected,
            actual,
        });
        self
    }
}
