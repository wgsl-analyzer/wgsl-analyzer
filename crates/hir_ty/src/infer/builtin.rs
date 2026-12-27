use std::{range::RangeInclusive, str::FromStr as _};

use base_db::Intern as _;
use either::Either;
use hir_def::{
    expression::ExpressionId, item_tree::Name, resolver::ResolutionDiagnostic,
    type_specifier::IdentOrTypeId,
};
use syntax::EnableExtension;
use wgsl_types::{
    Instance,
    inst::LiteralInstance,
    syntax::{AccessMode, AddressSpace, Enumerant, EnumerantKind, SampledType, TexelFormat},
    tplt::AccelerationStructureTags,
};

use crate::{
    diagnostics::InferenceDiagnosticKind,
    infer::{
        InferenceResult, TypeExpectation, TypeOrValueExpectation, ValueExpectation,
        expectation::EnumerantExpectation,
        generics::{TemplateParameters, TypeOrValue},
        infer_expression::{ExpressionInferenceContext, Lowered},
        wgsl_converter::WgslTypeConverter,
    },
    lower::ConstructibleTypeGenerator,
    ty::{
        ArraySize, ArrayType, AtomicType, MatrixType, Pointer, ScalarType, TextureDimensionality,
        TextureKind, TextureType, Type, TypeKind, VecSize, VectorType,
        pretty::pretty_type_or_value,
    },
};

impl ExpressionInferenceContext<'_> {
    pub fn infer_builtin_function_call(
        &self,
        expression: ExpressionId,
        argument_types: &[Type],
        template_parameters: Option<TemplateParameters>,
        name: &Name,
        result: &mut InferenceResult,
    ) -> Option<Type> {
        let mut converter = WgslTypeConverter::new(self.db);
        let wgsl_arguments = converter.to_wt_vec(argument_types);
        let template = converter.to_maybe_vec_template(template_parameters);
        let return_type = wgsl_types::builtin::type_builtin_fn(
            name.as_str(),
            template.as_deref(),
            &wgsl_arguments,
        );
        match return_type {
            Ok(Some(r#type)) => Some(converter.from_wgsl_types(r#type)),
            Ok(None) => None, // just a function that doesn't have a return value
            Err(error) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::WgslError {
                        expression,
                        message: error.to_string(),
                    },
                );
                Some(self.error_type())
            },
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "it is just a big match and each arm is not complex at all"
    )]
    pub fn lower_builtin_type(
        &self,
        name: Name,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Lowered {
        let type_kind = match name.as_str() {
            "bool" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::Bool)
            },
            "i32" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::I32)
            },
            "u32" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::U32)
            },
            "i64" => {
                if !self.extensions.wgpu_int64 {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::MissingEnableExtension {
                            expression,
                            extension: EnableExtension::WgpuInt64,
                        },
                    );
                }
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::I64)
            },
            "u64" => {
                if !self.extensions.wgpu_int64 {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::MissingEnableExtension {
                            expression,
                            extension: EnableExtension::WgpuInt64,
                        },
                    );
                }
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::U64)
            },
            "f32" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::F32)
            },
            "f16" => {
                if !self.extensions.f16 {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::MissingEnableExtension {
                            expression,
                            extension: EnableExtension::F16,
                        },
                    );
                }
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::F16)
            },
            "f64" => {
                if !self.extensions.wgpu_f64 {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::MissingEnableExtension {
                            expression,
                            extension: EnableExtension::WgpuF64,
                        },
                    );
                }
                self.expect_no_template(template_parameters, result);
                TypeKind::Scalar(ScalarType::F64)
            },
            "texture_depth_multisampled_2d" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::Depth,
                    dimension: TextureDimensionality::D2,
                    arrayed: false,
                    multisampled: true,
                })
            },
            "texture_external" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::External,
                    dimension: TextureDimensionality::D2,
                    arrayed: false,
                    multisampled: false,
                })
            },
            "texture_depth_2d" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::Depth,
                    dimension: TextureDimensionality::D2,
                    arrayed: false,
                    multisampled: false,
                })
            },
            "texture_depth_2d_array" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::Depth,
                    dimension: TextureDimensionality::D2,
                    arrayed: true,
                    multisampled: false,
                })
            },
            "texture_depth_cube" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::Depth,
                    dimension: TextureDimensionality::Cube,
                    arrayed: false,
                    multisampled: false,
                })
            },
            "texture_depth_cube_array" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Texture(TextureType {
                    kind: TextureKind::Depth,
                    dimension: TextureDimensionality::Cube,
                    arrayed: true,
                    multisampled: false,
                })
            },
            "sampler" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Sampler(wgsl_types::ty::SamplerType::Sampler)
            },
            "sampler_comparison" => {
                self.expect_no_template(template_parameters, result);
                TypeKind::Sampler(wgsl_types::ty::SamplerType::SamplerComparison)
            },
            "RayDesc" => TypeKind::BuiltinStruct(self.types.ray_desc.clone()),
            "RayIntersection" => TypeKind::BuiltinStruct(self.types.ray_intersection.clone()),
            _ => {
                // if you reached here, then you found something known in wgsl-types that is unknown in wgsl-analyzer
                // open a feature request!
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::ResolutionDiagnostic {
                        expression,
                        diagnostic: ResolutionDiagnostic::UnsupportedBuiltin { name },
                    },
                );
                TypeKind::Error
            },
        };
        Lowered::Type(type_kind.intern(self.db))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "it is just a big match and each arm is not complex at all"
    )]
    pub fn lower_builtin_type_generator(
        &self,
        expression: IdentOrTypeId,
        name: &Name,
        template_parameters: &mut TemplateParameters,
        result: &mut InferenceResult,
    ) -> Either<ConstructibleTypeGenerator, Type> {
        match name.as_str() {
            "array" => {
                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Array(ArrayType {
                        inner: TypeKind::Error.intern(self.db),
                        binding_array: false,
                        size: ArraySize::Dynamic,
                    }));
                }
                let array_template = self.array_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Array(ArrayType {
                        inner: array_template.r#type,
                        binding_array: false,
                        size: array_template.size,
                    })
                    .intern(self.db),
                )
            },
            "binding_array" => {
                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Array(ArrayType {
                        inner: TypeKind::Error.intern(self.db),
                        binding_array: true,
                        size: ArraySize::Dynamic,
                    }));
                }
                let array_template = self.array_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Array(ArrayType {
                        inner: array_template.r#type,
                        binding_array: true,
                        size: array_template.size,
                    })
                    .intern(self.db),
                )
            },
            "vec2" => {
                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Vector(VectorType {
                        size: VecSize::Two,
                        component_type: TypeKind::Error.intern(self.db),
                    }));
                }
                let component_type = self.vector_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Vector(VectorType {
                        size: VecSize::Two,
                        component_type,
                    })
                    .intern(self.db),
                )
            },
            "vec3" => {
                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Vector(VectorType {
                        size: VecSize::Three,
                        component_type: TypeKind::Error.intern(self.db),
                    }));
                }
                let component_type = self.vector_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Vector(VectorType {
                        size: VecSize::Three,
                        component_type,
                    })
                    .intern(self.db),
                )
            },
            "vec4" => {
                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Vector(VectorType {
                        size: VecSize::Four,
                        component_type: TypeKind::Error.intern(self.db),
                    }));
                }
                let component_type = self.vector_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Vector(VectorType {
                        size: VecSize::Four,
                        component_type,
                    })
                    .intern(self.db),
                )
            },
            name @ ("mat2x2" | "mat2x3" | "mat2x4" | "mat3x2" | "mat3x3" | "mat3x4" | "mat4x2"
            | "mat4x3" | "mat4x4") => {
                let (columns, rows) = match name {
                    "mat2x2" => (VecSize::Two, VecSize::Two),
                    "mat2x3" => (VecSize::Two, VecSize::Three),
                    "mat2x4" => (VecSize::Two, VecSize::Four),

                    "mat3x2" => (VecSize::Three, VecSize::Two),
                    "mat3x3" => (VecSize::Three, VecSize::Three),
                    "mat3x4" => (VecSize::Three, VecSize::Four),

                    "mat4x2" => (VecSize::Four, VecSize::Two),
                    "mat4x3" => (VecSize::Four, VecSize::Three),
                    "mat4x4" => (VecSize::Four, VecSize::Four),
                    #[expect(clippy::unreachable, reason = "no type patterns 😔")]
                    _ => unreachable!(),
                };

                if !template_parameters.has_next() {
                    return Either::Left(ConstructibleTypeGenerator::Matrix(MatrixType {
                        columns,
                        rows,
                        inner: TypeKind::Error.intern(self.db),
                    }));
                }
                let inner = self.matrix_template(expression, template_parameters, result);
                Either::Right(
                    TypeKind::Matrix(MatrixType {
                        columns,
                        rows,
                        inner,
                    })
                    .intern(self.db),
                )
            },

            // not constructible
            "ptr" => {
                let Ok(pointer_template) =
                    self.pointer_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Pointer(Pointer {
                        address_space: pointer_template.address_space,
                        inner: pointer_template.inner,
                        access_mode: pointer_template.access_mode,
                    })
                    .intern(self.db),
                )
            },
            "atomic" => {
                let inner = self.atomic_template(expression, template_parameters, result);
                Either::Right(TypeKind::Atomic(AtomicType { inner }).intern(self.db))
            },
            "texture_1d" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::D1,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_2d" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::D2,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_2d_array" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::D2,
                        arrayed: true,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_3d" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::D3,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_cube" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::Cube,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_cube_array" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::Cube,
                        arrayed: true,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_multisampled_2d" => {
                let Ok(sampled) =
                    self.texture_sampled_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::from_sampled(sampled, self.db),
                        dimension: TextureDimensionality::D2,
                        arrayed: false,
                        multisampled: true,
                    })
                    .intern(self.db),
                )
            },
            "texture_storage_1d" => {
                let Ok(storage_template) =
                    self.storage_texture_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::Storage(
                            storage_template.texel_format,
                            storage_template.access_mode,
                        ),
                        dimension: TextureDimensionality::D1,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_storage_2d" => {
                let Ok(storage_template) =
                    self.storage_texture_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::Storage(
                            storage_template.texel_format,
                            storage_template.access_mode,
                        ),
                        dimension: TextureDimensionality::D2,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_storage_2d_array" => {
                let Ok(storage_template) =
                    self.storage_texture_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::Storage(
                            storage_template.texel_format,
                            storage_template.access_mode,
                        ),
                        dimension: TextureDimensionality::D2,
                        arrayed: true,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            "texture_storage_3d" => {
                let Ok(storage_template) =
                    self.storage_texture_template(expression, template_parameters, result)
                else {
                    return Either::Right(TypeKind::Error.intern(self.db));
                };
                Either::Right(
                    TypeKind::Texture(TextureType {
                        kind: TextureKind::Storage(
                            storage_template.texel_format,
                            storage_template.access_mode,
                        ),
                        dimension: TextureDimensionality::D3,
                        arrayed: false,
                        multisampled: false,
                    })
                    .intern(self.db),
                )
            },
            // "texture_1d_array" => {
            //     unimplemented!()
            // },
            // "texture_storage_1d_array" => {
            //     unimplemented!()
            // },
            // "texture_multisampled_2d_array" => {
            //     unimplemented!()
            // },
            "ray_query" => Either::Right(self.lower_ray_query(template_parameters, result)),
            "acceleration_structure" => {
                Either::Right(self.lower_acceleration_structure(template_parameters, result))
            },
            _ => {
                // if you reached here, then you found something known in wgsl-types that is unknown in wgsl-analyzer
                // open a feature request!
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::ResolutionDiagnostic {
                        expression,
                        diagnostic: ResolutionDiagnostic::UnsupportedBuiltin { name: name.clone() },
                    },
                );
                Either::Right(self.error_type())
            },
        }
    }

    fn array_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> ArrayTemplate {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(1..=2),
            result,
        );
        let mut template_parameters = template_parameters.clone();
        let r#type = match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _)) => r#type,
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Type(TypeExpectation::Any),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            None => {
                // expect_n_templates emitted the error
                TypeKind::Error.intern(self.db)
            },
        };

        let size = match template_parameters.take_next() {
            Some((TypeOrValue::Instance(Instance::Literal(literal_instance)), _))
                if let Ok(array_size) = ArraySize::try_from(literal_instance) =>
            {
                array_size
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Value(ValueExpectation::IntegerScalar),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                // Fallback size
                ArraySize::Dynamic
            },
            // No template means that it is a dynamically sized array
            None => ArraySize::Dynamic,
        };

        ArrayTemplate { r#type, size }
    }

    fn vector_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Type {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(1..=1),
            result,
        );
        let mut template_parameters = template_parameters.clone();
        match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _))
                if let TypeKind::Scalar(scalar) = r#type.kind(self.db)
                    && !TypeKind::Scalar(scalar).is_abstract(self.db) =>
            {
                r#type
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Type(TypeExpectation::IntegerScalar),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            None => {
                // expect_n_templates emitted the error
                TypeKind::Error.intern(self.db)
            },
        }
    }

    fn matrix_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Type {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(1..=1),
            result,
        );
        let mut template_parameters = template_parameters.clone();
        match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _))
                if let TypeKind::Scalar(ScalarType::F16 | ScalarType::F32) =
                    r#type.kind(self.db) =>
            {
                r#type
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Type(TypeExpectation::IntegerScalar),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            None => {
                // expect_n_templates emitted the error
                TypeKind::Error.intern(self.db)
            },
        }
    }

    fn pointer_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Result<PointerTemplate, ()> {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(2..=3),
            result,
        );
        let mut template_parameters = template_parameters.clone();
        let address_space = match template_parameters.take_next() {
            Some((TypeOrValue::Enumerant(Enumerant::AddressSpace(address_space)), _)) => {
                address_space
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Enumerant(EnumerantExpectation::Kind(
                            EnumerantKind::AddressSpace,
                        )),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                return Err(());
            },
            None => {
                // expect_n_templates emitted the error
                return Err(());
            },
        };

        let inner = match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _))
                if let type_kind = r#type.kind(self.db)
                    && type_kind.is_storable() =>
            {
                r#type
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        // TODO: Suboptimal type expectation. It should say "a storable type"
                        // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1721
                        expected: TypeOrValueExpectation::Type(TypeExpectation::Any),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                self.error_type()
            },
            None => {
                // expect_n_templates emitted the error
                self.error_type()
            },
        };

        let access_mode = match template_parameters.take_next() {
            Some((
                template_parameter @ TypeOrValue::Enumerant(Enumerant::AccessMode(
                    AccessMode::ReadWrite | AccessMode::Write,
                )),
                expression,
            )) if address_space == AddressSpace::Uniform => {
                // uniform address space requires the read access mode
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Enumerant(EnumerantExpectation::Exact(
                            Enumerant::AccessMode(AccessMode::Read),
                        )),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                AccessMode::Read
            },
            Some((TypeOrValue::Enumerant(Enumerant::AccessMode(access_mode)), _)) => access_mode,
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Enumerant(EnumerantExpectation::Kind(
                            EnumerantKind::AccessMode,
                        )),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                return Err(());
            },
            None => address_space.default_access_mode(),
        };

        Ok(PointerTemplate {
            address_space,
            inner,
            access_mode,
        })
    }

    fn atomic_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Type {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(1..=1),
            result,
        );
        let mut template_parameters = template_parameters.clone();

        match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _))
                if let TypeKind::Scalar(
                    ScalarType::I32 | ScalarType::U32 | ScalarType::I64 | ScalarType::U64,
                ) = r#type.kind(self.db) =>
            {
                r#type
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Type(TypeExpectation::IntegerScalar),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            None => {
                // expect_n_templates emitted the error
                TypeKind::Error.intern(self.db)
            },
        }
    }

    fn texture_sampled_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Result<SampledType, ()> {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(1..=1),
            result,
        );
        let mut template_parameters = template_parameters.clone();

        match template_parameters.take_next() {
            Some((TypeOrValue::Type(r#type), _))
                if TypeKind::Scalar(ScalarType::I32) == r#type.kind(self.db) =>
            {
                Ok(SampledType::I32)
            },
            Some((TypeOrValue::Type(r#type), _))
                if TypeKind::Scalar(ScalarType::U32) == r#type.kind(self.db) =>
            {
                Ok(SampledType::U32)
            },
            Some((TypeOrValue::Type(r#type), _))
                if TypeKind::Scalar(ScalarType::F32) == r#type.kind(self.db) =>
            {
                Ok(SampledType::F32)
            },
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Type(TypeExpectation::IntegerScalar),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                Err(())
            },
            None => {
                // expect_n_templates emitted the error
                Err(())
            },
        }
    }

    fn storage_texture_template(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) -> Result<StorageTextureTemplate, ()> {
        self.expect_n_templates(
            expression,
            template_parameters,
            RangeInclusive::from(2..=2),
            result,
        );
        let mut template_parameters = template_parameters.clone();

        let texel_format = match template_parameters.take_next() {
            Some((TypeOrValue::Enumerant(Enumerant::TexelFormat(texel_format)), _)) => texel_format,
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Enumerant(EnumerantExpectation::Kind(
                            EnumerantKind::TexelFormat,
                        )),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                return Err(());
            },
            None => {
                // expect_n_templates emitted the error
                return Err(());
            },
        };

        let access_mode = match template_parameters.take_next() {
            Some((TypeOrValue::Enumerant(Enumerant::AccessMode(access_mode)), _)) => access_mode,
            Some((template_parameter, expression)) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected: TypeOrValueExpectation::Enumerant(EnumerantExpectation::Kind(
                            EnumerantKind::AccessMode,
                        )),
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );
                return Err(());
            },
            None => {
                // expect_n_templates emitted the error
                return Err(());
            },
        };
        Ok(StorageTextureTemplate {
            texel_format,
            access_mode,
        })
    }

    pub fn lower_builtin_enumerant(
        &self,
        expression: IdentOrTypeId,
        name: &Name,
        result: &mut InferenceResult,
    ) -> Lowered {
        if let Ok(enumerant) = Enumerant::from_str(name.as_str()) {
            Lowered::Enumerant(enumerant)
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::ResolutionDiagnostic {
                    expression,
                    diagnostic: ResolutionDiagnostic::UnresolvedName { name: name.clone() },
                },
            );
            Lowered::Type(self.error_type())
        }
    }

    #[expect(
        clippy::match_same_arms,
        reason = "better to write it this way because they are unrelated"
    )]
    pub fn lower_builtin_declaration(
        &self,
        expression: IdentOrTypeId,
        name: Name,
        result: &mut InferenceResult,
    ) -> Lowered {
        let literal_instance = match name.as_str() {
            "RAY_FLAG_NONE" => LiteralInstance::U32(0x0),
            "RAY_FLAG_FORCE_OPAQUE" => LiteralInstance::U32(0x1),
            "RAY_FLAG_FORCE_NO_OPAQUE" => LiteralInstance::U32(0x2),
            "RAY_FLAG_TERMINATE_ON_FIRST_HIT" => LiteralInstance::U32(0x4),
            "RAY_FLAG_SKIP_CLOSEST_HIT_SHADER" => LiteralInstance::U32(0x8),
            "RAY_FLAG_CULL_BACK_FACING" => LiteralInstance::U32(0x10),
            "RAY_FLAG_CULL_FRONT_FACING" => LiteralInstance::U32(0x20),
            "RAY_FLAG_CULL_OPAQUE" => LiteralInstance::U32(0x40),
            "RAY_FLAG_CULL_NO_OPAQUE" => LiteralInstance::U32(0x80),
            "RAY_FLAG_SKIP_TRIANGLES" => LiteralInstance::U32(0x100),
            "RAY_FLAG_SKIP_AABBS" => LiteralInstance::U32(0x200),
            "RAY_QUERY_INTERSECTION_NONE" => LiteralInstance::U32(0),
            "RAY_QUERY_INTERSECTION_TRIANGLE" => LiteralInstance::U32(1),
            "RAY_QUERY_INTERSECTION_GENERATED" => LiteralInstance::U32(2),
            "RAY_QUERY_INTERSECTION_AABB" => LiteralInstance::U32(3),
            _ => {
                // If you get here, something has gone very wrong.
                // Open a bug in wgsl-analyzer please.
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::ResolutionDiagnostic {
                        expression,
                        diagnostic: ResolutionDiagnostic::UnresolvedName { name: name.clone() },
                    },
                );
                return Lowered::Type(self.error_type());
            },
        };
        Lowered::BuiltinDeclaration(name, Instance::Literal(literal_instance))
    }

    fn lower_ray_query(
        &self,
        template_parameters: &mut TemplateParameters,
        result: &mut InferenceResult,
    ) -> Type {
        if !template_parameters.has_next() {
            return TypeKind::RayQuery(None).intern(self.db);
        }
        let acceleration_structure_tags = self.lower_tags_template(template_parameters, result);
        TypeKind::RayQuery(Some(acceleration_structure_tags)).intern(self.db)
    }

    fn lower_acceleration_structure(
        &self,
        template_parameters: &mut TemplateParameters,
        result: &mut InferenceResult,
    ) -> Type {
        if !template_parameters.has_next() {
            return TypeKind::AccelerationStructure(None).intern(self.db);
        }
        let acceleration_structure_tags = self.lower_tags_template(template_parameters, result);
        TypeKind::AccelerationStructure(Some(acceleration_structure_tags)).intern(self.db)
    }

    fn lower_tags_template(
        &self,
        template_parameters: &mut TemplateParameters,
        result: &mut InferenceResult,
    ) -> AccelerationStructureTags {
        let expected = TypeOrValueExpectation::Enumerant(EnumerantExpectation::Kind(
            EnumerantKind::AccelerationStructureTag,
        ));
        let mut acceleration_structure_tags = vec![];
        while let Some((template_parameter, expression)) = template_parameters.take_next() {
            if let TypeOrValue::Enumerant(Enumerant::AccelerationStructureTag(tag)) =
                template_parameter
            {
                acceleration_structure_tags.push(tag);
            } else {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateMismatch {
                        expression,
                        expected,
                        actual: pretty_type_or_value(self.db, &template_parameter),
                    },
                );

                return AccelerationStructureTags::new(Vec::new());
            }
        }
        AccelerationStructureTags::new(acceleration_structure_tags)
    }
}
struct ArrayTemplate {
    r#type: Type,
    size: ArraySize,
}

struct PointerTemplate {
    address_space: AddressSpace,
    inner: Type,
    access_mode: AccessMode,
}

struct StorageTextureTemplate {
    texel_format: TexelFormat,
    access_mode: AccessMode,
}
