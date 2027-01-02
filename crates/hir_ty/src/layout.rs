//! <https://www.w3.org/TR/WGSL/#memory-layouts>
//! .

use base_db::Intern as _;
use either::Either;
use hir_def::{
    db::StructId,
    signature::{LocalFieldId, StructSignature},
};
use la_arena::ArenaMap;
use salsa::SalsaValue;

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
        Some(round_up(self.inner.align_of(db)?, self.inner.size_of(db)?))
    }
}

impl Type {
    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#alignof>
    pub fn align_of(
        self,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        #[expect(
            clippy::match_same_arms,
            reason = "a match arm corresponds to a table row in the specification"
        )]
        match self.kind(db) {
            // <https://www.w3.org/TR/WGSL/#why-is-bool-4-bytes>
            TypeKind::Scalar(ScalarType::Bool) => Some(4),
            TypeKind::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::F32) => Some(4),
            // SHADER_INT64
            TypeKind::Scalar(ScalarType::I64 | ScalarType::U64) => Some(8),
            TypeKind::Scalar(ScalarType::F16) => Some(2),
            TypeKind::Scalar(ScalarType::F64) => Some(8),
            TypeKind::Atomic(_) => Some(4),
            TypeKind::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(8)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(4),
            TypeKind::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(8),
            TypeKind::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(8),
            TypeKind::Matrix(matrix_type) => TypeKind::Vector(VectorType {
                size: matrix_type.rows,
                component_type: matrix_type.inner,
            })
            .intern(db)
            .align_of(db),
            TypeKind::Struct(r#struct) => {
                let layout = StructLayout::of(db, r#struct)?;
                Some(layout.align)
            },
            TypeKind::Array(array) => array.inner.align_of(db),
            TypeKind::Error
            | TypeKind::Scalar(ScalarType::AbstractFloat | ScalarType::AbstractInt)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_) => None,
        }
    }

    #[expect(clippy::doc_paragraphs_missing_punctuation, reason = "false positive")]
    /// <https://www.w3.org/TR/WGSL/#sizeof>
    ///
    /// # Panics
    ///
    /// Panics if the size of the array exceeds u32.
    pub fn size_of(
        self,
        db: &dyn HirDatabase,
    ) -> Option<Bytes> {
        #[expect(
            clippy::match_same_arms,
            reason = "a match arm corresponds to a table row in the specification"
        )]
        match self.kind(db) {
            TypeKind::Scalar(ScalarType::Bool) => Some(4),
            TypeKind::Scalar(ScalarType::I32 | ScalarType::U32 | ScalarType::F32) => Some(4),
            TypeKind::Scalar(ScalarType::F16) => Some(2),
            // SHADER_INT64
            TypeKind::Scalar(ScalarType::I64 | ScalarType::U64) => Some(8),
            TypeKind::Scalar(ScalarType::F64) => Some(8),
            TypeKind::Atomic(_) => Some(4),
            TypeKind::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(8)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Two,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(4),
            TypeKind::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(12)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(6),
            TypeKind::Vector(VectorType {
                size: VecSize::Four,
                component_type,
            }) if matches!(
                component_type.kind(db),
                TypeKind::Scalar(
                    ScalarType::Bool | ScalarType::I32 | ScalarType::U32 | ScalarType::F32
                )
            ) =>
            {
                Some(16)
            },
            TypeKind::Vector(VectorType {
                size: VecSize::Three,
                component_type,
            }) if matches!(component_type.kind(db), TypeKind::Scalar(ScalarType::F16)) => Some(8),
            TypeKind::Matrix(matrix_type) => TypeKind::Vector(VectorType {
                size: matrix_type.rows,
                component_type: matrix_type.inner,
            })
            .intern(db)
            .size_of(db)
            .map(|size| size * u32::from(matrix_type.columns.as_u8())),
            TypeKind::Struct(r#struct) => {
                let layout = StructLayout::of(db, r#struct)?;
                Some(layout.size)
            },
            TypeKind::Array(array) => match array.size {
                ArraySize::Fixed(Either::Left(size)) => {
                    let stride = array.stride(db)?;
                    Some(size.get().checked_mul(stride).unwrap())
                },
                ArraySize::Fixed(Either::Right(expression)) => None,
                ArraySize::Dynamic => None,
            },
            TypeKind::Error
            | TypeKind::Scalar(ScalarType::AbstractFloat | ScalarType::AbstractInt)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, SalsaValue)]
pub struct StructLayout {
    pub size: Bytes,
    pub align: Bytes,
    pub fields: ArenaMap<LocalFieldId, FieldLayout>,
}
#[salsa::tracked]
impl<'db> StructLayout {
    #[salsa::tracked(returns(as_ref))]
    pub fn of(
        db: &'db dyn HirDatabase,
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
        align: 1,
        fields: ArenaMap::new(),
    };
    let signature = StructSignature::of(db, r#struct);
    let inference = StructInference::of(db, r#struct);

    // Invariant: `layout.size` tells us where the field may begin.
    // It corresponds to `OffsetOfMember(...)`

    for (field_id, field) in inference.fields.iter() {
        let align = field.align_of(db)?;
        let size = field.size_of(db)?;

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
