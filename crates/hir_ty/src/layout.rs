//! <https://www.w3.org/TR/WGSL/#memory-layouts>
//! .

use hir_def::{
    db::StructId,
    signature::{LocalFieldId, StructSignature},
};
use la_arena::ArenaMap;
use wgsl_types::syntax::AddressSpace;

use crate::{
    db::HirDatabase,
    infer::StructInference,
    ty::{ArraySize, ArrayType, ScalarType, Type, TypeKind, VecSize, VectorType},
};

type Bytes = u32;

const fn round_up(
    multiple: Bytes,
    num: Bytes,
) -> Bytes {
    num.div_ceil(multiple) * multiple
}

impl ArrayType {
    pub fn stride(
        &self,
        address_space: AddressSpace,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        let stride = round_up(
            self.inner.align(address_space, db)?,
            self.inner.size(address_space, db)?,
        );
        if address_space == AddressSpace::Uniform {
            Some(round_up(16, stride))
        } else {
            Some(stride)
        }
    }
}

impl Type {
    pub fn align(
        self,
        address_space: AddressSpace,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        self.kind(db).align_of(address_space, db)
    }

    pub fn size(
        self,
        address_space: AddressSpace,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        self.kind(db).size_of(address_space, db)
    }
}

impl TypeKind {
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#alignof>
    pub fn align_of(
        &self,
        address_space: AddressSpace,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        #[expect(
            clippy::match_same_arms,
            reason = "a match arm corresponds to a table row in the specification"
        )]
        match self {
            // <https://www.w3.org/TR/WGSL/#why-is-bool-4-bytes>
            Self::Scalar(ScalarType::Bool) => Some(4),
            Self::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::F32) => Some(4),
            // SHADER_INT64
            Self::Scalar(ScalarType::I64 | ScalarType::U64) => Some(8),
            Self::Scalar(ScalarType::F16) => Some(2),
            Self::Scalar(ScalarType::F64) => Some(8),
            Self::Atomic(_) => Some(4),
            Self::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(8)
            },
            Self::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(4),
            Self::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            Self::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(8),
            Self::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            Self::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(8),
            Self::Matrix(matrix_type) => Self::Vector(VectorType {
                size: matrix_type.rows,
                component_type: matrix_type.inner,
            })
            .align_of(address_space, db),
            Self::Struct(r#struct) => {
                let layout = StructLayout::of(db, *r#struct, address_space)?;
                Some(layout.align)
            },
            Self::Array(array) => {
                let inner_align = array.inner.align(address_space, db)?;
                Some(if address_space == AddressSpace::Uniform {
                    round_up(16, inner_align)
                } else {
                    inner_align
                })
            },
            Self::Error
            | Self::Scalar(ScalarType::AbstractFloat | ScalarType::AbstractInt)
            | Self::Vector(_)
            | Self::SwizzleView(_)
            | Self::BuiltinStruct(_)
            | Self::Texture(_)
            | Self::Sampler(_)
            | Self::RayQuery(_)
            | Self::AccelerationStructure(_)
            | Self::Reference(_)
            | Self::Pointer(_) => None,
        }
    }

    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#sizeof>
    ///
    /// # Panics
    ///
    /// Panics if the size of the array exceeds u32.
    pub fn size_of(
        &self,
        address_space: AddressSpace,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        #[expect(
            clippy::match_same_arms,
            reason = "a match arm corresponds to a table row in the specification"
        )]
        match self {
            Self::Scalar(ScalarType::Bool) => Some(4),
            Self::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::F32) => Some(4),
            Self::Scalar(ScalarType::F16) => Some(2),
            // SHADER_INT64
            Self::Scalar(ScalarType::I64 | ScalarType::U64) => Some(8),
            Self::Scalar(ScalarType::F64) => Some(8),
            Self::Atomic(_) => Some(4),
            Self::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(8)
            },
            Self::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(4),
            Self::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(12)
            },
            Self::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(6),
            Self::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(
                component_type.kind(db),
                Self::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            Self::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(component_type.kind(db), Self::Scalar(ScalarType::F16)) => Some(8),
            Self::Matrix(matrix_type) => Self::Vector(VectorType {
                size: matrix_type.rows,
                component_type: matrix_type.inner,
            })
            .size_of(address_space, db)
            .map(|size| size * u32::from(matrix_type.columns.as_u8())),
            Self::Struct(r#struct) => {
                let layout = StructLayout::of(db, *r#struct, address_space)?;
                Some(layout.size)
            },
            Self::Array(array) => match array.size {
                ArraySize::Constant(size) => {
                    let stride = array.stride(address_space, db)?;
                    Some(size.get().checked_mul(stride).unwrap())
                },
                ArraySize::Dynamic => None,
            },
            Self::Error
            | Self::Scalar(ScalarType::AbstractFloat | ScalarType::AbstractInt)
            | Self::BuiltinStruct(_)
            | Self::Vector(_)
            | Self::SwizzleView(_)
            | Self::Texture(_)
            | Self::Sampler(_)
            | Self::RayQuery(_)
            | Self::AccelerationStructure(_)
            | Self::Reference(_)
            | Self::Pointer(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructLayout {
    pub size: Bytes,
    pub align: Bytes,
    pub fields: ArenaMap<LocalFieldId, FieldLayout>,
}
#[salsa::tracked]
impl StructLayout {
    #[salsa::tracked(returns(as_ref))]
    pub fn of(
        db: &dyn HirDatabase,
        r#struct: StructId,
        address_space: AddressSpace,
    ) -> Option<Self> {
        struct_layout(db, r#struct, address_space)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldLayout {
    pub offset: Bytes,
    pub align: Bytes,
    pub size: Bytes,
}

/// Returns the (align, size) of the struct, and calls `on_field` for every field.
fn struct_layout(
    db: &dyn HirDatabase,
    r#struct: StructId,
    address_space: AddressSpace,
) -> Option<StructLayout> {
    let mut layout = StructLayout {
        size: 0,
        align: 0,
        fields: ArenaMap::new(),
    };
    let signature = StructSignature::of(db, r#struct);
    let inference = StructInference::of(db, r#struct);

    // Invariant: `layout.size` tells us where the field may begin.
    // It corresponds to `OffsetOfMember(...)`

    for (field_id, field) in inference.fields.iter() {
        let align = field.align(address_space, db)?;
        let size = field.size(address_space, db)?;

        // TODO: handle @align and @size
        // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/678
        let attributes = signature.fields[field_id].attributes;
        if let Some((_, _custom_align)) = attributes.get_by_name("align", &signature.store) {
            // <https://www.w3.org/TR/WGSL/#attribute-align>
        }
        if let Some((_, _custom_size)) = attributes.get_by_name("size", &signature.store) {
            // <https://www.w3.org/TR/WGSL/#size-attr>
        }

        let offset = round_up(align, layout.size);

        layout.fields.insert(
            field_id,
            FieldLayout {
                offset,
                align,
                size,
            },
        );

        layout.size = offset + size;
        layout.align = layout.align.max(align);
    }

    // Corresponds to `roundUp(AlignOf(S), justPastLastMember)`
    layout.size = round_up(layout.align, layout.size);

    // <https://www.w3.org/TR/WGSL/#address-space-layout-constraints>
    if address_space == AddressSpace::Uniform {
        layout.align = round_up(16, layout.align);
    }
    Some(layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::decimal_literal_representation,
        reason = "literal is more clear"
    )]
    fn round_up_is_correct() {
        assert_eq!(round_up(16, 10), 16);
        assert_eq!(round_up(16, 16), 16);
        assert_eq!(round_up(32, 17), 32);
        assert_eq!(round_up(32, 35), 64);
        assert_eq!(round_up(32, 102), 128);
    }
}
