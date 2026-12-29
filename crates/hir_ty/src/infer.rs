mod alias_signature;
mod assert_signature;
pub mod builtin;
mod constant_signature;
pub mod eval;
pub mod expectation;
mod function_signature;
pub mod generics;
pub mod infer_expression;
mod override_signature;
mod struct_signature;
mod variable_signature;
mod wgsl_converter;

use std::ops::Index;

use base_db::{Intern as _, Lookup as _};
use hir_def::{
    HasSource as _,
    body::{BindingId, Body, scope::ExprScopes},
    db::{DefinitionWithBodyId, ModuleDefinitionId},
    expression::{Expression, ExpressionId, Statement, StatementId, SwitchCaseSelector},
    expression_store::ExpressionStoreSource,
    item_tree::Name,
    resolver::Resolver,
    signature::{
        ConstantSignature, FieldId, FunctionSignature, OverrideSignature, StructSignature,
        TypeAliasSignature, VariableSignature,
    },
    type_specifier::{IdentExpressionId, TypeSpecifierId},
};
use la_arena::ArenaMap;
use rustc_hash::FxHashMap;
use wgsl_types::syntax::{AccessMode, AddressSpace, Enumerant};

pub use crate::infer::{
    alias_signature::TypeAliasInference,
    assert_signature::AssertStatementInference,
    constant_signature::ConstantInference,
    expectation::{TypeExpectation, TypeOrValueExpectation, ValueExpectation},
    function_signature::FunctionInference,
    override_signature::OverrideInference,
    struct_signature::StructInference,
    variable_signature::VariableInference,
};
use crate::{
    db::HirDatabase,
    diagnostics::InferenceDiagnostic,
    infer::{
        constant_signature::constant_signature_infer_query, generics::TypeOrValue,
        infer_expression::ExpressionInferenceContext,
        override_signature::override_signature_infer_query,
        variable_signature::variable_signature_infer_query,
    },
    lower::ResolvedCall,
    ty::{Reference, ScalarType, Type, TypeKind},
};

#[salsa::tracked]
impl InferenceResult {
    pub fn of_signature(
        db: &dyn HirDatabase,
        definition: ModuleDefinitionId,
    ) -> &Self {
        match definition {
            ModuleDefinitionId::Function(id) => &FunctionInference::of(db, id).inference,
            ModuleDefinitionId::GlobalVariable(id) => &VariableInference::of(db, id).inference,
            ModuleDefinitionId::GlobalConstant(id) => &ConstantInference::of(db, id).inference,
            ModuleDefinitionId::Override(id) => &OverrideInference::of(db, id).inference,
            ModuleDefinitionId::Struct(id) => &StructInference::of(db, id).inference,
            ModuleDefinitionId::TypeAlias(id) => &TypeAliasInference::of(db, id).inference,
            ModuleDefinitionId::GlobalAssertStatement(id) => {
                &AssertStatementInference::of(db, id).inference
            },
        }
    }

    /// Infers the body of a global item.
    /// Uses the signature for functions, only uses the body for variables and constants.
    pub fn of_body(
        db: &dyn HirDatabase,
        definition: DefinitionWithBodyId,
    ) -> (&Self, Option<Type>) {
        let (result, return_type) = infer_body_query(db, definition);
        (result, *return_type)
    }
}

#[salsa::tracked(returns(ref))]
fn infer_body_query(
    db: &dyn HirDatabase,
    definition: DefinitionWithBodyId,
) -> (InferenceResult, Option<Type>) {
    let resolver = definition.resolver(db);
    let body = Body::of(db, definition);

    match definition {
        DefinitionWithBodyId::Function(id) => {
            let mut inference = InferenceContext::new(db, definition.into(), resolver);
            let signature = FunctionInference::of(db, id);
            for (parameter_type, &binding_id) in signature.parameters.iter().zip(&body.parameters) {
                inference.set_binding_type(binding_id, *parameter_type);
            }
            let statement = body.root.left().unwrap();
            inference.infer_statement(statement, body, signature.return_type);
            (inference.resolve_all(), signature.return_type)
        },
        DefinitionWithBodyId::GlobalVariable(id) => {
            let mut result = InferenceResult::new_body(TypeKind::Error.intern(db));
            let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &body.store);
            let expected_type = match variable_signature_infer_query(db, id).return_type {
                Some(return_type) => TypeExpectation::Exact(return_type),
                None => TypeExpectation::Any,
            };

            // TODO: This is duuubious. Most don't have an initializer.
            let expression = body.root.right().unwrap();
            let mut return_type = inference.infer_expression_expect(
                expression,
                &resolver,
                expected_type,
                &mut result,
            );
            if let TypeKind::Reference(_) | TypeKind::Pointer(_) = return_type.kind(db) {
                result.push_diagnostic(InferenceDiagnostic::UnexpectedRuntimeInitializer {
                    expression,
                });
                return_type = TypeKind::Error.intern(db);
            }
            (result, Some(return_type))
        },
        DefinitionWithBodyId::GlobalConstant(id) => {
            let mut result = InferenceResult::new_body(TypeKind::Error.intern(db));
            let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &body.store);
            let expected_type = match constant_signature_infer_query(db, id).return_type {
                Some(return_type) => TypeExpectation::Exact(return_type),
                None => TypeExpectation::Any,
            };

            let expression = body.root.right().unwrap();
            let return_type = inference.infer_expression_expect(
                expression,
                &resolver,
                expected_type,
                &mut result,
            );
            (result, Some(return_type))
        },
        DefinitionWithBodyId::Override(id) => {
            let mut result = InferenceResult::new_body(TypeKind::Error.intern(db));
            let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &body.store);
            let expected_type = match override_signature_infer_query(db, id).return_type {
                Some(return_type) => TypeExpectation::Exact(return_type),
                None => TypeExpectation::Any,
            };

            // TODO: This is duuubious. Most don't have an initializer.
            let expression = body.root.right().unwrap();
            let return_type = inference.infer_expression_expect(
                expression,
                &resolver,
                expected_type,
                &mut result,
            );
            (result, Some(return_type))
        },
        DefinitionWithBodyId::GlobalAssertStatement(_) => {
            let mut result = InferenceResult::new_body(TypeKind::Error.intern(db));
            let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &body.store);
            let expression = body.root.right().unwrap();
            inference.infer_expression_expect(
                expression,
                &resolver,
                TypeExpectation::Exact(TypeKind::Scalar(ScalarType::Bool).intern(db)),
                &mut result,
            );
            (result, None)
        },
    }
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

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct InferenceResult {
    pub(crate) type_of_expression: ArenaMap<ExpressionId, Type>,
    pub(crate) type_of_binding: ArenaMap<BindingId, Type>,
    call_resolutions: FxHashMap<IdentExpressionId, ResolvedCall>,
    field_resolutions: FxHashMap<ExpressionId, FieldId>,
    store_source: ExpressionStoreSource,
    diagnostics: Vec<InferenceDiagnostic>,
    error_type: Type,
}

impl InferenceResult {
    pub(crate) fn new_signature(error_type: Type) -> Self {
        Self {
            type_of_expression: ArenaMap::default(),
            type_of_binding: ArenaMap::default(),
            call_resolutions: FxHashMap::default(),
            field_resolutions: FxHashMap::default(),
            store_source: ExpressionStoreSource::Signature,
            diagnostics: Vec::default(),
            error_type,
        }
    }
    pub(crate) fn new_body(error_type: Type) -> Self {
        Self {
            type_of_expression: ArenaMap::default(),
            type_of_binding: ArenaMap::default(),
            call_resolutions: FxHashMap::default(),
            field_resolutions: FxHashMap::default(),
            store_source: ExpressionStoreSource::Body,
            diagnostics: Vec::default(),
            error_type,
        }
    }
    pub(crate) fn new_signature_cycle(
        db: &dyn HirDatabase,
        definition: ModuleDefinitionId,
    ) -> Self {
        let mut inference_result = Self::new_signature(TypeKind::Error.intern(db));
        let (name, range) = get_name_and_range(db, definition);

        inference_result
            .diagnostics
            .push(InferenceDiagnostic::CyclicType { name, range });

        inference_result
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
        diagnostic: InferenceDiagnostic,
    ) {
        self.diagnostics.push(diagnostic);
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
}

impl<'db> InferenceContext<'db> {
    pub fn new(
        db: &'db dyn HirDatabase,
        owner: ModuleDefinitionId,
        resolver: Resolver<'db>,
    ) -> Self {
        Self {
            db,
            owner,
            resolver,
            result: InferenceResult::new_body(TypeKind::Error.intern(db)),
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
        diagnostic: InferenceDiagnostic,
    ) {
        self.result.diagnostics.push(diagnostic);
    }

    fn resolve_all(self) -> InferenceResult {
        self.result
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
                    self.push_diagnostic(InferenceDiagnostic::StoreTypeMustBeStorable {
                        actual: r#type,
                        expression: *initializer_expression,
                    });
                    // this ensures that make_ref has a valid input and analysis can continue
                    r#type = TypeKind::Error.intern(self.db);
                }

                let (address_space, access_mode) = infer_variable_template(
                    template_parameters,
                    &inference,
                    &resolver,
                    &mut self.result,
                );
                if address_space != AddressSpace::Function {
                    // Only function address space is allowed
                    self.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument {
                        expression: template_parameters[0],
                    });
                }
                let reference_type = make_ref(self.db, r#type, address_space, access_mode);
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
                    let actual =
                        inference.infer_expression(*expression, &resolver, &mut self.result);
                    self.push_diagnostic(InferenceDiagnostic::UnexpectedReturnValue {
                        expression: *expression,
                        actual,
                    });
                },
                (None, Some(_return_type)) => {
                    // TODO: report an error (expected something to be returned)
                },
                (None, None) => (),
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
                            self.push_diagnostic(InferenceDiagnostic::AssignmentNotWritable {
                                left_side: *left_side,
                            });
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
                            self.push_diagnostic(InferenceDiagnostic::AssignmentNotAReference {
                                left_side: *left_side,
                                actual: left_type,
                            });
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
                        self.push_diagnostic(InferenceDiagnostic::AssignmentNotAReference {
                            left_side: *left_side,
                            actual: left_type,
                        });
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
                    self.push_diagnostic(InferenceDiagnostic::TypeMismatch {
                        expression: *right_side,
                        actual: r#type,
                        expected: TypeExpectation::Exact(left_inner),
                    });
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
                        self.push_diagnostic(InferenceDiagnostic::AssignmentNotAReference {
                            left_side: *expression,
                            actual: left_type,
                        });
                    }
                    // helpful instead of full error
                    left_type
                };

                if !TypeExpectation::IntegerScalar.matches(self.db, left_inner) {
                    self.push_diagnostic(InferenceDiagnostic::TypeMismatch {
                        expression: *expression,
                        actual: left_inner,
                        expected: TypeExpectation::IntegerScalar,
                    });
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
                    self.push_diagnostic(InferenceDiagnostic::TypeMismatch {
                        expression: *expression,
                        expected: TypeExpectation::IntegerScalar,
                        actual: selector_type,
                    });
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
                                self.push_diagnostic(InferenceDiagnostic::TypeMismatch {
                                    expression: *case_selector_expression,
                                    expected: TypeExpectation::IntegerScalar,
                                    actual: case_selector_type,
                                });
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
            (None, None) => TypeKind::Error.intern(self.db),
        }
    }
}

fn infer_variable_template(
    template: &[ExpressionId],
    inference: &ExpressionInferenceContext<'_>,
    resolver: &Resolver<'_>,
    result: &mut InferenceResult,
) -> (AddressSpace, AccessMode) {
    let mut template_args = inference.eval_template_args(template, resolver, result);

    let default_address_space = match inference.store.store_source {
        ExpressionStoreSource::Body => AddressSpace::Function,
        ExpressionStoreSource::Signature => AddressSpace::Handle,
    };

    let address_space = match template_args.take_next() {
        Some((TypeOrValue::Enumerant(Enumerant::AddressSpace(address_space)), _)) => address_space,
        Some((_, expression)) => {
            result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument { expression });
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
            result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument { expression });
            address_space.default_access_mode()
        },
        None => address_space.default_access_mode(),
    };

    // Mark extra template arguments as errors
    if template.len() > 2 {
        for expression in &template[2..] {
            result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument {
                expression: *expression,
            });
        }
    }
    (address_space, access_mode)
}

fn make_ref(
    db: &dyn HirDatabase,
    r#type: Type,
    address_space: AddressSpace,
    access_mode: AccessMode,
) -> Type {
    debug_assert!(!matches!(
        r#type.kind(db),
        TypeKind::Reference(_) | TypeKind::Pointer(_)
    ));
    TypeKind::Reference(Reference {
        address_space,
        inner: r#type,
        access_mode,
    })
    .intern(db)
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum AbstractHandling {
    Concretize,
    Abstract,
}

impl InferenceContext<'_> {
    fn bool_type(&self) -> Type {
        TypeKind::Scalar(ScalarType::Bool).intern(self.db)
    }
}
