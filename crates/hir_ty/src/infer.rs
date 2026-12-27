pub mod builtin;
pub mod eval;
pub mod expectation;
pub mod generics;
pub mod infer_expression;
mod wgsl_converter;

use std::ops::Index;

use base_db::{Intern as _, Lookup as _};
use either::Either;
use hir_def::{
    HasSource as _,
    body::{BindingId, Body, ExpressionBody, scope::ExprScopes},
    db::{DefinitionWithBodyId, DefinitionWithExpressionBodyId, ModuleDefinitionId},
    expression::{Expression, ExpressionId, Statement, StatementId, SwitchCaseSelector},
    expression_store::{ExpressionStore, ExpressionStoreSource},
    item_tree::Name,
    resolver::Resolver,
    signature::{
        AssertStatementSignature, ConstantSignature, FieldId, FunctionSignature, OverrideSignature,
        StructSignature, TypeAliasSignature, VariableSignature,
    },
    type_specifier::{IdentExpressionId, TypeSpecifierId},
};
use la_arena::ArenaMap;
use rustc_hash::FxHashMap;
use wgsl_types::syntax::{AccessMode, AddressSpace, Enumerant};

pub use crate::infer::expectation::{TypeExpectation, TypeOrValueExpectation, ValueExpectation};
use crate::{
    db::HirDatabase,
    diagnostics::{InferenceDiagnostic, InferenceDiagnosticKind},
    infer::{generics::TypeOrValue, infer_expression::ExpressionInferenceContext},
    lower::{DefaultTypes, ResolvedCall},
    ty::{Reference, ScalarType, Type, TypeKind},
};

#[salsa::tracked]
impl InferenceResult {
    /// Infers the type of a function.
    pub fn of_body(
        db: &dyn HirDatabase,
        definition: DefinitionWithBodyId,
    ) -> &Self {
        infer_query_body(db, definition)
    }

    /// Infers the type of a global item.
    /// For `const`s and co, it first uses the specified type,
    /// and then uses the body (expression) to infer the return type.
    pub fn of_expression_body(
        db: &dyn HirDatabase,
        definition: DefinitionWithExpressionBodyId,
    ) -> &Self {
        infer_query_expression_body(db, definition)
    }
}

#[salsa::tracked(returns(ref), cycle_result = infer_cycle_result_body)]
fn infer_query_body(
    db: &dyn HirDatabase,
    definition: DefinitionWithBodyId,
) -> InferenceResult {
    let resolver = definition.resolver(db);
    let body = Body::of(db, definition);
    let mut context = InferenceContext::new(db, definition.into(), resolver);

    match definition {
        DefinitionWithBodyId::Function(function) => {
            let data = FunctionSignature::of(db, function);
            let return_type = context.collect_fn(data, body);
            context.infer_body(body, return_type, AbstractHandling::Concretize);
        },
    }

    context.resolve_all()
}

#[salsa::tracked(returns(ref), cycle_result = infer_cycle_result_expression_body    )]
fn infer_query_expression_body(
    db: &dyn HirDatabase,
    definition: DefinitionWithExpressionBodyId,
) -> InferenceResult {
    let resolver = definition.resolver(db);
    let body = ExpressionBody::of(db, definition);
    let mut context = InferenceContext::new(db, definition.into(), resolver);

    match definition {
        DefinitionWithExpressionBodyId::GlobalVariable(variable) => {
            let data = VariableSignature::of(db, variable);
            let return_type = context.collect_global_variable(data);
            context.infer_expression_body(body, return_type, AbstractHandling::Concretize);
            context.infer_global_variable(data, body);
        },
        DefinitionWithExpressionBodyId::GlobalConstant(constant) => {
            let data = ConstantSignature::of(db, constant);
            let return_type = context.collect_global_constant(data);
            context.infer_expression_body(body, return_type, AbstractHandling::Abstract);
        },
        DefinitionWithExpressionBodyId::Override(override_declaration) => {
            let data = OverrideSignature::of(db, override_declaration);
            let return_type = context.collect_override(data);
            context.infer_expression_body(body, return_type, AbstractHandling::Concretize);
        },
        DefinitionWithExpressionBodyId::GlobalAssertStatement(global_assert_statement) => {
            let data = AssertStatementSignature::of(db, global_assert_statement);
            context.collect_global_assert_statement(data, body);
        },
    }

    context.resolve_all()
}

fn infer_cycle_result_body(
    db: &dyn HirDatabase,
    _: salsa::Id,
    definition: DefinitionWithBodyId,
) -> InferenceResult {
    let mut inference_result = InferenceResult::new(TypeKind::Error.intern(db));
    let (name, range) = get_name_and_range(db, ModuleDefinitionId::from(definition));

    inference_result.diagnostics.push(InferenceDiagnostic {
        source: ExpressionStoreSource::Body,
        kind: InferenceDiagnosticKind::CyclicType { name, range },
    });

    inference_result
}

fn infer_cycle_result_expression_body(
    db: &dyn HirDatabase,
    _: salsa::Id,
    definition: DefinitionWithExpressionBodyId,
) -> InferenceResult {
    let mut inference_result = InferenceResult::new(TypeKind::Error.intern(db));
    let (name, range) = get_name_and_range(db, ModuleDefinitionId::from(definition));

    inference_result.diagnostics.push(InferenceDiagnostic {
        source: ExpressionStoreSource::Body,
        kind: InferenceDiagnosticKind::CyclicType { name, range },
    });

    inference_result
}

pub fn get_name_and_range(
    db: &dyn HirDatabase,
    definition: ModuleDefinitionId,
) -> (Name, base_db::TextRange) {
    match definition {
        ModuleDefinitionId::Function(id) => (
            FunctionSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::GlobalVariable(id) => (
            VariableSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::GlobalConstant(id) => (
            ConstantSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::Override(id) => (
            OverrideSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::Struct(id) => (
            StructSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::TypeAlias(id) => (
            TypeAliasSignature::of(db, id).name.clone(),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
        ModuleDefinitionId::GlobalAssertStatement(id) => (
            Name::from("const_assert"),
            id.lookup(db).source(db).original_file_range(db).range,
        ),
    }
}

#[derive(PartialEq, Eq, Debug)]
pub struct InferenceResult {
    pub(crate) type_of_expression: ArenaMap<ExpressionId, Type>,
    pub(crate) type_of_binding: ArenaMap<BindingId, Type>,
    diagnostics: Vec<InferenceDiagnostic>,
    return_type: Type,
    call_resolutions: FxHashMap<IdentExpressionId, ResolvedCall>,
    field_resolutions: FxHashMap<ExpressionId, FieldId>,
    error_type: Type,
}

impl InferenceResult {
    pub(crate) fn new(error_type: Type) -> Self {
        Self {
            type_of_expression: ArenaMap::default(),
            type_of_binding: ArenaMap::default(),
            diagnostics: Vec::default(),
            return_type: error_type,
            call_resolutions: FxHashMap::default(),
            field_resolutions: FxHashMap::default(),
            error_type,
        }
    }
    fn set_expression_type(
        &mut self,
        expression: ExpressionId,
        r#type: Type,
    ) {
        self.type_of_expression.insert(expression, r#type);
    }
    fn set_field_resolution(
        &mut self,
        expression: ExpressionId,
        field: FieldId,
    ) {
        self.field_resolutions.insert(expression, field);
    }

    fn push_diagnostic(
        &mut self,
        source: ExpressionStoreSource,
        diagnostic: InferenceDiagnosticKind,
    ) {
        self.diagnostics.push(InferenceDiagnostic {
            source,
            kind: diagnostic,
        });
    }

    #[must_use]
    pub fn field_resolution(
        &self,
        expression: ExpressionId,
    ) -> Option<FieldId> {
        self.field_resolutions.get(&expression).copied()
    }

    #[must_use]
    pub fn call_resolution(
        &self,
        expression: IdentExpressionId,
    ) -> Option<ResolvedCall> {
        self.call_resolutions.get(&expression).copied()
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[InferenceDiagnostic] {
        &self.diagnostics
    }

    #[must_use]
    pub fn into_diagnostics(self) -> Vec<InferenceDiagnostic> {
        self.diagnostics
    }

    #[must_use]
    pub const fn return_type(&self) -> Type {
        self.return_type
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.type_of_expression.values().next().is_none()
            && self.type_of_binding.values().next().is_none()
            && self.diagnostics.is_empty()
            && self.call_resolutions.is_empty()
            && self.field_resolutions.is_empty()
    }
}

impl Index<ExpressionId> for InferenceResult {
    type Output = Type;

    fn index(
        &self,
        index: ExpressionId,
    ) -> &Type {
        self.type_of_expression
            .get(index)
            .unwrap_or(&self.error_type)
    }
}

impl Index<BindingId> for InferenceResult {
    type Output = Type;

    fn index(
        &self,
        index: BindingId,
    ) -> &Type {
        self.type_of_binding.get(index).unwrap_or(&self.error_type)
    }
}

/// Runs inference for items that have a body, such as functions.
pub struct InferenceContext<'db> {
    db: &'db dyn HirDatabase,
    owner: ModuleDefinitionId,
    /// Root resolver for the entire module.
    resolver: Resolver<'db>,
    result: InferenceResult, // set in collect_* calls
    return_type: Option<Type>,
}

impl<'db> InferenceContext<'db> {
    pub fn new(
        db: &'db dyn HirDatabase,
        owner: ModuleDefinitionId,
        resolver: Resolver<'db>,
    ) -> Self {
        let types = DefaultTypes::new(db);
        Self {
            db,
            owner,
            resolver,
            result: InferenceResult::new(types.error),
            return_type: None,
        }
    }

    fn set_binding_type(
        &mut self,
        binding: BindingId,
        r#type: Type,
    ) {
        self.result.type_of_binding.insert(binding, r#type);
    }

    fn push_diagnostic(
        &mut self,
        source: ExpressionStoreSource,
        diagnostic: InferenceDiagnosticKind,
    ) {
        self.result.diagnostics.push(InferenceDiagnostic {
            source,
            kind: diagnostic,
        });
    }

    fn resolve_all(mut self) -> InferenceResult {
        self.result.return_type = self.return_type;
        self.result
    }

    fn collect_global_variable(
        &mut self,
        variable: &VariableSignature,
    ) -> Option<Type> {
        let signature_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &variable.store);
        signature_inference.infer_attributes(variable.attributes, &self.resolver, &mut self.result);
        let r#type = variable
            .r#type
            .map(|r#type| signature_inference.lower_type(r#type, &self.resolver, &mut self.result));
        self.return_type = r#type;
        r#type
    }

    fn infer_global_variable(
        &mut self,
        variable: &VariableSignature,
        body: &ExpressionBody,
    ) {
        let (address_space, access_mode) =
            self.infer_variable_template(&variable.template_parameters, &variable.store);
        if address_space == AddressSpace::Function {
            // Function address space is not allowed at the module level
            self.push_diagnostic(
                variable.store.store_source,
                InferenceDiagnosticKind::UnexpectedTemplateArgument {
                    expression: variable.template_parameters[0],
                },
            );
        }

        // Pointers and References are runtime, cannot be used to init a module level var
        if matches!(
            self.return_type.kind(self.db),
            TypeKind::Reference(_) | TypeKind::Pointer(_)
        ) {
            self.push_diagnostic(
                body.store_source,
                InferenceDiagnosticKind::UnexpectedRuntimeInitializer {
                    expression: body.root,
                },
            );
            //Reset the type so `make_ref` below keeps its invariant and analysis can continue
            self.return_type = self.error_type();
        }

        self.return_type = Some(self.make_ref(self.return_type, address_space, access_mode));
    }

    fn infer_variable_template(
        &mut self,
        template: &[ExpressionId],
        store: &ExpressionStore,
    ) -> (AddressSpace, AccessMode) {
        let inference = ExpressionInferenceContext::new(self.db, self.resolver.file_id(), store);

        let mut template_args =
            inference.eval_template_args(template, &self.resolver, &mut self.result);

        let default_address_space = match store.store_source {
            ExpressionStoreSource::Body => AddressSpace::Function,
            ExpressionStoreSource::Signature => AddressSpace::Handle,
        };

        let address_space = match template_args.take_next() {
            Some((TypeOrValue::Enumerant(Enumerant::AddressSpace(address_space)), _)) => {
                address_space
            },
            Some((_, expression)) => {
                self.push_diagnostic(
                    store.store_source,
                    InferenceDiagnosticKind::UnexpectedTemplateArgument { expression },
                );
                default_address_space
            },
            None => default_address_space,
        };
        let access_mode = match template_args.take_next() {
            // Only the storage address space allows for an access mode
            Some((TypeOrValue::Enumerant(Enumerant::AccessMode(access_mode)), _))
                if address_space == AddressSpace::Storage =>
            {
                access_mode
            },
            Some((_, expression)) => {
                self.push_diagnostic(
                    store.store_source,
                    InferenceDiagnosticKind::UnexpectedTemplateArgument { expression },
                );
                address_space.default_access_mode()
            },
            None => address_space.default_access_mode(),
        };

        // Mark extra template arguments as errors
        if template.len() > 2 {
            for expression in &template[2..] {
                self.push_diagnostic(
                    store.store_source,
                    InferenceDiagnosticKind::UnexpectedTemplateArgument {
                        expression: *expression,
                    },
                );
            }
        }
        (address_space, access_mode)
    }

    fn collect_global_constant(
        &mut self,
        constant: &ConstantSignature,
    ) -> Option<Type> {
        let signature_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &constant.store);
        let r#type = constant
            .r#type
            .map(|r#type| signature_inference.lower_type(r#type, &self.resolver, &mut self.result));

        self.return_type = r#type;
        r#type
    }

    fn collect_override(
        &mut self,
        override_data: &OverrideSignature,
    ) -> Option<Type> {
        let signature_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &override_data.store);
        signature_inference.infer_attributes(
            override_data.attributes,
            &self.resolver,
            &mut self.result,
        );
        let r#type = override_data
            .r#type
            .map(|r#type| signature_inference.lower_type(r#type, &self.resolver, &mut self.result));

        self.return_type = r#type;
        r#type
    }

    /// # Panics
    /// Panics if the assert statement has been constructed with a statement instead of an expression.
    fn collect_global_assert_statement(
        &mut self,
        assert_statement: &AssertStatementSignature,
        body: &ExpressionBody,
    ) {
        let _signature_inference = ExpressionInferenceContext::new(
            self.db,
            self.resolver.file_id(),
            &assert_statement.store,
        );

        let expected_type =
            TypeExpectation::from_type(TypeKind::Scalar(ScalarType::Bool).intern(self.db));
        let body_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &body.store);

        body_inference.infer_expression_expect(
            body.root,
            &self.resolver,
            expected_type,
            &mut self.result,
        );
    }

    fn collect_fn(
        &mut self,
        function_data: &FunctionSignature,
        body: &Body,
    ) -> Option<Type> {
        let signature_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &function_data.store);
        signature_inference.infer_attributes(
            function_data.attributes,
            &self.resolver,
            &mut self.result,
        );
        for ((_, parameter), &binding_id) in function_data.parameters.iter().zip(&body.parameters) {
            signature_inference.infer_attributes(
                parameter.attributes,
                &self.resolver,
                &mut self.result,
            );
            let parameter_type =
                signature_inference.lower_type(parameter.r#type, &self.resolver, &mut self.result);
            self.set_binding_type(binding_id, parameter_type);
        }
        let r#type = function_data.return_type.map(|(attributes, type_ref)| {
            signature_inference.infer_attributes(attributes, &self.resolver, &mut self.result);
            signature_inference.lower_type(type_ref, &self.resolver, &mut self.result)
        });
        self.return_type = r#type.unwrap_or_else(|| self.error_type());
        r#type
    }

    /// Runs type inference on the body
    fn infer_body(
        &mut self,
        body: &Body,
        return_type: Option<Type>,
        abstract_handling: AbstractHandling,
    ) {
        self.infer_statement(body.root, body, return_type);
    }

    /// Runs type inference on the body and infer the type for `const`s, `var`s and `override`s.
    fn infer_expression_body(
        &mut self,
        body: &ExpressionBody,
        return_type: Option<Type>,
        abstract_handling: AbstractHandling,
    ) {
        let body_inference =
            ExpressionInferenceContext::new(self.db, self.resolver.file_id(), &body.store);

        let r#type = self.infer_initializer(
            &body_inference,
            &self.resolver.clone(),
            Some(body.root),
            return_type,
            abstract_handling,
        );

        if return_type.is_none() {
            self.bind_return_type(Some(r#type), body);
        }
    }

    fn resolver_for_expression(
        &self,
        expression: ExpressionId,
    ) -> Option<Resolver<'db>> {
        let ModuleDefinitionId::Function(function) = self.owner else {
            return None;
        };
        let expression_scopes = ExprScopes::of(self.db, DefinitionWithBodyId::Function(function));

        let scope_id = expression_scopes.scope_for_expression(expression)?;

        Some(
            self.resolver
                .clone()
                .push_expression_scope(function, expression_scopes, scope_id),
        )
    }

    fn resolver_for_statement(
        &self,
        statement: StatementId,
    ) -> Resolver<'db> {
        let ModuleDefinitionId::Function(function) = self.owner else {
            return self.resolver.clone();
        };
        let expression_scopes = ExprScopes::of(self.db, DefinitionWithBodyId::Function(function));

        if let Some(scope_id) = expression_scopes.scope_for_statement(statement) {
            self.resolver
                .clone()
                .push_expression_scope(function, expression_scopes, scope_id)
        } else {
            self.resolver.clone()
        }
    }

    #[expect(clippy::too_many_lines, reason = "match with many small cases")]
    #[expect(clippy::cognitive_complexity, reason = "match with many small cases")]
    fn infer_statement(
        &mut self,
        statement: StatementId,
        body: &Body,
        return_type: Option<Type>,
    ) {
        let resolver = self.resolver_for_statement(statement);
        let inference = ExpressionInferenceContext::new(self.db, resolver.file_id(), &body.store);

        match &body.statements[statement] {
            Statement::Compound {
                attributes,
                statements,
            } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                for statement in statements {
                    self.infer_statement(*statement, body, return_type);
                }
            },
            Statement::ConditionalCompound { statements } => {
                for statement in statements {
                    self.infer_statement(*statement, body, return_type);
                }
            },
            Statement::Variable {
                binding_id,
                type_ref,
                initializer,
                template_parameters,
            } => {
                // The store type is the effective-value-type of the variable’s declaration.
                let mut r#type =
                    self.get_effective_value_type(&inference, &resolver, *type_ref, *initializer);
                if let Some(initializer_expression) = initializer
                    && !r#type.kind(self.db).is_storable()
                    && !r#type.is_err(self.db)
                {
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::StoreTypeMustBeStorable {
                            actual: r#type,
                            expression: *initializer_expression,
                        },
                    );
                    // this ensures that make_ref has a valid input and analysis can continue
                    r#type = TypeKind::Error.intern(self.db);
                }

                let (address_space, access_mode) =
                    self.infer_variable_template(template_parameters, body);
                if address_space != AddressSpace::Function {
                    // Only function address space is allowed
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::UnexpectedTemplateArgument {
                            expression: template_parameters[0],
                        },
                    );
                }
                let reference_type = self.make_ref(r#type, address_space, access_mode);
                self.set_binding_type(*binding_id, reference_type);
            },
            Statement::Const {
                binding_id,
                type_ref,
                initializer,
            } => {
                let r#type = type_ref
                    .map(|r#type| inference.lower_type(r#type, &resolver, &mut self.result));
                let r#type = self.infer_initializer(
                    &inference,
                    &resolver,
                    *initializer,
                    r#type,
                    AbstractHandling::Abstract,
                );
                self.set_binding_type(*binding_id, r#type);
            },
            Statement::Let {
                binding_id,
                type_ref,
                initializer,
            } => {
                let r#type = type_ref
                    .map(|r#type| inference.lower_type(r#type, &resolver, &mut self.result));
                let r#type = self.infer_initializer(
                    &inference,
                    &resolver,
                    *initializer,
                    r#type,
                    AbstractHandling::Concretize,
                );
                self.set_binding_type(*binding_id, r#type);
            },

            Statement::Return { expression } => match (expression, return_type) {
                (Some(expression), Some(return_type)) => {
                    inference.infer_expression_expect(
                        *expression,
                        &resolver,
                        TypeExpectation::from_type(return_type),
                        &mut self.result,
                    );
                },
                (Some(expression), None) => {
                    let actual = inference.infer_expression_expect(
                        *expression,
                        &resolver,
                        TypeExpectation::from_type(self.return_type),
                        &mut self.result,
                    );
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::UnexpectedReturnValue {
                            expression: *expression,
                            actual,
                        },
                    );
                },
                _ => (),
            },
            Statement::Assignment {
                left_side,
                right_side,
            } => {
                let left_type = inference.infer_expression(*left_side, &resolver, &mut self.result);
                let left_loaded = match left_type.kind(self.db) {
                    // apply the load rule
                    TypeKind::Reference(Reference {
                        address_space: _,
                        inner,
                        access_mode,
                    }) => {
                        if !access_mode.is_write() {
                            self.push_diagnostic(
                                body.store_source,
                                InferenceDiagnosticKind::AssignmentNotWritable {
                                    left_side: *left_side,
                                },
                            );
                        }
                        inner
                    },
                    // apply the swizzle load rule
                    TypeKind::SwizzleView(swizzle_view) => swizzle_view.loaded().intern(self.db),
                    TypeKind::Error
                    | TypeKind::Scalar(_)
                    | TypeKind::Atomic(_)
                    | TypeKind::Vector(_)
                    | TypeKind::Matrix(_)
                    | TypeKind::Struct(_)
                    | TypeKind::BuiltinStruct(_)
                    | TypeKind::Array(_)
                    | TypeKind::Texture(_)
                    | TypeKind::Sampler(_)
                    | TypeKind::Pointer(_)
                    | TypeKind::RayQuery(_)
                    | TypeKind::AccelerationStructure(_) => {
                        if !left_type.is_err(self.db) {
                            self.push_diagnostic(
                                body.store_source,
                                InferenceDiagnosticKind::AssignmentNotAReference {
                                    left_side: *left_side,
                                    actual: left_type,
                                },
                            );
                        }
                        // helpful instead of full error
                        left_type
                    },
                };
                inference.infer_expression_expect(
                    *right_side,
                    &resolver,
                    TypeExpectation::from_type(left_loaded),
                    &mut self.result,
                );
            },
            Statement::CompoundAssignment {
                left_side,
                right_side,
                operator,
            } => {
                let left_type = inference.infer_expression(*left_side, &resolver, &mut self.result);

                let left_kind = left_type.kind(self.db);
                let left_inner = if let TypeKind::Reference(reference) = left_kind {
                    reference.inner
                } else {
                    if !left_type.is_err(self.db) {
                        self.push_diagnostic(
                            body.store_source,
                            InferenceDiagnosticKind::AssignmentNotAReference {
                                left_side: *left_side,
                                actual: left_type,
                            },
                        );
                    }
                    // helpful instead of full error
                    left_type
                };

                let r#type = inference.infer_binary_op(
                    *right_side,
                    *left_side,
                    *right_side,
                    (*operator).into(),
                    &resolver,
                    &mut self.result,
                );

                if !r#type.is_convertible_to(left_inner, self.db) {
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::TypeMismatch {
                            expression: *right_side,
                            actual: r#type,
                            expected: TypeExpectation::Exact(left_inner),
                        },
                    );
                }
            },
            Statement::PhonyAssignment { right_side } => {
                inference.infer_expression(*right_side, &resolver, &mut self.result);
            },
            Statement::IncrDecr {
                expression,
                operator: _,
            } => {
                let left_type =
                    inference.infer_expression(*expression, &resolver, &mut self.result);

                let left_kind = left_type.kind(self.db);
                let left_inner = if let TypeKind::Reference(reference) = left_kind {
                    reference.inner
                } else {
                    if !left_type.is_err(self.db) {
                        self.push_diagnostic(
                            body.store_source,
                            InferenceDiagnosticKind::AssignmentNotAReference {
                                left_side: *expression,
                                actual: left_type,
                            },
                        );
                    }
                    // helpful instead of full error
                    left_type
                };

                if !TypeExpectation::IntegerScalar.matches(self.db, left_inner) {
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::TypeMismatch {
                            expression: *expression,
                            actual: left_inner,
                            expected: TypeExpectation::IntegerScalar,
                        },
                    );
                }
            },
            Statement::If {
                attributes,
                condition,
                then_block,
                else_block,
            } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                self.infer_statement(*then_block, body, return_type);
                if let Some(else_block) = else_block {
                    self.infer_statement(*else_block, body, return_type);
                }
                inference.infer_expression_expect(
                    *condition,
                    &resolver,
                    TypeExpectation::from_type(self.bool_type()),
                    &mut self.result,
                );
            },
            Statement::While {
                attributes,
                condition,
                block,
            } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                self.infer_statement(*block, body, return_type);
                inference.infer_expression_expect(
                    *condition,
                    &resolver,
                    TypeExpectation::from_type(self.bool_type()),
                    &mut self.result,
                );
            },
            Statement::Switch {
                attributes,
                expression,
                case_blocks,
            } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                let selector_type = inference
                    .infer_expression(*expression, &resolver, &mut self.result)
                    .loaded(self.db)
                    .concretize(self.db);

                if !selector_type.kind(self.db).is_numeric_scalar() {
                    self.push_diagnostic(
                        body.store_source,
                        InferenceDiagnosticKind::TypeMismatch {
                            expression: *expression,
                            expected: TypeExpectation::IntegerScalar,
                            actual: selector_type,
                        },
                    );
                }

                for (case_selectors, case) in case_blocks {
                    for case_selector in case_selectors {
                        if let SwitchCaseSelector::Expression(case_selector_expression) =
                            case_selector
                        {
                            let case_selector_type = inference.infer_expression_expect(
                                *case_selector_expression,
                                &resolver,
                                TypeExpectation::from_type(selector_type),
                                &mut self.result,
                            );

                            if !case_selector_type.kind(self.db).is_numeric_scalar() {
                                self.push_diagnostic(
                                    body.store_source,
                                    InferenceDiagnosticKind::TypeMismatch {
                                        expression: *case_selector_expression,
                                        expected: TypeExpectation::IntegerScalar,
                                        actual: case_selector_type,
                                    },
                                );
                            }
                        }
                    }
                    self.infer_statement(*case, body, return_type);
                }
            },
            Statement::For {
                attributes,
                initializer,
                condition,
                continuing_part,
                block,
            } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                if let Some(init) = initializer {
                    self.infer_statement(*init, body, return_type);
                }
                if let Some(cont) = continuing_part {
                    self.infer_statement(*cont, body, return_type);
                }

                if let Some(condition) = condition {
                    let resolver = self
                        .resolver_for_expression(*condition)
                        .unwrap_or_else(|| self.resolver.clone());
                    inference.infer_expression_expect(
                        *condition,
                        &resolver,
                        TypeExpectation::from_type(self.bool_type()),
                        &mut self.result,
                    );
                }

                self.infer_statement(*block, body, return_type);
            },
            Statement::Loop { attributes, block } => {
                inference.infer_attributes(*attributes, &resolver, &mut self.result);
                self.infer_statement(*block, body, return_type);
            },
            Statement::Assert { expression } => {
                inference.infer_expression_expect(
                    *expression,
                    &resolver,
                    TypeExpectation::from_type(self.bool_type()),
                    &mut self.result,
                );
            },
            Statement::Discard | Statement::Break | Statement::Continue | Statement::Missing => {},
            Statement::Continuing { block } => self.infer_statement(*block, body, return_type),
            Statement::BreakIf { condition } => {
                inference.infer_expression_expect(
                    *condition,
                    &resolver,
                    TypeExpectation::from_type(self.bool_type()),
                    &mut self.result,
                );
            },
            Statement::FunctionCall { expression } => {
                // check must_use and report diagnostic here
                if let Expression::Call {
                    identifier,
                    arguments,
                } = &body[*expression]
                {
                    let r#type = inference.infer_function_call(
                        *expression,
                        *identifier,
                        arguments,
                        &resolver,
                        &mut self.result,
                    );
                    if let Some(r#type) = r#type {
                        self.result.set_expression_type(*expression, r#type);
                    }
                } else {
                    // This should never happen, but we handle it anyways
                    inference.infer_expression(*expression, &resolver, &mut self.result);
                }
            },
        }
    }

    /// Each such declaration must have an explicitly specified type or an initializer.
    /// Both a type and an initializer may be specified.
    /// Each such declaration determines the type for the associated data value, known as the effective-value-type for the declaration.
    /// The effective-value-type of the declaration is:
    /// - The declared type, if explicitly specified.
    /// - Otherwise, if the initializer expression has type T:
    ///   - For a const declaration, the effective-value-type is T itself.
    ///   - For a override, let, or var declaration, the effective-value-type is the concretization of T.
    ///
    /// Each kind of value or variable declaration may place additional constraints on the form of the initializer expression, if present, and on the effective-value-type.
    fn get_effective_value_type(
        &mut self,
        inference: &ExpressionInferenceContext<'_>,
        resolver: &Resolver<'_>,
        type_ref: Option<TypeSpecifierId>,
        initializer: Option<ExpressionId>,
    ) -> Type {
        let r#type =
            type_ref.map(|r#type| inference.lower_type(r#type, resolver, &mut self.result));
        let r#type = self.infer_initializer(
            inference,
            resolver,
            initializer,
            r#type,
            AbstractHandling::Concretize,
        );
        r#type.loaded(self.db).concretize(self.db)
    }

    fn infer_initializer(
        &mut self,
        inference: &ExpressionInferenceContext<'_>,
        resolver: &Resolver<'_>,
        initializer: Option<ExpressionId>,
        r#type: Option<Type>,
        abstract_handling: AbstractHandling,
    ) -> Type {
        match (r#type, initializer) {
            (Some(r#type), Some(initializer)) => {
                inference.infer_expression_expect(
                    initializer,
                    resolver,
                    TypeExpectation::from_type(r#type),
                    &mut self.result,
                );
                r#type
            },
            (Some(r#type), None) => r#type,
            (None, Some(initializer)) => {
                let r#type = inference
                    .infer_expression(initializer, resolver, &mut self.result)
                    .loaded(self.db);
                if abstract_handling == AbstractHandling::Concretize {
                    r#type.concretize(self.db)
                } else {
                    r#type
                }
            },
            (None, None) => self.error_type(),
        }
    }
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum AbstractHandling {
    Concretize,
    Abstract,
}

impl InferenceContext<'_> {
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

    const fn error_type(&self) -> Type {
        self.result.error_type
    }

    fn bool_type(&self) -> Type {
        TypeKind::Scalar(ScalarType::Bool).intern(self.db)
    }
}
