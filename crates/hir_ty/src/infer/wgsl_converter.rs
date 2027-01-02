use std::num::NonZeroU32;

use base_db::Intern as _;
use either::Either;
use hir_def::{
    db::StructId,
    expression::{
        ArithmeticOperation, BinaryOperation, ComparisonOperation, LogicOperation, UnaryOperator,
    },
    signature::StructSignature,
};

use crate::{
    db::HirDatabase,
    infer::{
        StructInference,
        generics::{TemplateParameters, TypeOrValue},
    },
    ty::{
        ArraySize, ArrayType, AtomicType, BuiltinStruct, MatrixType, Pointer, Reference,
        ScalarType, SwizzleView, TextureDimensionality, TextureKind, TextureType, Type, TypeKind,
        VecSize, VectorType,
    },
};

pub(crate) struct WgslTypeConverter<'db> {
    db: &'db dyn HirDatabase,
    interned_structs: Vec<StructId>,
}

impl<'db> WgslTypeConverter<'db> {
    pub fn new(db: &'db dyn HirDatabase) -> Self {
        Self {
            db,
            interned_structs: Vec::default(),
        }
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    pub fn to_maybe_vec_template(
        &mut self,
        template_parameters: Option<TemplateParameters>,
    ) -> Option<Vec<wgsl_types::tplt::TpltParam>> {
        let items = self.to_wgsl_template_parameters(template_parameters);
        if items.is_empty() { None } else { Some(items) }
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    pub fn to_wt_vec(
        &mut self,
        argument_types: &[Type],
    ) -> Vec<wgsl_types::Type> {
        argument_types
            .iter()
            .copied()
            .map(|r#type| self.to_wgsl_types(r#type))
            .collect()
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    #[expect(clippy::too_many_lines, reason = "just a long but simple match")]
    pub fn to_wgsl_types(
        &mut self,
        r#type: Type,
    ) -> wgsl_types::Type {
        match r#type.kind(self.db) {
            TypeKind::Error => wgsl_types::Type::Unknown,
            TypeKind::Scalar(ScalarType::AbstractFloat) => wgsl_types::Type::AbstractFloat,
            TypeKind::Scalar(ScalarType::AbstractInt) => wgsl_types::Type::AbstractInt,
            TypeKind::Scalar(ScalarType::Bool) => wgsl_types::Type::Bool,
            TypeKind::Scalar(ScalarType::F16) => wgsl_types::Type::F16,
            TypeKind::Scalar(ScalarType::F32) => wgsl_types::Type::F32,
            TypeKind::Scalar(ScalarType::F64) => wgsl_types::Type::F64,
            TypeKind::Scalar(ScalarType::I32) => wgsl_types::Type::I32,
            TypeKind::Scalar(ScalarType::U32) => wgsl_types::Type::U32,
            TypeKind::Scalar(ScalarType::I64) => wgsl_types::Type::I64,
            TypeKind::Scalar(ScalarType::U64) => wgsl_types::Type::U64,
            TypeKind::Atomic(AtomicType { inner }) => {
                wgsl_types::Type::Atomic(Box::new(self.to_wgsl_types(inner)))
            },
            TypeKind::Vector(VectorType {
                size,
                component_type,
            }) => wgsl_types::Type::Vec(size.as_u8(), Box::new(self.to_wgsl_types(component_type))),
            // TODO: wgsl-types should have swizzle views eventually
            TypeKind::SwizzleView(SwizzleView {
                address_space: _,
                component_type,
                vector_size: _,
                index_list,
            }) => wgsl_types::Type::Vec(
                index_list.length.as_u8(),
                Box::new(self.to_wgsl_types(component_type)),
            ),
            TypeKind::Matrix(MatrixType {
                columns,
                rows,
                inner,
            }) => wgsl_types::Type::Mat(
                columns.as_u8(),
                rows.as_u8(),
                Box::new(self.to_wgsl_types(inner)),
            ),
            TypeKind::Struct(struct_id) => {
                let struct_type = self.to_wgsl_struct(struct_id);
                wgsl_types::Type::Struct(Box::new(struct_type))
            },
            TypeKind::BuiltinStruct(builtin_struct) => {
                wgsl_types::Type::Struct(Box::new(wgsl_types::ty::StructType {
                    name: builtin_struct.name,
                    members: builtin_struct
                        .fields
                        .into_iter()
                        .map(|(name, r#type)| {
                            wgsl_types::ty::StructMemberType {
                                name,
                                ty: self.to_wgsl_types(r#type),
                                // Don't bother reconstructing the correct layout
                                size: None,
                                align: None,
                            }
                        })
                        .collect::<Vec<_>>(),
                }))
            },
            TypeKind::Array(ArrayType {
                inner,
                binding_array: false,
                size,
            }) => wgsl_types::Type::Array(
                Box::new(self.to_wgsl_types(inner)),
                match size {
                    #[expect(clippy::as_conversions, reason = "externally defined")]
                    ArraySize::Fixed(Either::Left(size)) => Some(size.get() as usize),
                    ArraySize::Fixed(Either::Right(expression)) => None,
                    ArraySize::Dynamic => None,
                },
            ),
            TypeKind::Array(ArrayType {
                inner,
                binding_array: true,
                size,
            }) => wgsl_types::Type::BindingArray(
                Box::new(self.to_wgsl_types(inner)),
                match size {
                    #[expect(clippy::as_conversions, reason = "externally defined")]
                    ArraySize::Fixed(Either::Left(size)) => Some(size.get() as usize),
                    ArraySize::Fixed(Either::Right(expression)) => None,
                    ArraySize::Dynamic => None,
                },
            ),
            TypeKind::Texture(texture_type) => {
                wgsl_types::Type::Texture(self.to_wgsl_texture_type(texture_type))
            },
            TypeKind::Sampler(sampler_type) => wgsl_types::Type::Sampler(sampler_type),
            TypeKind::Reference(Reference {
                address_space,
                inner,
                access_mode,
            }) => wgsl_types::Type::Ref(
                address_space,
                Box::new(self.to_wgsl_types(inner)),
                access_mode,
            ),
            TypeKind::Pointer(Pointer {
                address_space,
                inner,
                access_mode,
            }) => wgsl_types::Type::Ptr(
                address_space,
                Box::new(self.to_wgsl_types(inner)),
                access_mode,
            ),
            TypeKind::RayQuery(tags) => wgsl_types::Type::RayQuery(tags),
            TypeKind::AccelerationStructure(tags) => wgsl_types::Type::AccelerationStructure(tags),
        }
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    pub fn to_wgsl_struct(
        &mut self,
        struct_id: StructId,
    ) -> wgsl_types::ty::StructType {
        let data = StructSignature::of(self.db, struct_id);
        let fields = &StructInference::of(self.db, struct_id).fields;
        let name = self.intern_struct(struct_id);
        wgsl_types::ty::StructType {
            name,
            members: data
                .fields
                .iter()
                .map(|(id, data)| {
                    wgsl_types::ty::StructMemberType {
                        name: data.name.as_str().to_owned(),
                        ty: self.to_wgsl_types(fields[id]),
                        // Don't bother reconstructing the correct layout
                        size: None,
                        align: None,
                    }
                })
                .collect::<Vec<_>>(),
        }
    }

    pub fn template_parameter_to_wgsl_types(
        &mut self,
        param: TypeOrValue,
    ) -> wgsl_types::tplt::TpltParam {
        match param {
            TypeOrValue::Type(r#type) => {
                wgsl_types::tplt::TpltParam::Type(self.to_wgsl_types(r#type))
            },
            TypeOrValue::Instance(instance) => wgsl_types::tplt::TpltParam::Instance(instance),
            TypeOrValue::Enumerant(enumerant) => wgsl_types::tplt::TpltParam::Enumerant(enumerant),
        }
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    pub fn from_wgsl_types(
        &self,
        r#type: wgsl_types::Type,
    ) -> Type {
        match r#type {
            wgsl_types::Type::Bool => TypeKind::Scalar(ScalarType::Bool).intern(self.db),
            wgsl_types::Type::AbstractInt => {
                TypeKind::Scalar(ScalarType::AbstractInt).intern(self.db)
            },
            wgsl_types::Type::AbstractFloat => {
                TypeKind::Scalar(ScalarType::AbstractFloat).intern(self.db)
            },
            wgsl_types::Type::I32 => TypeKind::Scalar(ScalarType::I32).intern(self.db),
            wgsl_types::Type::U32 => TypeKind::Scalar(ScalarType::U32).intern(self.db),
            wgsl_types::Type::I64 => TypeKind::Scalar(ScalarType::I64).intern(self.db),
            wgsl_types::Type::U64 => TypeKind::Scalar(ScalarType::U64).intern(self.db),
            wgsl_types::Type::F16 => TypeKind::Scalar(ScalarType::F16).intern(self.db),
            wgsl_types::Type::F32 => TypeKind::Scalar(ScalarType::F32).intern(self.db),
            wgsl_types::Type::F64 => TypeKind::Scalar(ScalarType::F64).intern(self.db),
            wgsl_types::Type::Struct(struct_type) => {
                if let Some(struct_id) = self.get_interned_struct(&struct_type.name) {
                    TypeKind::Struct(struct_id).intern(self.db)
                } else {
                    // fallback, assume that it is a builtin struct
                    let fields = struct_type
                        .members
                        .into_iter()
                        .map(|member| (member.name, self.from_wgsl_types(member.ty)))
                        .collect();
                    TypeKind::BuiltinStruct(BuiltinStruct {
                        name: struct_type.name,
                        fields,
                    })
                    .intern(self.db)
                }
            },
            // TODO: bufferArrayView
            wgsl_types::Type::Array(r#type, size) => TypeKind::Array(ArrayType {
                inner: self.from_wgsl_types(*r#type),
                binding_array: false,
                size: from_wgsl_array_size(size),
            })
            .intern(self.db),
            wgsl_types::Type::BindingArray(r#type, size) => TypeKind::Array(ArrayType {
                inner: self.from_wgsl_types(*r#type),
                binding_array: true,
                size: from_wgsl_array_size(size),
            })
            .intern(self.db),
            wgsl_types::Type::Vec(size, r#type) => TypeKind::Vector(VectorType {
                size: VecSize::try_from(size).unwrap(),
                component_type: self.from_wgsl_types(*r#type),
            })
            .intern(self.db),
            wgsl_types::Type::Mat(columns, rows, r#type) => TypeKind::Matrix(MatrixType {
                columns: VecSize::try_from(columns).unwrap(),
                rows: VecSize::try_from(rows).unwrap(),
                inner: self.from_wgsl_types(*r#type),
            })
            .intern(self.db),
            wgsl_types::Type::Atomic(r#type) => TypeKind::Atomic(AtomicType {
                inner: self.from_wgsl_types(*r#type),
            })
            .intern(self.db),
            wgsl_types::Type::Ptr(address_space, r#type, access_mode) => {
                TypeKind::Pointer(Pointer {
                    address_space,
                    inner: self.from_wgsl_types(*r#type),
                    access_mode,
                })
                .intern(self.db)
            },
            wgsl_types::Type::Ref(address_space, r#type, access_mode) => {
                TypeKind::Reference(Reference {
                    address_space,
                    inner: self.from_wgsl_types(*r#type),
                    access_mode,
                })
                .intern(self.db)
            },
            wgsl_types::Type::Texture(texture_type) => {
                TypeKind::Texture(self.from_wgsl_texture_type(&texture_type)).intern(self.db)
            },
            wgsl_types::Type::Sampler(sampler_type) => {
                TypeKind::Sampler(sampler_type).intern(self.db)
            },
            wgsl_types::Type::RayQuery(tags) => TypeKind::RayQuery(tags).intern(self.db),
            wgsl_types::Type::AccelerationStructure(tags) => {
                TypeKind::AccelerationStructure(tags).intern(self.db)
            },
            wgsl_types::Type::Unknown => TypeKind::Error.intern(self.db),
        }
    }

    #[expect(clippy::too_many_lines, reason = "long but simple match")]
    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    fn from_wgsl_texture_type(
        &self,
        value: &wgsl_types::ty::TextureType,
    ) -> TextureType {
        match *value {
            wgsl_types::ty::TextureType::Sampled1D(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D1,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Sampled1DArray(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D1,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Sampled2D(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Sampled2DArray(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D2,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Sampled3D(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D3,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::SampledCube(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::Cube,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::SampledCubeArray(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::Cube,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Multisampled2D(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: true,
            },
            wgsl_types::ty::TextureType::Multisampled2DArray(sampled_type) => TextureType {
                kind: TextureKind::from_sampled(sampled_type, self.db),
                dimension: TextureDimensionality::D2,
                arrayed: true,
                multisampled: true,
            },
            wgsl_types::ty::TextureType::DepthMultisampled2D => TextureType {
                kind: TextureKind::Depth,
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: true,
            },
            wgsl_types::ty::TextureType::External => TextureType {
                kind: TextureKind::External,
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Storage1D(texel_format, access_mode) => TextureType {
                kind: TextureKind::Storage(texel_format, access_mode),
                dimension: TextureDimensionality::D1,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Storage1DArray(texel_format, access_mode) => TextureType {
                kind: TextureKind::Storage(texel_format, access_mode),
                dimension: TextureDimensionality::D1,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Storage2D(texel_format, access_mode) => TextureType {
                kind: TextureKind::Storage(texel_format, access_mode),
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Storage2DArray(texel_format, access_mode) => TextureType {
                kind: TextureKind::Storage(texel_format, access_mode),
                dimension: TextureDimensionality::D2,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Storage3D(texel_format, access_mode) => TextureType {
                kind: TextureKind::Storage(texel_format, access_mode),
                dimension: TextureDimensionality::D3,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Depth2D => TextureType {
                kind: TextureKind::Depth,
                dimension: TextureDimensionality::D2,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::Depth2DArray => TextureType {
                kind: TextureKind::Depth,
                dimension: TextureDimensionality::D2,
                arrayed: true,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::DepthCube => TextureType {
                kind: TextureKind::Depth,
                dimension: TextureDimensionality::Cube,
                arrayed: false,
                multisampled: false,
            },
            wgsl_types::ty::TextureType::DepthCubeArray => TextureType {
                kind: TextureKind::Depth,
                dimension: TextureDimensionality::Cube,
                arrayed: true,
                multisampled: false,
            },
        }
    }

    fn to_wgsl_texture_type(
        &self,
        value: TextureType,
    ) -> wgsl_types::ty::TextureType {
        match (value.kind, value.dimension, value.arrayed) {
            (TextureKind::Sampled(sampled), TextureDimensionality::D1, false) => {
                wgsl_types::ty::TextureType::Sampled1D(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::D1, true) => {
                wgsl_types::ty::TextureType::Sampled1DArray(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::D2, false) => {
                wgsl_types::ty::TextureType::Sampled2D(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::D2, true) => {
                wgsl_types::ty::TextureType::Sampled2DArray(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::D3, false) => {
                wgsl_types::ty::TextureType::Sampled3D(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::Cube, false) => {
                wgsl_types::ty::TextureType::SampledCube(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Sampled(sampled), TextureDimensionality::Cube, true) => {
                wgsl_types::ty::TextureType::SampledCubeArray(self.to_wgsl_sampled(sampled))
            },
            (TextureKind::Storage(texel_format, access_mode), TextureDimensionality::D1, false) => {
                wgsl_types::ty::TextureType::Storage1D(texel_format, access_mode)
            },
            (TextureKind::Storage(texel_format, access_mode), TextureDimensionality::D1, true) => {
                wgsl_types::ty::TextureType::Storage1DArray(texel_format, access_mode)
            },
            (TextureKind::Storage(texel_format, access_mode), TextureDimensionality::D2, false) => {
                wgsl_types::ty::TextureType::Storage2D(texel_format, access_mode)
            },
            (TextureKind::Storage(texel_format, access_mode), TextureDimensionality::D2, true) => {
                wgsl_types::ty::TextureType::Storage2DArray(texel_format, access_mode)
            },
            (TextureKind::Storage(texel_format, access_mode), TextureDimensionality::D3, false) => {
                wgsl_types::ty::TextureType::Storage3D(texel_format, access_mode)
            },
            (TextureKind::Depth, TextureDimensionality::D2, false) => {
                wgsl_types::ty::TextureType::Depth2D
            },
            (TextureKind::Depth, TextureDimensionality::D2, true) => {
                wgsl_types::ty::TextureType::Depth2DArray
            },
            (TextureKind::Depth, TextureDimensionality::Cube, false) => {
                wgsl_types::ty::TextureType::DepthCube
            },
            (TextureKind::Depth, TextureDimensionality::Cube, true) => {
                wgsl_types::ty::TextureType::DepthCubeArray
            },
            (TextureKind::External, _, _) => wgsl_types::ty::TextureType::External,
            (_, _, _) => panic!("invalid texture"),
        }
    }

    fn intern_struct(
        &mut self,
        struct_id: StructId,
    ) -> String {
        let index = self.interned_structs.len();
        self.interned_structs.push(struct_id);
        format!("struct{index}")
    }

    fn get_interned_struct(
        &self,
        name: &str,
    ) -> Option<StructId> {
        let index = name.strip_prefix("struct")?.parse::<usize>().ok()?;
        self.interned_structs.get(index).copied()
    }

    fn to_wgsl_sampled(
        &self,
        sampled: Type,
    ) -> wgsl_types::syntax::SampledType {
        match sampled.kind(self.db) {
            TypeKind::Scalar(ScalarType::I32) => wgsl_types::syntax::SampledType::I32,
            TypeKind::Scalar(ScalarType::U32) => wgsl_types::syntax::SampledType::U32,
            TypeKind::Scalar(ScalarType::F32) => wgsl_types::syntax::SampledType::F32,
            TypeKind::Scalar(ScalarType::U64) => wgsl_types::syntax::SampledType::U64,
            kind @ (TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Vector(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Matrix(_)
            | TypeKind::Struct(_)
            | TypeKind::BuiltinStruct(_)
            | TypeKind::Array(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_)) => panic!("invalid sampled type {kind:?}"),
        }
    }

    #[expect(
        clippy::wrong_self_convention,
        reason = "naming things is hard and this is probably changing in the future"
    )]
    pub fn to_wgsl_template_parameters(
        &mut self,
        template_parameters: Option<TemplateParameters>,
    ) -> Vec<wgsl_types::tplt::TpltParam> {
        let Some(mut template_parameters) = template_parameters else {
            return Vec::new();
        };
        let mut template_args = Vec::new();
        while let Some((template_parameter, _)) = template_parameters.take_next() {
            let template_parameter = self.template_parameter_to_wgsl_types(template_parameter);
            template_args.push(template_parameter);
        }
        template_args
    }
}

fn from_wgsl_array_size(size: Option<usize>) -> ArraySize {
    match size.map(|size| u32::try_from(size).map(NonZeroU32::try_from)) {
        Some(Ok(Ok(size))) => ArraySize::Fixed(Either::Left(size)),
        None => ArraySize::Dynamic,
        Some(Ok(Err(error))) => {
            panic!("size cannot be 0, error: {error}, got: {size:?}");
        },
        Some(Err(error)) => {
            panic!("size must not be > u32::MAX, error: {error}, got: {size:?}");
        },
    }
}

#[must_use]
pub const fn to_wgsl_binary_operator(
    operation: BinaryOperation
) -> wgsl_types::syntax::BinaryOperator {
    use wgsl_types::syntax::BinaryOperator as Wtbo;
    match operation {
        BinaryOperation::Logical(logic_operation) => match logic_operation {
            LogicOperation::ShortCircuitAnd => Wtbo::ShortCircuitAnd,
            LogicOperation::ShortCircuitOr => Wtbo::ShortCircuitOr,
        },
        BinaryOperation::Arithmetic(arithmetic_operation) => match arithmetic_operation {
            ArithmeticOperation::Addition => Wtbo::Addition,
            ArithmeticOperation::Multiplication => Wtbo::Multiplication,
            ArithmeticOperation::Subtraction => Wtbo::Subtraction,
            ArithmeticOperation::Division => Wtbo::Division,
            ArithmeticOperation::ShiftLeft => Wtbo::ShiftLeft,
            ArithmeticOperation::ShiftRight => Wtbo::ShiftRight,
            ArithmeticOperation::BitwiseXor => Wtbo::BitwiseXor,
            ArithmeticOperation::BitwiseOr => Wtbo::BitwiseOr,
            ArithmeticOperation::BitwiseAnd => Wtbo::BitwiseAnd,
            ArithmeticOperation::Remainder => Wtbo::Remainder,
        },
        BinaryOperation::Comparison(comparison_operation) => match comparison_operation {
            ComparisonOperation::Equality => Wtbo::Equality,
            ComparisonOperation::Inequality => Wtbo::Inequality,
            ComparisonOperation::LessThan => Wtbo::LessThan,
            ComparisonOperation::LessThanEqual => Wtbo::LessThanEqual,
            ComparisonOperation::GreaterThan => Wtbo::GreaterThan,
            ComparisonOperation::GreaterThanEqual => Wtbo::GreaterThanEqual,
        },
    }
}

#[must_use]
pub const fn _from_wgsl_binary_operator(
    operation: wgsl_types::syntax::BinaryOperator
) -> BinaryOperation {
    use syntax::ast::operators::BinaryOperation as Bo;
    use wgsl_types::syntax::BinaryOperator as Wtbo;
    match operation {
        Wtbo::ShortCircuitAnd => Bo::Logical(LogicOperation::ShortCircuitAnd),
        Wtbo::ShortCircuitOr => Bo::Logical(LogicOperation::ShortCircuitOr),
        Wtbo::Addition => Bo::Arithmetic(ArithmeticOperation::Addition),
        Wtbo::Multiplication => Bo::Arithmetic(ArithmeticOperation::Multiplication),
        Wtbo::Subtraction => Bo::Arithmetic(ArithmeticOperation::Subtraction),
        Wtbo::Division => Bo::Arithmetic(ArithmeticOperation::Division),
        Wtbo::ShiftLeft => Bo::Arithmetic(ArithmeticOperation::ShiftLeft),
        Wtbo::ShiftRight => Bo::Arithmetic(ArithmeticOperation::ShiftRight),
        Wtbo::BitwiseXor => Bo::Arithmetic(ArithmeticOperation::BitwiseXor),
        Wtbo::BitwiseOr => Bo::Arithmetic(ArithmeticOperation::BitwiseOr),
        Wtbo::BitwiseAnd => Bo::Arithmetic(ArithmeticOperation::BitwiseAnd),
        Wtbo::Remainder => Bo::Arithmetic(ArithmeticOperation::Remainder),
        Wtbo::Equality => Bo::Comparison(ComparisonOperation::Equality),
        Wtbo::Inequality => Bo::Comparison(ComparisonOperation::Inequality),
        Wtbo::LessThan => Bo::Comparison(ComparisonOperation::LessThan),
        Wtbo::LessThanEqual => Bo::Comparison(ComparisonOperation::LessThanEqual),
        Wtbo::GreaterThan => Bo::Comparison(ComparisonOperation::GreaterThan),
        Wtbo::GreaterThanEqual => Bo::Comparison(ComparisonOperation::GreaterThanEqual),
    }
}

#[must_use]
pub const fn to_wgsl_unary_operator(operation: UnaryOperator) -> wgsl_types::syntax::UnaryOperator {
    use wgsl_types::syntax::UnaryOperator as Wtuo;
    match operation {
        UnaryOperator::Negation => Wtuo::Negation,
        UnaryOperator::LogicalNegation => Wtuo::LogicalNegation,
        UnaryOperator::AddressOf => Wtuo::AddressOf,
        UnaryOperator::Indirection => Wtuo::Indirection,
        UnaryOperator::BitwiseComplement => Wtuo::BitwiseComplement,
    }
}

#[must_use]
pub const fn _from_wgsl_unary_operator(
    operation: wgsl_types::syntax::UnaryOperator
) -> UnaryOperator {
    use wgsl_types::syntax::UnaryOperator as Wtuo;
    match operation {
        Wtuo::LogicalNegation => UnaryOperator::Negation,
        Wtuo::Negation => UnaryOperator::LogicalNegation,
        Wtuo::BitwiseComplement => UnaryOperator::AddressOf,
        Wtuo::AddressOf => UnaryOperator::Indirection,
        Wtuo::Indirection => UnaryOperator::BitwiseComplement,
    }
}
