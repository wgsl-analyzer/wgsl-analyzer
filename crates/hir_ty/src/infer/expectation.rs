use wgsl_types::syntax::{Enumerant, EnumerantKind};

use crate::ty::{ScalarType, Type, TypeKind};

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TypeExpectation {
    Exact(Type),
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
        db: &dyn crate::db::HirDatabase,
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
