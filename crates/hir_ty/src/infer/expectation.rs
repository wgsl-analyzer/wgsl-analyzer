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
    /// For the `var<immediate>` address space.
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
        if r#type.is_err(db) {
            return true;
        }
        match self {
            Self::Exact(expected_type) => {
                expected_type.kind(db) == TypeKind::Error
                    || r#type.is_convertible_to(expected_type, db)
            },
            Self::Constructible => r#type.is_constructible(db),
            Self::Storable => r#type.kind(db).is_storable(),
            Self::HostShareable => r#type.kind(db).is_host_shareable(db),
            Self::HandleType => {
                matches!(
                    r#type.kind(db),
                    TypeKind::Texture(_)
                        | TypeKind::Sampler(_)
                        | TypeKind::RayQuery(_)
                        | TypeKind::AccelerationStructure(_)
                )
            },
            Self::UniformBufferLayout => r#type.kind(db).is_uniform_buffer_aligned(db),
            Self::NoArrays => !r#type.kind(db).is_or_contains_array(db),
            Self::IntegerScalar => {
                matches!(
                    r#type.kind(db).unref(db).as_ref(),
                    TypeKind::Scalar(
                        ScalarType::I32 | ScalarType::U32 | ScalarType::I64 | ScalarType::U64,
                    )
                )
            },
            Self::IntegerIndex => {
                matches!(
                    r#type.kind(db).unref(db).as_ref(),
                    TypeKind::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::AbstractInt,)
                )
            },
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
        result: &mut InferenceResult,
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
        result: &mut InferenceResult,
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
