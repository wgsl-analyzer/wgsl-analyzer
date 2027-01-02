pub mod pretty;

use std::{borrow::Cow, fmt, hash, num::NonZeroU32};

use base_db::{Intern as _, Lookup as _, impl_intern_key, impl_intern_lookup};
use either::Either;
use hir_def::{
    db::StructId, expression::ExpressionId, expression_store::ExpressionStore, item_tree::Name,
    signature::StructSignature,
};
use wgsl_types::{
    inst::LiteralInstance,
    syntax::{AccessMode, AddressSpace, TexelFormat},
    tplt::AccelerationStructureTags,
    ty::SamplerType,
};

use crate::{
    db::HirDatabase, infer::StructInference, layout::StructLayout, ty::pretty::pretty_type,
};
impl_intern_key!(Type, TypeKind);
impl_intern_lookup!(Type, TypeKind);

impl<'db> Type {
    pub fn kind(
        self,
        db: &'db dyn HirDatabase,
    ) -> TypeKind {
        self.lookup(db).clone()
    }

    pub fn has_error(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.lookup(db) {
            TypeKind::Error => true,
            TypeKind::Scalar(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Sampler(_) => false,
            TypeKind::Atomic(atomic_type) => atomic_type.inner.has_error(db),
            TypeKind::Vector(vector_type) => vector_type.component_type.has_error(db),
            TypeKind::Matrix(matrix_type) => matrix_type.inner.has_error(db),
            TypeKind::Array(array_type) => array_type.inner.has_error(db),
            TypeKind::Reference(reference) => reference.inner.has_error(db),
            TypeKind::Pointer(pointer) => pointer.inner.has_error(db),
        }
    }

    pub fn is_convertible_to(
        self,
        r#type: Self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        conversion_rank(&self.kind(db), &r#type.kind(db), db).is_some()
    }

    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// The type T is the concretization of type S if:
    /// - T is concrete, and
    /// - T is not a reference type, and
    /// - ConversionRank(S, T) is finite, and
    /// - For any other non-reference type T2, ConversionRank(S, T2) > ConversionRank(S, T).
    ///
    /// The concretization of a value e of type T is the value resulting from applying, to e, the
    /// feasible conversion that maps T to the concretization of T.
    ///
    /// Reference: <https://www.w3.org/TR/WGSL/#concretization>
    #[must_use]
    pub fn concretize(
        self,
        db: &'db dyn HirDatabase,
    ) -> Self {
        self.concretize_inner(db).unwrap_or(self)
    }

    /// Abstract types will be mapped to the corresponding default concrete type.
    fn concretize_inner(
        self,
        db: &'db dyn HirDatabase,
    ) -> Option<Self> {
        Some(match self.kind(db) {
            TypeKind::Scalar(ScalarType::AbstractInt) => {
                TypeKind::Scalar(ScalarType::I32).intern(db)
            },
            TypeKind::Scalar(ScalarType::AbstractFloat) => {
                TypeKind::Scalar(ScalarType::F32).intern(db)
            },
            TypeKind::Array(ArrayType {
                inner,
                binding_array,
                size,
            }) => TypeKind::Array(ArrayType {
                inner: inner.concretize_inner(db)?,
                binding_array,
                size,
            })
            .intern(db),
            TypeKind::Vector(VectorType {
                size,
                component_type,
            }) => TypeKind::Vector(VectorType {
                size,
                component_type: component_type.concretize_inner(db)?,
            })
            .intern(db),
            TypeKind::SwizzleView(swizzle_view) => {
                // `S` is a concrete scalar type
                debug_assert!(
                    swizzle_view.component_type.is_scalar(db),
                    "{}",
                    pretty_type(db, swizzle_view.component_type)
                );
                debug_assert!(
                    swizzle_view.component_type.is_concrete(db),
                    "{}",
                    pretty_type(db, swizzle_view.component_type)
                );
                TypeKind::Vector(VectorType {
                    size: swizzle_view.index_list.length,
                    component_type: swizzle_view.component_type,
                })
                .intern(db)
            },
            TypeKind::Matrix(MatrixType {
                columns,
                rows,
                inner,
            }) => TypeKind::Matrix(MatrixType {
                columns,
                rows,
                inner: inner.concretize_inner(db)?,
            })
            .intern(db),
            TypeKind::Reference(Reference {
                address_space: _,
                inner,
                access_mode: _,
            }) => {
                debug_assert!(inner.is_storable(db), "{}", pretty_type(db, inner));
                debug_assert!(inner.is_concrete(db), "{}", pretty_type(db, inner));
                return Some(inner);
            },
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Pointer(_) => return None,
        })
    }

    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// Apply the load rule.
    ///
    /// Reference: <https://www.w3.org/TR/WGSL/#load-rule>
    #[must_use]
    pub fn loaded(
        self,
        db: &'db dyn HirDatabase,
    ) -> Self {
        if let TypeKind::Reference(Reference {
            address_space: _,
            inner,
            access_mode: _,
        }) = self.kind(db)
        {
            debug_assert!(!matches!(inner.kind(db), TypeKind::Reference(_)));
            inner
        } else {
            self
        }
    }
}
#[salsa::tracked]
impl<'db> Type {
    #[salsa::tracked(returns(copy), cycle_result = |_, _, _| false)]
    pub fn is_constructible(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        #[expect(clippy::match_same_arms, reason = "document naga behavior")]
        match self.kind(db) {
            TypeKind::Error | TypeKind::Scalar(_) | TypeKind::Vector(_) | TypeKind::Matrix(_) => {
                true
            },
            TypeKind::Struct(struct_id) => StructInference::of(db, struct_id)
                .fields
                .iter()
                .all(|(_, field_type)| field_type.is_constructible(db)),
            TypeKind::BuiltinStruct(builtin_struct) => {
                // This implementation matches naga.
                // Builtin structs like __atomic_compare_exchange_result are "not constructible" because they are impossible to write in source code.
                // The reason is that two underscores "__" may not begin an identifier.
                builtin_struct
                    .fields
                    .iter()
                    .all(|(_, field_type)| field_type.is_constructible(db))
            },
            TypeKind::Array(array_type) => array_type.is_constructible(db),

            // Apparently naga says this is a constructible type. Which is cursed.
            // https://github.com/gfx-rs/wgpu/blob/96878e1bcb9f409bd60ef4bebe52e9018a1861aa/naga/src/valid/type.rs#L979-L991
            TypeKind::RayQuery(_) => true,
            TypeKind::Atomic(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::AccelerationStructure(_) => false,
        }
    }

    pub fn is_fixed_size_buffer(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Array(ArrayType {
                inner: _,
                binding_array: true,
                size: ArraySize::Fixed(_)
            })
        )
    }

    pub fn is_or_contains_array(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Array(_) => true,
            TypeKind::Struct(r#struct) => StructInference::of(db, r#struct)
                .fields
                .iter()
                .any(|(_, r#type)| r#type.is_or_contains_array(db)),
            TypeKind::BuiltinStruct(builtin_struct) => builtin_struct
                .fields
                .iter()
                .any(|(_, r#type)| r#type.is_or_contains_array(db)),
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Pointer(_) => false,
        }
    }

    pub fn is_host_shareable(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Scalar(scalar) => scalar.is_numeric(),
            TypeKind::Vector(vec) => vec.component_type.is_numeric_scalar(db),
            // Error types are treated as optimistically compatible to avoid
            // irrelevant diagnostics (for example, when a struct is not yet defined).
            TypeKind::Matrix(_) | TypeKind::Atomic(_) | TypeKind::Error => true,
            TypeKind::Array(array) => array.inner.is_host_shareable(db),
            TypeKind::Struct(r#struct) => StructInference::of(db, r#struct)
                .fields
                .iter()
                .all(|(_, r#type)| r#type.is_host_shareable(db)),
            TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_) => false,
        }
    }

    /// Checks if arrays and struct members are 16 byte aligned.
    /// Used when `uniform_buffer_standard_layout` is not supported <https://www.w3.org/TR/WGSL/#language_extension-uniform_buffer_standard_layout>.
    pub fn is_uniform_buffer_aligned(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Array(array) => {
                let Some(inner_alignment) = array.inner.align_of(db) else {
                    return false;
                };
                let is_aligned = inner_alignment % 16 == 0;
                is_aligned && array.inner.is_uniform_buffer_aligned(db)
            },
            TypeKind::Struct(r#struct) => {
                let Some(layout) = StructLayout::of(db, r#struct) else {
                    return false;
                };

                let inner = StructInference::of(db, r#struct);
                inner.fields.iter().all(|(field_id, r#type)| {
                    let has_required_align_of = match r#type.kind(db) {
                        TypeKind::Array(_) | TypeKind::Struct(_) => {
                            layout.fields[field_id].align % 16 == 0
                        },
                        TypeKind::Scalar(_)
                        | TypeKind::Vector(_)
                        | TypeKind::Matrix(_)
                        | TypeKind::Atomic(_)
                        | TypeKind::Error
                        | TypeKind::BuiltinStruct(_)
                        | TypeKind::Texture(_)
                        | TypeKind::Sampler(_)
                        | TypeKind::Reference(_)
                        | TypeKind::Pointer(_)
                        | TypeKind::SwizzleView(_)
                        | TypeKind::RayQuery(_)
                        | TypeKind::AccelerationStructure(_) => true,
                    };

                    // When all structs are 16 byte aligned, then their size is also a multiple of 16
                    // Struct size is defined as `roundUp(AlignOf(S), justPastLastMember)`
                    // Therefore, the element after a struct will have an offset that is a multiple of 16

                    has_required_align_of && r#type.is_uniform_buffer_aligned(db)
                })
            },
            TypeKind::Scalar(_)
            | TypeKind::Vector(_)
            | TypeKind::Matrix(_)
            | TypeKind::Atomic(_)
            | TypeKind::Error
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_) => true,
        }
    }

    #[must_use]
    pub fn is_scalar(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(self.kind(db), TypeKind::Scalar(_))
    }

    #[must_use]
    pub fn is_integer_scalar(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::I64 | ScalarType::U64)
        )
    }

    #[must_use]
    pub fn is_integer_index(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::AbstractInt)
        )
    }

    #[must_use]
    pub fn is_handle(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Texture(_)
                | TypeKind::Sampler(_)
                | TypeKind::RayQuery(_)
                | TypeKind::AccelerationStructure(_)
        )
    }

    #[must_use]
    pub fn is_storable(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Scalar(_)
                | TypeKind::Vector(_)
                | TypeKind::Matrix(_)
                | TypeKind::Atomic(_)
                | TypeKind::Array(_)
                | TypeKind::Struct(_)
                | TypeKind::BuiltinStruct(_)
                | TypeKind::Texture(_)
                | TypeKind::Sampler(_)
                | TypeKind::RayQuery(_)
                | TypeKind::AccelerationStructure(_)
                | TypeKind::Error
        )
    }

    #[must_use]
    pub fn is_concrete(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        !self.is_abstract(db)
    }

    pub fn unref(
        &self,
        db: &'db dyn HirDatabase,
    ) -> Cow<'_, Self> {
        match self.kind(db) {
            TypeKind::Reference(reference) => Cow::Owned(reference.inner),
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Array(_)
            | TypeKind::Texture(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Sampler(_)
            | TypeKind::Pointer(_) => Cow::Borrowed(self),
        }
    }

    #[must_use]
    pub fn is_numeric_scalar(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Scalar(scalar) => scalar.is_numeric(),
            // be optimistic about errors
            TypeKind::Error => true,
            TypeKind::Atomic(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Array(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Pointer(_) => false,
        }
    }

    /// The index expression must be of integer scalar type.
    #[must_use]
    pub fn is_index(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Scalar(scalar) => scalar.is_index(),
            // be optimistic about errors
            TypeKind::Error => true,
            TypeKind::Atomic(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Struct(_)
            | TypeKind::Array(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Pointer(_) => false,
        }
    }

    #[must_use]
    pub fn is_abstract(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Scalar(ScalarType::AbstractInt | ScalarType::AbstractFloat) => true,
            TypeKind::Array(ArrayType {
                inner,
                binding_array: _,
                size: _,
            })
            | TypeKind::Vector(VectorType {
                component_type: inner,
                size: _,
            })
            | TypeKind::Matrix(MatrixType {
                inner,
                columns: _,
                rows: _,
            }) => inner.is_abstract(db),
            TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)
            | TypeKind::SwizzleView(_) // S is a concrete scalar type
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_)
            | TypeKind::Error => false,
        }
    }

    #[must_use]
    pub fn is_plain(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(
            self.kind(db),
            TypeKind::Scalar(_)
                | TypeKind::Vector(_)
                | TypeKind::Matrix(_)
                | TypeKind::Atomic(_)
                | TypeKind::Array(_)
                | TypeKind::Struct(_)
                | TypeKind::BuiltinStruct(_)
        )
    }

    pub fn is_texture(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(self.kind(db), TypeKind::Texture(_))
    }

    pub fn is_sampler(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(self.kind(db), TypeKind::Sampler(_))
    }

    pub fn is_pointer(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        matches!(self.kind(db), TypeKind::Pointer(_))
    }

    pub fn contains_runtime_sized_array(
        self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Array(ArrayType {
                size: ArraySize::Dynamic,
                inner: _,
                binding_array: _,
            }) => true,
            TypeKind::Struct(r#struct) => StructInference::of(db, r#struct)
                .fields
                .iter()
                .any(|(_, r#type)| r#type.contains_runtime_sized_array(db)),
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Array(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_) => false,
        }
    }

    pub fn contains_struct(
        self,
        db: &'db dyn HirDatabase,
        r#struct: StructId,
    ) -> bool {
        match self.kind(db) {
            TypeKind::Atomic(atomic) => atomic.inner.contains_struct(db, r#struct),
            TypeKind::Struct(id) => {
                if id == r#struct {
                    return true;
                }
                StructInference::of(db, id)
                    .fields
                    .values()
                    .any(|r#type| r#type.contains_struct(db, r#struct))
            },
            TypeKind::BuiltinStruct(BuiltinStruct { name: _, fields }) => fields
                .iter()
                .any(|(_, r#type)| r#type.contains_struct(db, r#struct)),
            TypeKind::Array(array) => array.inner.contains_struct(db, r#struct),
            TypeKind::Reference(reference) => reference.inner.contains_struct(db, r#struct),
            TypeKind::Pointer(pointer) => pointer.inner.contains_struct(db, r#struct),
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Sampler(_)
            | TypeKind::Texture(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::RayQuery(_) => false,
        }
    }
}

/// A struct type returned by builtin functions.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BuiltinStruct {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Error,
    Scalar(ScalarType),
    Atomic(AtomicType),
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#vector-types>
    Vector(VectorType),
    Matrix(MatrixType),
    Struct(StructId),
    BuiltinStruct(BuiltinStruct),
    Array(ArrayType),
    Texture(TextureType),
    Sampler(SamplerType),
    Reference(Reference),
    Pointer(Pointer),
    SwizzleView(SwizzleView),
    AccelerationStructure(Option<AccelerationStructureTags>),
    RayQuery(Option<AccelerationStructureTags>),
}

impl hash::Hash for TypeKind {
    fn hash<Hasher>(
        &self,
        state: &mut Hasher,
    ) where
        Hasher: hash::Hasher,
    {
        core::mem::discriminant(self).hash(state);
    }
}

/// Implements the [conversion rank algorithm](https://www.w3.org/TR/WGSL/#conversion-rank)
/// Taken from wesl-rs.
fn conversion_rank(
    ty1: &TypeKind,
    ty2: &TypeKind,
    db: &dyn HirDatabase,
) -> Option<u32> {
    // reference: <https://www.w3.org/TR/WGSL/#conversion-rank>
    match (ty1, ty2) {
        (_, _) if ty1 == ty2 => Some(0),
        (
            TypeKind::Reference(Reference {
                inner: ty1,
                access_mode: AccessMode::Read | AccessMode::ReadWrite,
                address_space: _,
            }),
            ty2,
        ) if &ty1.kind(db) == ty2 => Some(0),
        (
            TypeKind::Scalar(ScalarType::AbstractInt),
            TypeKind::Scalar(ScalarType::AbstractFloat),
        ) => Some(5),
        (TypeKind::Scalar(ScalarType::AbstractInt), TypeKind::Scalar(ScalarType::I32)) => Some(3),
        (TypeKind::Scalar(ScalarType::AbstractInt), TypeKind::Scalar(ScalarType::U32)) => Some(4),
        (TypeKind::Scalar(ScalarType::AbstractInt), TypeKind::Scalar(ScalarType::F32)) => Some(6),
        (TypeKind::Scalar(ScalarType::AbstractInt), TypeKind::Scalar(ScalarType::F16)) => Some(7),
        (TypeKind::Scalar(ScalarType::AbstractFloat), TypeKind::Scalar(ScalarType::F32)) => Some(1),
        (TypeKind::Scalar(ScalarType::AbstractFloat), TypeKind::Scalar(ScalarType::F16)) => Some(2),
        (TypeKind::Struct(_), TypeKind::Struct(_)) => {
            // TODO: special consideration for frexp and modf for correctness
            // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/680
            // https://github.com/wgsl-tooling-wg/wesl-rs/blob/fea56c869ba2ee8825b7b06e4d9d0d2876b2bc77/crates/wgsl-types/src/conv.rs#L312
            None
        },
        (
            TypeKind::Array(ArrayType {
                inner: ty1,
                size: n1,
                binding_array: _,
            }),
            TypeKind::Array(ArrayType {
                inner: ty2,
                size: n2,
                binding_array: _,
            }),
        ) if n1 == n2 => conversion_rank(&ty1.kind(db), &ty2.kind(db), db),
        (
            TypeKind::Vector(VectorType {
                size: n1,
                component_type: ty1,
            }),
            TypeKind::Vector(VectorType {
                size: n2,
                component_type: ty2,
            }),
        ) if n1 == n2 => conversion_rank(&ty1.kind(db), &ty2.kind(db), db),
        // Apply the Swizzle View Load Rule to load a vector value from a swizzle view.
        // https://www.w3.org/TR/WGSL/#swizzle-view-load-rule
        (
            TypeKind::SwizzleView(SwizzleView {
                address_space,
                component_type: ty1,
                vector_size,
                index_list: IndexList { indices, length },
            }),
            TypeKind::Vector(VectorType {
                size: n2,
                component_type: ty2,
            }),
        ) if length == n2 && ty1.kind(db) == ty2.kind(db) => Some(0),
        (
            TypeKind::Matrix(MatrixType {
                columns: c1,
                rows: r1,
                inner: ty1,
            }),
            TypeKind::Matrix(MatrixType {
                columns: c2,
                rows: r2,
                inner: ty2,
            }),
        ) if c1 == c2 && r1 == r2 => conversion_rank(&ty1.kind(db), &ty2.kind(db), db),
        // optimistically assume that whatever went wrong, the intention was for it to work
        // prevents extra diagnostics from being emitted
        (TypeKind::Error, _) | (_, TypeKind::Error) => Some(0),
        _ => None,
    }
}

/// The scalar types are [`bool`], [`AbstractInt`], [`AbstractFloat`], [`i32`], [`u32`], [`f32`], and [`f16`].
///
/// <https://www.w3.org/TR/WGSL/#scalar-types>
///
/// [`bool`]: <https://www.w3.org/TR/WGSL/#bool>
/// [`AbstractInt`]: <https://www.w3.org/TR/WGSL/#abstractint>
/// [`AbstractFloat`]: <https://www.w3.org/TR/WGSL/#abstractfloat>
/// [`i32`]: <https://www.w3.org/TR/WGSL/#i32>
/// [`u32`]: <https://www.w3.org/TR/WGSL/#u32>
/// [`f32`]: <https://www.w3.org/TR/WGSL/#f32>
/// [`f16`]: <https://www.w3.org/TR/WGSL/#f16>
#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum ScalarType {
    /// <https://www.w3.org/TR/WGSL/#bool>
    Bool,
    /// <https://www.w3.org/TR/WGSL/#abstractint>
    AbstractInt,
    /// <https://www.w3.org/TR/WGSL/#abstractfloat>
    AbstractFloat,
    /// <https://www.w3.org/TR/WGSL/#i32>
    I32,
    /// <https://www.w3.org/TR/WGSL/#u32>
    U32,
    /// <https://www.w3.org/TR/WGSL/#f32>
    F32,
    /// <https://www.w3.org/TR/WGSL/#f16>
    F16,
    // SHADER_INT64
    I64,
    U64,
    // wgpu_f64
    F64,
}

impl ScalarType {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::AbstractInt => "__abstract_int",
            Self::AbstractFloat => "__abstract_float",
            Self::I32 => "i32",
            Self::U32 => "u32",
            Self::F32 => "f32",
            Self::F16 => "f16",
            Self::F64 => "f64",
            Self::I64 => "i64",
            Self::U64 => "u64",
        }
    }

    #[must_use]
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// The numeric scalar types are [`AbstractInt`], [`AbstractFloat`], [`i32`], [`u32`], [`f32`], and [`f16`].
    ///
    /// Reference: <https://www.w3.org/TR/WGSL/#numeric-scalar>
    ///
    /// [`AbstractInt`]: <https://www.w3.org/TR/WGSL/#abstractint>
    /// [`AbstractFloat`]: <https://www.w3.org/TR/WGSL/#abstractfloat>
    /// [`i32`]: <https://www.w3.org/TR/WGSL/#i32>
    /// [`u32`]: <https://www.w3.org/TR/WGSL/#u32>
    /// [`f32`]: <https://www.w3.org/TR/WGSL/#f32>
    /// [`f16`]: <https://www.w3.org/TR/WGSL/#f16>
    pub const fn is_numeric(self) -> bool {
        matches!(
            self,
            Self::AbstractInt
                | Self::AbstractFloat
                | Self::I32
                | Self::U32
                | Self::F32
                | Self::F16
                | Self::I64
                | Self::U64
                | Self::F64
        )
    }

    #[must_use]
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// The integer scalar types are [`AbstractInt`], [`i32`], and [`u32`].
    ///
    /// Reference: <https://www.w3.org/TR/WGSL/#integer-scalar>
    ///
    /// [`AbstractInt`]: <https://www.w3.org/TR/WGSL/#abstractint>
    /// [`i32`]: <https://www.w3.org/TR/WGSL/#i32>
    /// [`u32`]: <https://www.w3.org/TR/WGSL/#u32>
    pub const fn is_integer(self) -> bool {
        matches!(
            self,
            Self::AbstractInt | Self::I32 | Self::U32 | Self::I64 | Self::U64
        )
    }

    #[must_use]
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// The collection index types are [`AbstractInt`], [`i32`], and [`u32`].
    ///
    /// Reference: <https://www.w3.org/TR/WGSL/#vector-single-component>
    ///
    /// [`AbstractInt`]: <https://www.w3.org/TR/WGSL/#abstractint>
    /// [`i32`]: <https://www.w3.org/TR/WGSL/#i32>
    /// [`u32`]: <https://www.w3.org/TR/WGSL/#u32>
    pub const fn is_index(self) -> bool {
        matches!(self, Self::AbstractInt | Self::I32 | Self::U32)
    }
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
/// N must be in {2, 3, 4}.
///
/// <https://www.w3.org/TR/WGSL/#vector-types>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VecSize {
    Two,
    Three,
    Four,
}

impl TryFrom<u8> for VecSize {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            _ => return Err(()),
        })
    }
}

impl fmt::Display for VecSize {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::Two => formatter.write_str("2"),
            Self::Three => formatter.write_str("3"),
            Self::Four => formatter.write_str("4"),
        }
    }
}

impl VecSize {
    /// Get the dimensionality of the vector (can be `2`, `3`, or `4`) as a [`u8`].
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }

    /// Get the dimensionality of the vector (can be `2`, `3`, or `4`) as a [`usize`].
    #[must_use]
    pub const fn as_usize(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
/// A vector is a grouped sequence of 2, 3, or 4 [scalar](https://www.w3.org/TR/WGSL/#scalar) components.
///
/// Reference: [6.2.6. Vector Types](https://www.w3.org/TR/WGSL/#vector-types)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VectorType {
    /// N must be in {2, 3, 4}
    pub size: VecSize,
    /// T must be one of the [scalar types](https://www.w3.org/TR/WGSL/#scalar).
    pub component_type: Type,
}

impl VectorType {
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self.size {
            VecSize::Two => "vec2",
            VecSize::Three => "vec3",
            VecSize::Four => "vec4",
        }
    }
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
/// A matrix is a grouped sequence of 2, 3, or 4 floating point vectors.
///
/// Reference: [6.2.7. Matrix Types](https://www.w3.org/TR/WGSL/#matrix-types)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MatrixType {
    pub columns: VecSize,
    pub rows: VecSize,
    /// Must be [`f32`], [`f16`], or [`AbstractFloat`]
    ///
    /// [`f32`]: <https://www.w3.org/TR/WGSL/#f32>
    /// [`f16`]: <https://www.w3.org/TR/WGSL/#f16>
    /// [`AbstractFloat`]: <https://www.w3.org/TR/WGSL/#abstractfloat>
    pub inner: Type,
}

impl MatrixType {
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match (self.columns, self.rows) {
            (VecSize::Two, VecSize::Two) => "mat2x2",
            (VecSize::Two, VecSize::Three) => "mat2x3",
            (VecSize::Two, VecSize::Four) => "mat2x4",
            (VecSize::Three, VecSize::Two) => "mat3x2",
            (VecSize::Three, VecSize::Three) => "mat3x3",
            (VecSize::Three, VecSize::Four) => "mat3x4",
            (VecSize::Four, VecSize::Two) => "mat4x2",
            (VecSize::Four, VecSize::Three) => "mat4x3",
            (VecSize::Four, VecSize::Four) => "mat4x4",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AtomicType {
    pub inner: Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArrayType {
    pub inner: Type,
    pub binding_array: bool,
    pub size: ArraySize,
}

impl<'db> ArrayType {
    #[expect(clippy::unused_self, reason = "intended API")]
    #[must_use]
    pub const fn name(&self) -> &'static str {
        "array"
    }

    pub fn is_constructible(
        &self,
        db: &'db dyn HirDatabase,
    ) -> bool {
        self.size != ArraySize::Dynamic && self.inner.is_constructible(db)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArraySize {
    Fixed(Either<NonZeroU32, ExpressionId>),
    Dynamic,
}

impl ArraySize {
    pub const MAX: NonZeroU32 = NonZeroU32::MAX;
}

impl TryFrom<LiteralInstance> for ArraySize {
    type Error = ();

    fn try_from(value: LiteralInstance) -> Result<Self, Self::Error> {
        match value {
            LiteralInstance::I32(number) => u32::try_from(number)
                .and_then(NonZeroU32::try_from)
                .map_err(|_error| ())
                .map(Either::Left)
                .map(ArraySize::Fixed),
            LiteralInstance::U32(number) => NonZeroU32::try_from(number)
                .map_err(|_error| ())
                .map(Either::Left)
                .map(ArraySize::Fixed),
            LiteralInstance::AbstractInt(number) | LiteralInstance::I64(number) => {
                // skips handling array<E, 1li>() or array<E, 99999999999999999999999999>()
                u32::try_from(number)
                    .and_then(NonZeroU32::try_from)
                    .map_err(|_error| ())
                    .map(Either::Left)
                    .map(ArraySize::Fixed)
            },
            LiteralInstance::U64(number) => u32::try_from(number)
                .and_then(NonZeroU32::try_from)
                .map_err(|_error| ())
                .map(Either::Left)
                .map(ArraySize::Fixed),
            LiteralInstance::Bool(_)
            | LiteralInstance::AbstractFloat(_)
            | LiteralInstance::F32(_)
            | LiteralInstance::F16(_)
            | LiteralInstance::F64(_) => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pointer {
    pub address_space: AddressSpace,
    pub inner: Type,
    pub access_mode: AccessMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reference {
    pub address_space: AddressSpace,
    pub inner: Type,
    pub access_mode: AccessMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextureType {
    pub kind: TextureKind,
    pub dimension: TextureDimensionality,
    pub arrayed: bool,
    pub multisampled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TextureKind {
    Sampled(Type),
    Storage(TexelFormat, AccessMode),
    Depth,
    External,
}

impl<'db> TextureKind {
    pub fn from_sampled(
        sampled: wgsl_types::syntax::SampledType,
        db: &'db dyn HirDatabase,
    ) -> Self {
        match sampled {
            wgsl_types::syntax::SampledType::I32 => {
                Self::Sampled(TypeKind::Scalar(ScalarType::I32).intern(db))
            },
            wgsl_types::syntax::SampledType::U32 => {
                Self::Sampled(TypeKind::Scalar(ScalarType::U32).intern(db))
            },
            wgsl_types::syntax::SampledType::F32 => {
                Self::Sampled(TypeKind::Scalar(ScalarType::F32).intern(db))
            },
            wgsl_types::syntax::SampledType::U64 => {
                Self::Sampled(TypeKind::Scalar(ScalarType::U64).intern(db))
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TextureDimensionality {
    D1,
    D2,
    D3,
    Cube,
}

impl fmt::Display for TextureDimensionality {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::D1 => formatter.write_str("1d"),
            Self::D2 => formatter.write_str("2d"),
            Self::D3 => formatter.write_str("3d"),
            Self::Cube => formatter.write_str("cube"),
        }
    }
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
/// <https://www.w3.org/TR/WGSL/#swizzle-view-types>
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwizzleView {
    /// `ptr<AS,vecN<S>,read_write>` is a valid pointer type.
    pub address_space: AddressSpace,
    /// `S` is a concrete scalar type.
    pub component_type: Type,
    /// `N` and `K` are integers such that both `vecN<S>` and `vecK<S>` are valid vector types.
    pub vector_size: VecSize,
    /// `IndexList = « Idx0, ..., IdxK−1 »`
    pub index_list: IndexList,
}

impl SwizzleView {
    #[must_use]
    pub const fn vector(&self) -> VectorType {
        VectorType {
            size: self.index_list.length,
            component_type: self.component_type,
        }
    }

    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#swizzle-view-load-rule>
    #[must_use]
    pub const fn loaded(&self) -> TypeKind {
        TypeKind::Vector(self.vector())
    }
}

#[expect(
    clippy::upper_case_acronyms,
    reason = "edge case where this is more readable"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VecIndex {
    RX,
    GY,
    BZ,
    AW,
}

impl VecIndex {
    /// Get the dimensionality of the vector (can be `2`, `3`, or `4`) as a [`u8`].
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::RX => 1,
            Self::GY => 2,
            Self::BZ => 3,
            Self::AW => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexList {
    pub indices: [VecIndex; 4],
    pub length: VecSize,
}

impl<'il> IntoIterator for &'il IndexList {
    type IntoIter = std::slice::Iter<'il, VecIndex>;
    type Item = &'il VecIndex;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SwizzleSet {
    Rgba,
    Xyzw,
}

const fn parse_component(character: char) -> Option<(SwizzleSet, VecIndex)> {
    match character {
        'r' => Some((SwizzleSet::Rgba, VecIndex::RX)),
        'g' => Some((SwizzleSet::Rgba, VecIndex::GY)),
        'b' => Some((SwizzleSet::Rgba, VecIndex::BZ)),
        'a' => Some((SwizzleSet::Rgba, VecIndex::AW)),

        'x' => Some((SwizzleSet::Xyzw, VecIndex::RX)),
        'y' => Some((SwizzleSet::Xyzw, VecIndex::GY)),
        'z' => Some((SwizzleSet::Xyzw, VecIndex::BZ)),
        'w' => Some((SwizzleSet::Xyzw, VecIndex::AW)),

        _ => None,
    }
}

pub enum ParseIndexListError {
    One(VecIndex),
    MoreThanFour,
    InvalidLetter,
    MixingSwizzles,
}

impl IndexList {
    pub fn parse_name(value: &Name) -> Result<Self, ParseIndexListError> {
        let characters: Vec<_> = value.as_str().chars().collect();

        let (set, first) =
            parse_component(characters[0]).ok_or(ParseIndexListError::InvalidLetter)?;

        let length = match characters.len() {
            1 => return Err(ParseIndexListError::One(first)),
            2 => VecSize::Two,
            3 => VecSize::Three,
            4 => VecSize::Four,
            _ => return Err(ParseIndexListError::MoreThanFour),
        };

        let mut indices = [VecIndex::RX; 4];
        indices[0] = first;

        for (destination, &source) in indices[1..].iter_mut().zip(&characters[1..]) {
            let (other_set, index) =
                parse_component(source).ok_or(ParseIndexListError::InvalidLetter)?;

            if other_set != set {
                return Err(ParseIndexListError::MixingSwizzles);
            }

            *destination = index;
        }

        Ok(Self { indices, length })
    }

    pub fn iter(&self) -> std::slice::Iter<'_, VecIndex> {
        self.indices[..self.length.as_usize()].iter()
    }
}
