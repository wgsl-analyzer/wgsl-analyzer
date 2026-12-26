use std::{fmt, range::RangeInclusive};

use base_db::Intern as _;

use crate::{
    db::HirDatabase,
    function::ResolvedFunctionId,
    ty::{ArrayType, BuiltinStruct, MatrixType, ScalarType, Type, TypeKind, VecSize, VectorType},
};

#[derive(PartialEq, Eq, Debug)]
pub struct DefaultTypes {
    pub error: Type,
    pub ray_desc: BuiltinStruct,
    pub ray_intersection: BuiltinStruct,
}

impl DefaultTypes {
    pub fn new(db: &dyn HirDatabase) -> Self {
        Self {
            error: TypeKind::Error.intern(db),
            ray_desc: BuiltinStruct {
                name: "RayDesc".to_owned(),
                fields: vec![
                    (
                        "flags".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "cull_mask".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "t_min".to_owned(),
                        TypeKind::Scalar(ScalarType::F32).intern(db),
                    ),
                    (
                        "t_max".to_owned(),
                        TypeKind::Scalar(ScalarType::F32).intern(db),
                    ),
                    (
                        "origin".to_owned(),
                        TypeKind::Vector(VectorType {
                            size: VecSize::Three,
                            component_type: TypeKind::Scalar(ScalarType::F32).intern(db),
                        })
                        .intern(db),
                    ),
                    (
                        "dir".to_owned(),
                        TypeKind::Vector(VectorType {
                            size: VecSize::Three,
                            component_type: TypeKind::Scalar(ScalarType::F32).intern(db),
                        })
                        .intern(db),
                    ),
                ],
            },
            ray_intersection: BuiltinStruct {
                name: "RayIntersection".to_owned(),
                fields: vec![
                    (
                        "kind".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    ("t".to_owned(), TypeKind::Scalar(ScalarType::F32).intern(db)),
                    (
                        "instance_custom_data".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "instance_index".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "sbt_record_offset".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "geometry_index".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "primitive_index".to_owned(),
                        TypeKind::Scalar(ScalarType::U32).intern(db),
                    ),
                    (
                        "barycentrics".to_owned(),
                        TypeKind::Vector(VectorType {
                            size: VecSize::Two,
                            component_type: TypeKind::Scalar(ScalarType::F32).intern(db),
                        })
                        .intern(db),
                    ),
                    (
                        "front_face".to_owned(),
                        TypeKind::Scalar(ScalarType::Bool).intern(db),
                    ),
                    (
                        "object_to_world".to_owned(),
                        TypeKind::Matrix(MatrixType {
                            columns: VecSize::Four,
                            rows: VecSize::Three,
                            inner: TypeKind::Scalar(ScalarType::F32).intern(db),
                        })
                        .intern(db),
                    ),
                    (
                        "world_to_object".to_owned(),
                        TypeKind::Matrix(MatrixType {
                            columns: VecSize::Four,
                            rows: VecSize::Three,
                            inner: TypeKind::Scalar(ScalarType::F32).intern(db),
                        })
                        .intern(db),
                    ),
                ],
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConstructibleTypeGenerator {
    Vector(VectorType),
    Matrix(MatrixType),
    Array(ArrayType),
}

impl ConstructibleTypeGenerator {
    #[must_use]
    pub fn expected_template_count(&self) -> RangeInclusive<usize> {
        match self {
            Self::Vector(_) | Self::Matrix(_) => RangeInclusive::from(1..=1),
            Self::Array(_) => RangeInclusive::from(1..=2),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum LoweredKind {
    Type,
    TypeGenerator,
    Function,
    Constant,
    Variable,
    Override,
    Local,
    Enumerant,
    Error,
}

impl std::fmt::Display for LoweredKind {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::Type => write!(f, "type"),
            Self::TypeGenerator => write!(f, "type generator"),
            Self::Function => write!(f, "function"),
            Self::Constant => write!(f, "constant"),
            Self::Variable => write!(f, "variable"),
            Self::Override => write!(f, "override"),
            Self::Local => write!(f, "local variable"),
            Self::Enumerant => write!(f, "enumerant"),
            Self::Error => write!(f, "[error]"),
        }
    }
}

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum ResolvedCall {
    Function(ResolvedFunctionId),
    OtherTypeInitializer(Type),
}
