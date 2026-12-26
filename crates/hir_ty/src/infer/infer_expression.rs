use std::{num::NonZeroU32, range::RangeInclusive};

use base_db::{EditionedFileId, Intern as _, Lookup as _};
use hir_def::{
    body::BindingId,
    db::{DefinitionWithBodyId, GlobalConstantId, GlobalVariableId, OverrideId, StructId},
    expression::{BinaryOperation, Expression, ExpressionId, UnaryOperator},
    expression_store::ExpressionStore,
    item_tree::Name,
    resolver::{ResolveKind, Resolver},
    signature::{FieldId, StructSignature},
    type_specifier::{IdentExpressionId, IdentOrTypeId, TypeSpecifierId},
};
use syntax::ExtensionsConfig;
use wgsl_types::{
    Instance,
    inst::LiteralInstance,
    syntax::{AccessMode, AddressSpace, Enumerant},
    tplt::TpltParam,
};

use crate::{
    db::HirDatabase,
    diagnostics::InferenceDiagnosticKind,
    function::{FunctionDetails, ResolvedFunctionId},
    infer::{
        InferenceResult, TypeExpectation,
        generics::TemplateParameters,
        wgsl_converter::{WgslTypeConverter, to_wgsl_binary_operator, to_wgsl_unary_operator},
    },
    lower::{ConstructibleTypeGenerator, DefaultTypes, LoweredKind, ResolvedCall},
    ty::{
        ArraySize, ArrayType, BuiltinStruct, IndexList, MatrixType, ParseIndexListError, Pointer,
        Reference, ScalarType, SwizzleView, Type, TypeKind, VecIndex, VectorType,
    },
};

/// Infers expressions and types, the two are deeply intertwined.
/// Accumulates results into an [`InferenceResult`].
pub struct ExpressionInferenceContext<'db> {
    pub(crate) db: &'db dyn HirDatabase,
    pub(crate) extensions: &'db ExtensionsConfig,
    pub(crate) store: &'db ExpressionStore,

    pub(crate) types: DefaultTypes,
}

impl<'db> ExpressionInferenceContext<'db> {
    pub fn new(
        db: &'db dyn HirDatabase,
        file_id: EditionedFileId,
        store: &'db ExpressionStore,
    ) -> Self {
        let types = DefaultTypes::new(db);
        let extensions = file_id.extensions(db);
        Self {
            db,
            extensions,
            store,
            types,
        }
    }

    #[expect(clippy::too_many_lines, reason = "match with many small cases")]
    pub(crate) fn infer_expression(
        &self,
        expression: ExpressionId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let r#type = match &self.store[expression] {
            Expression::Missing => self.error_type(), // this would be a parser error
            Expression::BinaryOperation {
                left_side,
                right_side,
                operation,
            } => self.infer_binary_op(
                expression,
                *left_side,
                *right_side,
                *operation,
                resolver,
                result,
            ),
            Expression::UnaryOperator {
                expression: inner_expression,
                operator,
            } => self.infer_unary_op(expression, *inner_expression, *operator, resolver, result),
            Expression::Field {
                expression: field_expression,
                name,
            } => self.infer_field_expression(expression, *field_expression, name, resolver, result),
            Expression::Call {
                identifier,
                arguments,
            } => {
                let r#type = self.infer_function_call(*identifier, arguments, resolver, result);
                if let Some(r#type) = r#type {
                    r#type
                } else {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::FunctionReturnsVoid { expression },
                    );
                    self.error_type()
                }
            },
            Expression::Index { left_side, index } => {
                let left_side = self.infer_expression(*left_side, resolver, result);
                let left_kind = left_side.kind(self.db);
                let index_type = self
                    .infer_expression(*index, resolver, result)
                    .loaded(self.db);
                let index_kind = index_type.kind(self.db);
                let index_inner = index_kind.unref(self.db);
                if !index_inner.is_index() {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::TypeMismatch {
                            expression: *index,
                            expected: TypeExpectation::IntegerIndex,
                            actual: index_type,
                        },
                    );
                }
                // The base may be a vector, matrix, or fixed-size array type, or a memory view to a vector, matrix, fixed-size array, or runtime-sized array type.
                match left_kind {
                    TypeKind::Reference(Reference {
                        address_space,
                        inner,
                        access_mode,
                    })
                    | TypeKind::Pointer(Pointer {
                        address_space,
                        inner,
                        access_mode,
                    }) if let TypeKind::Vector(vec) = inner.kind(self.db) => {
                        self.make_ref(vec.component_type, address_space, access_mode)
                    },
                    TypeKind::Vector(vec) => vec.component_type,
                    TypeKind::Reference(Reference {
                        address_space,
                        inner,
                        access_mode,
                    })
                    | TypeKind::Pointer(Pointer {
                        address_space,
                        inner,
                        access_mode,
                    }) if let TypeKind::Matrix(matrix_type) = inner.kind(self.db) => self.make_ref(
                        TypeKind::Vector(VectorType {
                            size: matrix_type.rows,
                            component_type: matrix_type.inner,
                        })
                        .intern(self.db),
                        address_space,
                        access_mode,
                    ),
                    TypeKind::Matrix(matrix_type) => TypeKind::Vector(VectorType {
                        size: matrix_type.rows,
                        component_type: matrix_type.inner,
                    })
                    .intern(self.db),
                    TypeKind::Reference(Reference {
                        address_space,
                        inner,
                        access_mode,
                    })
                    | TypeKind::Pointer(Pointer {
                        address_space,
                        inner,
                        access_mode,
                    }) if let TypeKind::Array(array) = inner.kind(self.db) => {
                        self.make_ref(array.inner, address_space, access_mode)
                    },
                    TypeKind::Array(array) => array.inner,
                    TypeKind::Reference(Reference {
                        address_space: _,
                        inner,
                        access_mode: _,
                    })
                    | TypeKind::Pointer(Pointer {
                        address_space: _,
                        inner,
                        access_mode: _,
                    }) if inner.kind(self.db) == TypeKind::Error => self.error_type(),
                    TypeKind::SwizzleView(SwizzleView {
                        address_space,
                        component_type,
                        vector_size: _,
                        index_list: _,
                    }) => {
                        // Swizzle views do not directly support indexing expressions.
                        // When an indexing expression clause appears after a swizzle view,
                        // the Swizzle View Load Rule is applied first to yield a vector value,
                        // and then the indexing expression is applied to that vector value.

                        // HOWEVER, we can shortcut that here since we know how that will go.
                        // Also, the spec implies that this returns a vector type rather than a reference to a vector.
                        self.make_ref(
                            component_type,
                            address_space,
                            // https://www.w3.org/TR/WGSL/#swizzle-view
                            // `p` is of type `ptr<AS,vecN<S>,read_write>`
                            AccessMode::ReadWrite,
                        )
                    },
                    TypeKind::Scalar(_)
                    | TypeKind::Atomic(_)
                    | TypeKind::Struct(_)
                    | TypeKind::BuiltinStruct(_)
                    | TypeKind::Texture(_)
                    | TypeKind::Sampler(_)
                    | TypeKind::RayQuery(_)
                    | TypeKind::AccelerationStructure(_)
                    | TypeKind::Reference(_)
                    | TypeKind::Pointer(_) => {
                        result.push_diagnostic(
                            self.store.store_source,
                            InferenceDiagnosticKind::ArrayAccessInvalidType {
                                expression,
                                r#type: left_side,
                            },
                        );
                        // nothing we can return here is useful
                        self.error_type()
                    },
                    // No need to create extra diagnostics for problems upstream
                    TypeKind::Error => self.error_type(),
                }
            },
            Expression::Literal(literal) => {
                let type_kind = match literal {
                    LiteralInstance::I32(_) => TypeKind::Scalar(ScalarType::I32),
                    LiteralInstance::U32(_) => TypeKind::Scalar(ScalarType::U32),
                    LiteralInstance::I64(_) => TypeKind::Scalar(ScalarType::I64),
                    LiteralInstance::U64(_) => TypeKind::Scalar(ScalarType::U64),
                    LiteralInstance::AbstractInt(_) => TypeKind::Scalar(ScalarType::AbstractInt),
                    LiteralInstance::F16(_) => TypeKind::Scalar(ScalarType::F16),
                    LiteralInstance::F32(_) => TypeKind::Scalar(ScalarType::F32),
                    LiteralInstance::F64(_) => TypeKind::Scalar(ScalarType::F64),
                    LiteralInstance::AbstractFloat(_) => {
                        TypeKind::Scalar(ScalarType::AbstractFloat)
                    },
                    LiteralInstance::Bool(_) => TypeKind::Scalar(ScalarType::Bool),
                };
                type_kind.intern(self.db)
            },
            Expression::Ident(ident_expression) => {
                self.infer_identifier_expression(*ident_expression, resolver, result)
            },
        };
        result.set_expression_type(expression, r#type);
        r#type
    }

    pub(crate) fn infer_expression_expect(
        &self,
        expression: ExpressionId,
        resolver: &Resolver<'_>,
        expected: TypeExpectation,
        result: &mut InferenceResult,
    ) -> Type {
        let r#type = self.infer_expression(expression, resolver, result);
        if !expected.matches(self.db, r#type) {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::TypeMismatch {
                    expression,
                    actual: r#type,
                    expected,
                },
            );
        }
        r#type
    }

    fn infer_field_expression(
        &self,
        expression: ExpressionId,
        field_expression: ExpressionId,
        name: &Name,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let expression_type = self.infer_expression(field_expression, resolver, result);
        if expression_type.is_err(self.db) {
            // the problem is upstream, so do not push a superfluous diagnostic
            // no more useful type to return here
            return self.error_type();
        }
        let (kind, ref_info) = match expression_type.kind(self.db) {
            TypeKind::Reference(Reference {
                address_space,
                inner,
                access_mode,
            })
            | TypeKind::Pointer(Pointer {
                address_space,
                inner,
                access_mode,
            }) => (inner.kind(self.db), Some((address_space, access_mode))),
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
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::Sampler(_)) => (kind, None),
        };

        match kind {
            TypeKind::Struct(r#struct) => {
                let r#type = self.infer_struct_field_expression(
                    expression,
                    field_expression,
                    name,
                    expression_type,
                    r#struct,
                    result,
                );
                match ref_info {
                    Some((address_space, access_mode)) => {
                        self.make_ref(r#type, address_space, access_mode)
                    },
                    None => r#type,
                }
            },
            // there are no storable builtin structs
            TypeKind::BuiltinStruct(builtin_struct) => self.infer_builtin_struct_field_expression(
                field_expression,
                name,
                expression_type,
                builtin_struct,
                result,
            ),
            TypeKind::Vector(vector_type) => self.infer_vector_access_expression(
                field_expression,
                name,
                expression_type,
                &vector_type,
                ref_info,
                result,
            ),
            // swizzling a swizzle is allowed!
            TypeKind::SwizzleView(swizzle_view) => self.infer_swizzle_view_expression(
                field_expression,
                name,
                expression_type,
                &swizzle_view,
                result,
            ),
            TypeKind::Error
            | TypeKind::Scalar(_)
            | TypeKind::Atomic(_)
            | TypeKind::Matrix(_)
            | TypeKind::Array(_)
            | TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::Reference(_)
            | TypeKind::Pointer(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::NoSuchField {
                        expression: field_expression,
                        name: name.clone(),
                        r#type: expression_type,
                    },
                );
                // no more useful type to return here
                self.error_type()
            },
        }
    }

    fn infer_function(
        &self,
        function: &FunctionDetails,
        arguments: &[(ExpressionId, Type)],
        callee: IdentExpressionId,
        result: &mut InferenceResult,
    ) -> Option<Type> {
        if function.parameters.len() == arguments.len() {
            for (expected, (actual_expression, actual_type)) in
                function.parameters().zip(arguments.iter().copied())
            {
                if !actual_type.is_convertible_to(expected, self.db) {
                    result.push_diagnostic(
                        self.store.store_source,
                        InferenceDiagnosticKind::TypeMismatch {
                            expression: actual_expression,
                            actual: actual_type,
                            expected: TypeExpectation::Exact(expected),
                        },
                    );
                }
            }
            function.return_type
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::FunctionCallArgCountMismatch {
                    expression: callee,
                    n_expected: function.parameters.len(),
                    n_actual: arguments.len(),
                },
            );
            Some(self.error_type())
        }
    }

    fn infer_unary_op(
        &self,
        expression: ExpressionId,
        operand: ExpressionId,
        operator: UnaryOperator,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let operand_type = self.infer_expression(operand, resolver, result);
        if operand_type.is_err(self.db) {
            return self.error_type();
        }
        if self.is_address_of_vector_component(operand, operator, resolver, result) {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::InvalidAddressOf { expression },
            );
            return self.error_type();
        }
        // Load rule does not apply to this specific operator because it has precondition `r: ref<AS,T,AM>`
        let expression_type = if operator == UnaryOperator::AddressOf {
            operand_type
        } else {
            operand_type.loaded(self.db)
        };
        let mut converter = WgslTypeConverter::new(self.db);
        match wgsl_types::builtin::type_unary_op(
            to_wgsl_unary_operator(operator),
            &converter.to_wgsl_types(expression_type),
        ) {
            Ok(r#type) => converter.from_wgsl_types(r#type),
            Err(error) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::WgslError {
                        expression,
                        message: error.to_string(),
                    },
                );
                self.error_type()
            },
        }
    }

    pub(crate) fn infer_binary_op(
        &self,
        expression: ExpressionId,
        left_side: ExpressionId,
        right_side: ExpressionId,
        operation: BinaryOperation,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let left_type = self.infer_expression(left_side, resolver, result);
        let right_type = self.infer_expression(right_side, resolver, result);

        if left_type.is_err(self.db) || right_type.is_err(self.db) {
            // no more useful type to return here
            return self.error_type();
        }
        let mut converter = WgslTypeConverter::new(self.db);
        match wgsl_types::builtin::type_binary_op(
            to_wgsl_binary_operator(operation),
            &converter.to_wgsl_types(left_type.loaded(self.db)),
            &converter.to_wgsl_types(right_type.loaded(self.db)),
        ) {
            Ok(r#type) => converter.from_wgsl_types(r#type),
            Err(error) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::WgslError {
                        expression,
                        message: error.to_string(),
                    },
                );
                self.error_type()
            },
        }
    }
    fn infer_identifier_expression(
        &self,
        ident_expression: IdentExpressionId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let lowered =
            self.lower_ident_or_type(IdentOrTypeId::Ident(ident_expression), resolver, result);

        match lowered {
            Lowered::GlobalConstant(id) => {
                InferenceResult::of(self.db, DefinitionWithBodyId::GlobalConstant(id)).return_type
            },
            Lowered::GlobalVariable(id) => {
                InferenceResult::of(self.db, DefinitionWithBodyId::GlobalVariable(id)).return_type
            },
            Lowered::Override(id) => {
                InferenceResult::of(self.db, DefinitionWithBodyId::Override(id)).return_type
            },
            Lowered::Local(id) => result.type_of_binding[id],
            Lowered::BuiltinDeclaration(_, value) => {
                let converter = WgslTypeConverter::new(self.db);

                converter.from_wgsl_types(wgsl_types::ty::Ty::ty(&value))
            },
            Lowered::Type(_)
            | Lowered::ConstructibleTypeGenerator(_)
            | Lowered::Function(_)
            | Lowered::BuiltinFunction(_, _)
            | Lowered::Enumerant(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Ident(ident_expression),
                        expected: LoweredKind::Variable,
                        actual: lowered.kind(),
                    },
                );
                self.error_type()
            },
            Lowered::Error => self.error_type(),
        }
    }
    fn infer_vector_access_expression(
        &self,
        field_expression: ExpressionId,
        name: &Name,
        expression_type: Type,
        vector_type: &VectorType,
        is_ref: Option<(AddressSpace, AccessMode)>,
        result: &mut InferenceResult,
    ) -> Type {
        let index_out_of_bounds = |index: VecIndex| index.as_u8() > vector_type.size.as_u8();
        let mut error = || {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoSuchField {
                    expression: field_expression,
                    name: name.clone(),
                    r#type: expression_type,
                },
            );
            self.error_type()
        };
        match IndexList::parse_name(name) {
            Err(
                ParseIndexListError::InvalidLetter
                | ParseIndexListError::MixingSwizzles
                | ParseIndexListError::MoreThanFour,
            ) => error(),
            Err(ParseIndexListError::One(index)) => {
                if index_out_of_bounds(index) {
                    error()
                } else if let Some((address_space, access_mode)) = is_ref {
                    self.make_ref(vector_type.component_type, address_space, access_mode)
                } else {
                    vector_type.component_type
                }
            },
            Ok(index_list) => {
                if index_list.iter().copied().any(index_out_of_bounds) {
                    error()
                } else if let Some((address_space, AccessMode::ReadWrite)) = is_ref {
                    // TODO: gate behind enable extension
                    TypeKind::SwizzleView(SwizzleView {
                        address_space,
                        component_type: vector_type.component_type,
                        vector_size: vector_type.size,
                        index_list,
                    })
                    .intern(self.db)
                } else {
                    TypeKind::Vector(VectorType {
                        size: index_list.length,
                        component_type: vector_type.component_type,
                    })
                    .intern(self.db)
                }
            },
        }
    }

    fn infer_swizzle_view_expression(
        &self,
        field_expression: ExpressionId,
        name: &Name,
        expression_type: Type,
        swizzle_view: &SwizzleView,
        result: &mut InferenceResult,
    ) -> Type {
        let index_out_of_bounds =
            |index: VecIndex| index.as_u8() > swizzle_view.vector_size.as_u8();
        let mut error = || {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoSuchField {
                    expression: field_expression,
                    name: name.clone(),
                    r#type: expression_type,
                },
            );
            self.error_type()
        };
        match IndexList::parse_name(name) {
            Err(
                crate::ty::ParseIndexListError::InvalidLetter
                | crate::ty::ParseIndexListError::MixingSwizzles
                | crate::ty::ParseIndexListError::MoreThanFour,
            ) => error(),
            Err(ParseIndexListError::One(index)) => {
                if index_out_of_bounds(index) {
                    return error();
                }
                self.make_ref(
                    swizzle_view.component_type,
                    swizzle_view.address_space,
                    AccessMode::ReadWrite,
                )
            },
            Ok(index_list) => {
                if index_list.iter().copied().any(index_out_of_bounds) {
                    return error();
                }
                TypeKind::SwizzleView(SwizzleView {
                    address_space: swizzle_view.address_space,
                    component_type: swizzle_view.component_type,
                    vector_size: u8::try_from(name.as_str().len())
                        .unwrap()
                        .try_into()
                        .unwrap(),
                    index_list,
                })
                .intern(self.db)
            },
        }
    }

    /// Lowers the field expression: `struct_value.name`.
    fn infer_struct_field_expression(
        &self,
        expression: ExpressionId,
        field_expression: ExpressionId,
        name: &Name,
        expression_type: Type,
        r#struct: StructId,
        result: &mut InferenceResult,
    ) -> Type {
        let struct_data = StructSignature::of(self.db, r#struct);
        let field_types = &self.db.field_types(r#struct).0;
        if let Some(field) = struct_data.field(name) {
            result.set_field_resolution(expression, FieldId { r#struct, field });
            field_types[field]
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoSuchField {
                    expression: field_expression,
                    name: name.clone(),
                    r#type: expression_type,
                },
            );
            self.error_type()
        }
    }

    /// Lowers the field expression: `builtin_struct_value.name`.
    fn infer_builtin_struct_field_expression(
        &self,
        field_expression: ExpressionId,
        name: &Name,
        expression_type: Type,
        builtin_struct: BuiltinStruct,
        result: &mut InferenceResult,
    ) -> Type {
        if let Some((_, field_type)) = builtin_struct
            .fields
            .into_iter()
            .find(|(field_name, _)| field_name.as_str() == name.as_str())
        {
            field_type
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoSuchField {
                    expression: field_expression,
                    name: name.clone(),
                    r#type: expression_type,
                },
            );
            self.error_type()
        }
    }

    /// Lowers the function call expression: `identifier(arguments)`.
    pub(crate) fn infer_function_call(
        &self,
        // https://www.w3.org/TR/WGSL/#callee
        callee: IdentExpressionId,
        arguments: &[ExpressionId],
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Option<Type> {
        let arguments: Vec<_> = arguments
            .iter()
            .map(|&argument| {
                (
                    argument,
                    self.infer_expression(argument, resolver, result)
                        .loaded(self.db),
                )
            })
            .collect();

        let lowered = self.lower_ident_or_type(IdentOrTypeId::Ident(callee), resolver, result);

        match lowered {
            Lowered::Type(r#type) => {
                Some(self.infer_type_constructor(callee, r#type, &arguments, result))
            },
            Lowered::ConstructibleTypeGenerator(generator) => {
                Some(self.infer_type_generator(callee, generator, &arguments, result))
            },
            // Lowered::BuiltinConstructor(name, template) => {
            //     if argument_types
            //         .iter()
            //         .any(|r#type| r#type.is_err(self.db))
            //     {
            //         // cancel inference if an error is already known
            //         return self.error_type();
            //     }
            //     self.infer_builtin_constructor(expression, argument_types, store, template, name)
            // },
            Lowered::Function(id) => {
                let details = id.lookup(self.db);
                result
                    .call_resolutions
                    .insert(callee, ResolvedCall::Function(id));
                self.infer_function(details, &arguments, callee, result)
            },
            Lowered::BuiltinFunction(name, template) => {
                let argument_types = arguments
                    .iter()
                    .map(|(_, r#type)| *r#type)
                    .collect::<Vec<_>>();

                if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
                    return Some(self.error_type());
                }
                self.infer_builtin_function(callee, &argument_types, template, &name, result)
            },
            // uncallable as `identifier()`
            Lowered::Enumerant(_)
            | Lowered::GlobalConstant(_)
            | Lowered::BuiltinDeclaration(_, _)
            | Lowered::GlobalVariable(_)
            | Lowered::Override(_)
            | Lowered::Local(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Ident(callee),
                        expected: LoweredKind::Function,
                        actual: lowered.kind(),
                    },
                );
                Some(self.error_type())
            },
            Lowered::Error => Some(self.error_type()),
        }
    }

    fn infer_builtin_function(
        &self,
        expression: IdentExpressionId,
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
                    InferenceDiagnosticKind::WgslErrorForFunction {
                        expression,
                        message: error.to_string(),
                    },
                );
                Some(self.error_type())
            },
        }
    }

    /// Constructor for a type with a fully specified template.
    fn infer_type_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        result: &mut InferenceResult,
    ) -> Type {
        if !r#type.is_constructible(self.db) && !r#type.is_err(self.db) {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NotConstructible { expression, r#type },
            );
            // continue with inference just to give me helpful diagnostics and types
        }
        match r#type.kind(self.db) {
            TypeKind::Scalar(scalar_type) => {
                self.infer_scalar_constructor(expression, r#type, arguments, scalar_type, result)
            },
            TypeKind::Array(array_type) => {
                self.infer_array_constructor(expression, r#type, arguments, &array_type, result)
            },
            TypeKind::Vector(vector_type) => {
                self.infer_vector_constructor(expression, r#type, arguments, &vector_type, result)
            },
            TypeKind::Matrix(matrix_type) => {
                self.infer_matrix_constructor(expression, r#type, arguments, &matrix_type, result)
            },
            TypeKind::Struct(struct_id) => {
                self.infer_struct_constructor(expression, r#type, arguments, struct_id, result)
            },
            TypeKind::BuiltinStruct(builtin_struct) => self.infer_builtin_struct_constructor(
                expression,
                r#type,
                arguments,
                &builtin_struct,
                result,
            ),

            // Never constructible
            TypeKind::Texture(_)
            | TypeKind::Sampler(_)
            | TypeKind::Pointer(_)
            | TypeKind::Atomic(_)
            | TypeKind::RayQuery(_)
            | TypeKind::AccelerationStructure(_)
            | TypeKind::SwizzleView(_)
            | TypeKind::Reference(_) => {
                debug_assert!(
                    !result.diagnostics.is_empty(),
                    "there is already a diagnostic above"
                );
                r#type // doesn't hurt to be helpful
            },
            TypeKind::Error => r#type,
        }
    }

    fn infer_array_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        array_type: &ArrayType,
        result: &mut InferenceResult,
    ) -> Type {
        if arguments.is_empty() {
            return r#type;
        }
        // validate types
        for (argument_expression, argument_type) in arguments {
            if !argument_type.is_convertible_to(array_type.inner, self.db) {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TypeMismatch {
                        expression: *argument_expression,
                        expected: TypeExpectation::Exact(array_type.inner),
                        actual: *argument_type,
                    },
                );
            }
        }
        // validate arity
        #[expect(
            clippy::as_conversions,
            reason = "constructing an array with too many parameters is an error anyway"
        )]
        if let ArraySize::Constant(size) = array_type.size
            && arguments.len() != size.get() as usize
        {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::FunctionCallArgCountMismatch {
                    expression,
                    n_expected: size.get() as usize,
                    n_actual: arguments.len(),
                },
            );
        }
        r#type
    }

    fn infer_vector_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        vec: &VectorType,
        result: &mut InferenceResult,
    ) -> Type {
        let mut converter = WgslTypeConverter::new(self.db);
        let template = &[TpltParam::Type(converter.to_wgsl_types(vec.component_type))];
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return r#type;
        }
        let wgsl_arguments = converter.to_wt_vec(&argument_types);
        let construction_result =
            wgsl_types::builtin::type_ctor(vec.name(), Some(template), &wgsl_arguments);

        if construction_result.is_err() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoConstructor {
                    expression,
                    r#type,
                    parameters: arguments.iter().map(|(_, r#type)| *r#type).collect(),
                },
            );
        }
        r#type
    }

    fn infer_matrix_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        matrix: &MatrixType,
        result: &mut InferenceResult,
    ) -> Type {
        // https://www.w3.org/TR/WGSL/#zero-value-builtin-function
        if arguments.is_empty() {
            return r#type;
        }
        let mut converter = WgslTypeConverter::new(self.db);
        let template = &[TpltParam::Type(converter.to_wgsl_types(matrix.inner))];
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return r#type;
        }
        let wgsl_arguments = converter.to_wt_vec(&argument_types);
        let construction_result =
            wgsl_types::builtin::type_ctor(matrix.name(), Some(template), &wgsl_arguments);
        if construction_result.is_err() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoConstructor {
                    expression,
                    r#type,
                    parameters: argument_types,
                },
            );
        }
        r#type
    }

    /// Constructor for just a type name.
    fn infer_type_generator(
        &self,
        expression: IdentExpressionId,
        generator: ConstructibleTypeGenerator,
        arguments: &[(ExpressionId, Type)],
        result: &mut InferenceResult,
    ) -> Type {
        match generator {
            ConstructibleTypeGenerator::Array(array) => {
                self.infer_array_generator(expression, arguments, &array, result)
            },
            ConstructibleTypeGenerator::Vector(vector) => {
                self.infer_vector_generator(expression, arguments, &vector, result)
            },
            ConstructibleTypeGenerator::Matrix(matrix) => {
                self.infer_matrix_generator(expression, arguments, &matrix, result)
            },
        }
    }

    fn infer_array_generator(
        &self,
        expression: IdentExpressionId,
        arguments: &[(ExpressionId, Type)],
        array_type: &ArrayType,
        result: &mut InferenceResult,
    ) -> Type {
        let incomplete_type = || TypeKind::Array(array_type.clone()).intern(self.db);
        let Some((_, mut first_argument_type)) = arguments.first().copied() else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoOverload {
                    expression,
                    name: array_type.name().into(),
                    parameters: vec![],
                },
            );
            return incomplete_type();
        };

        // all of the following arguments must be the same type as the first argument
        for (argument_expression, argument_type) in &arguments[1..] {
            if argument_type.is_convertible_to(first_argument_type, self.db) {
                // Everything is as intended
            } else if first_argument_type.is_convertible_to(*argument_type, self.db) {
                // Narrowing the expected type
                first_argument_type = *argument_type;
            } else {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TypeMismatch {
                        expression: *argument_expression,
                        expected: TypeExpectation::Exact(first_argument_type),
                        actual: *argument_type,
                    },
                );
            }
        }
        if let Ok(length) = u32::try_from(arguments.len())
            && let Ok(array_size) = NonZeroU32::try_from(length)
        {
            TypeKind::Array(ArrayType {
                inner: first_argument_type,
                binding_array: false,
                size: ArraySize::Constant(array_size),
            })
            .intern(self.db)
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::FunctionCallArgCountMismatch {
                    expression,
                    #[expect(clippy::as_conversions, reason = "usize always holds a u32")]
                    n_expected: ArraySize::MAX.get() as usize,
                    n_actual: arguments.len(),
                },
            );
            TypeKind::Array(ArrayType {
                inner: first_argument_type,
                binding_array: false,
                size: ArraySize::Constant(ArraySize::MAX),
            })
            .intern(self.db)
        }
    }

    fn infer_vector_generator(
        &self,
        expression: IdentExpressionId,
        arguments: &[(ExpressionId, Type)],
        vector_type: &VectorType,
        result: &mut InferenceResult,
    ) -> Type {
        let incomplete_type = || TypeKind::Vector(vector_type.clone()).intern(self.db);
        // See note in WGSL reference:
        // Note: Zero-filled vectors of AbstractInt can be written as vec2(), vec3(), and vec4().
        // https://www.w3.org/TR/WGSL/#zero-value-builtin-function
        if arguments.is_empty() {
            return TypeKind::Vector(VectorType {
                size: vector_type.size,
                component_type: TypeKind::Scalar(ScalarType::AbstractInt).intern(self.db),
            })
            .intern(self.db);
        }
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return incomplete_type();
        }
        let mut converter = WgslTypeConverter::new(self.db);
        let wgsl_arguments = converter.to_wt_vec(&argument_types);
        if let Ok(inferred_type) =
            wgsl_types::builtin::type_ctor(vector_type.name(), None, &wgsl_arguments)
        {
            converter.from_wgsl_types(inferred_type)
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoOverload {
                    expression,
                    name: vector_type.name().into(),
                    parameters: argument_types,
                },
            );
            incomplete_type()
        }
    }

    fn infer_matrix_generator(
        &self,
        expression: IdentExpressionId,
        arguments: &[(ExpressionId, Type)],
        matrix_type: &MatrixType,
        result: &mut InferenceResult,
    ) -> Type {
        let incomplete_type = || TypeKind::Matrix(matrix_type.clone()).intern(self.db);
        // using the zero-value constructor is impossible because the template wasn't written
        if arguments.is_empty() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoOverload {
                    expression,
                    name: matrix_type.name().into(),
                    parameters: vec![],
                },
            );
            return incomplete_type();
        }
        let name = matrix_type.name();
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return incomplete_type();
        }
        let mut converter = WgslTypeConverter::new(self.db);
        let wgsl_arguments = converter.to_wt_vec(&argument_types);
        if let Ok(inferred_type) = wgsl_types::builtin::type_ctor(name, None, &wgsl_arguments) {
            converter.from_wgsl_types(inferred_type)
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoOverload {
                    expression,
                    name: matrix_type.name().into(),
                    parameters: argument_types,
                },
            );
            incomplete_type()
        }
    }

    fn infer_scalar_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        scalar_type: ScalarType,
        result: &mut InferenceResult,
    ) -> Type {
        // https://www.w3.org/TR/WGSL/#zero-value-builtin-function
        if arguments.is_empty() {
            return r#type;
        }
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return r#type;
        }
        let mut converter = WgslTypeConverter::new(self.db);
        let wgsl_arguments = converter.to_wt_vec(&argument_types);
        if let Ok(inferred_type) =
            wgsl_types::builtin::type_ctor(scalar_type.name(), None, &wgsl_arguments)
        {
            converter.from_wgsl_types(inferred_type)
        } else {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::NoConstructor {
                    expression,
                    r#type,
                    parameters: argument_types,
                },
            );
            r#type
        }
    }

    fn infer_struct_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        struct_id: StructId,
        result: &mut InferenceResult,
    ) -> Type {
        // https://www.w3.org/TR/WGSL/#zero-value-builtin-function
        if arguments.is_empty() {
            return r#type;
        }
        let signature = StructSignature::of(self.db, struct_id);
        if arguments.len() != signature.fields.len() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::FunctionCallArgCountMismatch {
                    expression,
                    n_expected: signature.fields.len(),
                    n_actual: arguments.len(),
                },
            );
            return self.error_type();
        }
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return r#type;
        }

        let field_types = &self.db.field_types(struct_id).0;
        let mut has_errors = false;
        for ((_, field_type), (argument_expression, argument_type)) in
            field_types.iter().zip(arguments.iter())
        {
            if !argument_type.is_convertible_to(*field_type, self.db) {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TypeMismatch {
                        expression: *argument_expression,
                        expected: TypeExpectation::from_type(*field_type),
                        actual: *argument_type,
                    },
                );
                has_errors = true;
            }
        }

        if has_errors {
            self.error_type()
        } else {
            r#type
        }
    }

    fn infer_builtin_struct_constructor(
        &self,
        expression: IdentExpressionId,
        r#type: Type,
        arguments: &[(ExpressionId, Type)],
        builtin_struct: &BuiltinStruct,
        result: &mut InferenceResult,
    ) -> Type {
        // https://www.w3.org/TR/WGSL/#zero-value-builtin-function
        if arguments.is_empty() {
            return r#type;
        }
        if arguments.len() != builtin_struct.fields.len() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::FunctionCallArgCountMismatch {
                    expression,
                    n_expected: builtin_struct.fields.len(),
                    n_actual: arguments.len(),
                },
            );
            return self.error_type();
        }
        let argument_types = arguments
            .iter()
            .map(|(_, r#type)| *r#type)
            .collect::<Vec<_>>();
        if argument_types.iter().any(|r#type| r#type.is_err(self.db)) {
            return r#type;
        }

        let mut has_errors = false;
        for ((_, field_type), (argument_expression, argument_type)) in
            builtin_struct.fields.iter().zip(arguments.iter())
        {
            if !argument_type.is_convertible_to(*field_type, self.db) {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TypeMismatch {
                        expression: *argument_expression,
                        expected: TypeExpectation::from_type(*field_type),
                        actual: *argument_type,
                    },
                );
                has_errors = true;
            }
        }

        if has_errors {
            self.error_type()
        } else {
            r#type
        }
    }

    fn is_address_of_vector_component(
        &self,
        expression: ExpressionId,
        operator: UnaryOperator,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> bool {
        if operator != UnaryOperator::AddressOf {
            return false;
        }

        #[expect(clippy::wildcard_enum_match_arm, reason = "too long")]
        let left_side = match &self.store[expression] {
            Expression::Index {
                left_side,
                index: _,
            } => left_side,
            Expression::Field {
                expression: left_side,
                name,
            } if name.as_str().len() == 1 => left_side,
            _ => return false,
        };

        let TypeKind::Reference(Reference {
            inner,
            address_space: _,
            access_mode: _,
        }) = self
            .infer_expression(*left_side, resolver, result)
            .kind(self.db)
        else {
            return false;
        };

        matches!(inner.kind(self.db), TypeKind::Vector(_))
    }

    fn make_ref(
        &self,
        r#type: Type,
        address_space: AddressSpace,
        access_mode: AccessMode,
    ) -> Type {
        debug_assert!(!matches!(
            r#type.kind(self.db),
            TypeKind::Reference(_) | TypeKind::Pointer(_)
        ));
        TypeKind::Reference(Reference {
            address_space,
            inner: r#type,
            access_mode,
        })
        .intern(self.db)
    }

    #[must_use]
    pub(crate) const fn error_type(&self) -> Type {
        self.types.error
    }
}

impl ExpressionInferenceContext<'_> {
    pub fn lower_ident_or_type(
        &self,
        expression: IdentOrTypeId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Lowered {
        // TODO: Change the ordering. This should stupidly return the resolved type
        // And the caller should handle template arguments and construct the final type.
        // (Cause for function overloads, we first have to narrow down the exact function using the argument's types.)
        let path = match expression {
            IdentOrTypeId::Ident(index) => &self.store[index].path,
            IdentOrTypeId::Type(index) => &self.store[index].path,
        };
        let template_parameters = match expression {
            IdentOrTypeId::Ident(index) => &self.store[index].template_parameters,
            IdentOrTypeId::Type(index) => &self.store[index].template_parameters,
        };

        let resolved_type = resolver.resolve_path(self.db, path);
        let mut template_parameters =
            self.eval_template_args(template_parameters, resolver, result);
        match resolved_type {
            Ok(ResolveKind::TypeAlias(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::Type(self.db.type_alias_type(id).0)
            },
            Ok(ResolveKind::Struct(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::Type(TypeKind::Struct(id).intern(self.db))
            },
            Ok(ResolveKind::Function(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::Function(self.db.function_type(id))
            },
            Ok(ResolveKind::GlobalConstant(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::GlobalConstant(id)
            },
            Ok(ResolveKind::GlobalVariable(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::GlobalVariable(id)
            },
            Ok(ResolveKind::Override(id)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::Override(id)
            },
            Ok(ResolveKind::Local(local, _function_parent)) => {
                self.expect_no_template(&template_parameters, result);
                Lowered::Local(local)
            },
            Ok(ResolveKind::BuiltinFunction(name)) => {
                Lowered::BuiltinFunction(name, Some(template_parameters))
            },
            Ok(ResolveKind::BuiltinType(name) | ResolveKind::BuiltinTypeConstructor(name)) => {
                self.lower_builtin_type(name, expression, &template_parameters, result)
            },
            Ok(ResolveKind::BuiltinTypeGenerator(name)) => {
                match self.lower_builtin_type_generator(
                    expression,
                    &name,
                    &mut template_parameters,
                    result,
                ) {
                    either::Either::Left(generator) => {
                        Lowered::ConstructibleTypeGenerator(generator)
                    },
                    either::Either::Right(r#type) => Lowered::Type(r#type),
                }
            },
            Ok(ResolveKind::BuiltinEnumerant(name)) => {
                self.expect_no_template(&template_parameters, result);
                self.lower_builtin_enumerant(expression, &name, result)
            },
            Ok(ResolveKind::BuiltinDeclaration(name)) => {
                self.expect_no_template(&template_parameters, result);
                self.lower_builtin_declaration(expression, name, result)
            },
            Err(diagnostic) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::ResolutionDiagnostic {
                        expression,
                        diagnostic,
                    },
                );
                Lowered::Error
            },
        }
    }

    pub fn lower_type(
        &self,
        type_specifier_id: TypeSpecifierId,
        resolver: &Resolver<'_>,
        result: &mut InferenceResult,
    ) -> Type {
        let lowered =
            self.lower_ident_or_type(IdentOrTypeId::Type(type_specifier_id), resolver, result);
        match lowered {
            Lowered::Type(r#type) => r#type,
            Lowered::ConstructibleTypeGenerator(generator) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::TemplateCountMismatch {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: generator.expected_template_count(),
                        actual: 0,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::GlobalConstant(_) | Lowered::BuiltinDeclaration(_, _) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Constant,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::Enumerant(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Enumerant,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::Function(_) | Lowered::BuiltinFunction(_, _) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Function,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::Local(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Local,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::Override(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Override,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::GlobalVariable(_) => {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedLoweredKind {
                        expression: IdentOrTypeId::Type(type_specifier_id),
                        expected: LoweredKind::Type,
                        actual: LoweredKind::Variable,
                    },
                );
                TypeKind::Error.intern(self.db)
            },
            Lowered::Error => TypeKind::Error.intern(self.db),
        }
    }

    pub(crate) fn expect_no_template(
        &self,
        template_parameters: &TemplateParameters,
        result: &mut InferenceResult,
    ) {
        if template_parameters.len() == 0 {
            return;
        }
        let mut iter = template_parameters.clone();
        while let Some((_, template_expression)) = iter.take_next() {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::UnexpectedTemplateArgument {
                    expression: template_expression,
                },
            );
        }
    }

    pub(crate) fn expect_n_templates(
        &self,
        expression: IdentOrTypeId,
        template_parameters: &TemplateParameters,
        expected: RangeInclusive<usize>,
        result: &mut InferenceResult,
    ) {
        if template_parameters.len() < expected.start {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::TemplateCountMismatch {
                    expression,
                    expected,
                    actual: template_parameters.len(),
                },
            );
        } else if template_parameters.len() > expected.last {
            result.push_diagnostic(
                self.store.store_source,
                InferenceDiagnosticKind::TemplateCountMismatch {
                    expression,
                    expected,
                    actual: template_parameters.len(),
                },
            );
            let mut template = template_parameters.clone();
            for _ in expected {
                std::mem::drop(template.take_next());
            }
            while let Some((_, template_expression)) = template.take_next() {
                result.push_diagnostic(
                    self.store.store_source,
                    InferenceDiagnosticKind::UnexpectedTemplateArgument {
                        expression: template_expression,
                    },
                );
            }
        }
    }
}
/// A lowered type, or the definition of an item.
/// Also covers built-ins.
pub enum Lowered {
    Type(Type),
    ConstructibleTypeGenerator(ConstructibleTypeGenerator),
    Function(ResolvedFunctionId),
    GlobalConstant(GlobalConstantId),
    GlobalVariable(GlobalVariableId),
    Override(OverrideId),
    Local(BindingId),
    Enumerant(Enumerant),
    BuiltinFunction(Name, Option<TemplateParameters>),
    // BuiltinConstructor(Name, Option<TemplateParameters>),
    BuiltinDeclaration(Name, Instance),
    Error,
}

impl Lowered {
    #[must_use]
    pub const fn kind(&self) -> LoweredKind {
        match self {
            Self::Type(_) => LoweredKind::Type,
            Self::ConstructibleTypeGenerator(_) => LoweredKind::TypeGenerator,
            Self::Function(_) | Self::BuiltinFunction(_, _) => LoweredKind::Function,
            Self::GlobalConstant(_) | Self::BuiltinDeclaration(_, _) => LoweredKind::Constant,
            Self::GlobalVariable(_) => LoweredKind::Variable,
            Self::Override(_) => LoweredKind::Override,
            Self::Local(_) => LoweredKind::Local,
            Self::Enumerant(_) => LoweredKind::Enumerant,
            Self::Error => LoweredKind::Error,
        }
    }
}
