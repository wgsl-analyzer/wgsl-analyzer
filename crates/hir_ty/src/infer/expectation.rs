use wgsl_types::syntax::EnumerantKind;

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
    ) -> Result<(), ()> {
        // Avoid emitting duplicate errors
        if r#type.is_err(db) {
            return Ok(());
        }
        match self {
            Self::Exact(expected_type) => {
                if expected_type.kind(db) == TypeKind::Error
                    || r#type.is_convertible_to(expected_type, db)
                {
                    Ok(())
                } else {
                    Err(())
                }
            },
            Self::IntegerScalar => {
                if let TypeKind::Scalar(
                    ScalarType::I32 | ScalarType::U32 | ScalarType::I64 | ScalarType::U64,
                ) = r#type.kind(db).unref(db).as_ref()
                {
                    Ok(())
                } else {
                    Err(())
                }
            },
            Self::IntegerIndex => {
                if let TypeKind::Scalar(
                    ScalarType::I32 | ScalarType::U32 | ScalarType::AbstractInt,
                ) = r#type.kind(db).unref(db).as_ref()
                {
                    Ok(())
                } else {
                    Err(())
                }
            },
            Self::Any => Ok(()),
        }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum ValueExpectation {
    IntegerScalar,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TypeOrValueExpectation {
    Type(TypeExpectation),
    Enumerant(EnumerantKind),
    Value(ValueExpectation),
    Any,
}

impl TypeOrValueExpectation {
    #[must_use]
    pub const fn from_type(r#type: Type) -> Self {
        Self::Type(TypeExpectation::Exact(r#type))
    }
}
