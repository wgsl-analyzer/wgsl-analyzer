//! <https://www.w3.org/TR/WGSL/#memory-layouts>
//! .

use hir_def::{
    db::StructId,
    signature::{LocalFieldId, StructSignature},
};
use la_arena::ArenaMap;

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
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        Some(round_up(self.inner.align(db)?, self.inner.size(db)?))
    }
}

impl Type {
    pub fn align(
        self,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        self.kind(db).align_of(db)
    }

    pub fn size(
        self,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        self.kind(db).size_of(db)
    }
}

impl TypeKind {
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#alignof>
    pub fn align_of(
        &self,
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
            .align_of(db),
            Self::Struct(r#struct) => {
                let layout = StructLayout::of(db, *r#struct)?;
                Some(layout.align)
            },
            Self::Array(array) => array.inner.align(db),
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
            .size_of(db)
            .map(|size| size * u32::from(matrix_type.columns.as_u8())),
            Self::Struct(r#struct) => {
                let layout = StructLayout::of(db, *r#struct)?;
                Some(layout.size)
            },
            Self::Array(array) => match array.size {
                ArraySize::Constant(size) => {
                    let stride = array.stride(db)?;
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
    ) -> Option<Self> {
        struct_layout(db, r#struct)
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
        let align = field.align(db)?;
        let size = field.size(db)?;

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

    Some(layout)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructFieldAlignments {
    pub align: Bytes,
    pub fields: ArenaMap<LocalFieldId, Bytes>,
}
#[salsa::tracked]
impl StructFieldAlignments {
    #[salsa::tracked(returns(as_ref))]
    pub fn of(
        db: &dyn HirDatabase,
        r#struct: StructId,
    ) -> Option<Self> {
        struct_field_alignments(db, r#struct)
    }
}

fn struct_field_alignments(
    db: &dyn HirDatabase,
    r#struct: StructId,
) -> Option<StructFieldAlignments> {
    let mut layout = StructFieldAlignments {
        align: 0,
        fields: ArenaMap::new(),
    };
    let signature = StructSignature::of(db, r#struct);
    let inference = StructInference::of(db, r#struct);

    for (field_id, field) in inference.fields.iter() {
        let align = field.align(db)?;

        // TODO: handle @align and @size
        // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/678
        let attributes = signature.fields[field_id].attributes;
        if let Some((_, _custom_align)) = attributes.get_by_name("align", &signature.store) {
            // <https://www.w3.org/TR/WGSL/#attribute-align>
        }

        layout.fields.insert(field_id, align);

        layout.align = layout.align.max(align);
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
