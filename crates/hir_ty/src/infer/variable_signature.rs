use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{DefinitionWithBodyId, GlobalVariableId, ModuleDefinitionId},
    resolver::Resolver,
    signature::VariableSignature,
};
use salsa::SalsaValue;
use wgsl_types::syntax::AddressSpace;

use crate::{
    db::HirDatabase,
    diagnostics::InferenceDiagnostic,
    infer::{
        InferenceResult, TypeExpectation, infer_expression::ExpressionInferenceContext,
        infer_variable_template, make_ref,
    },
    ty::{Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct VariableInference<'db> {
    pub inference: InferenceResult<'db>,
    pub return_type: Type,
}

#[salsa::tracked]
impl<'db> VariableInference<'db> {
    #[salsa::tracked(returns(ref), cycle_result = variable_infer_cycle)]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: GlobalVariableId,
    ) -> Self {
        variable_infer(db, id)
    }
}

fn variable_infer(
    db: &dyn HirDatabase,
    id: GlobalVariableId,
) -> VariableInference<'_> {
    let signature_inference = variable_signature_infer_query(db, id);
    let mut result = signature_inference.inference.clone();

    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = VariableSignature::of(db, id);
    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    inference.infer_attributes(signature.attributes, &resolver, &mut result);
    let (address_space, access_mode) = infer_variable_template(
        &signature.template_parameters,
        &inference,
        &resolver,
        &mut result,
    );

    let mut return_type = if let Some(r#type) = signature_inference.return_type {
        r#type
    } else {
        // Otherwise, the effective-value-type is the concretization of T.
        let (_body, body_return_type) =
            InferenceResult::of_body(db, DefinitionWithBodyId::GlobalVariable(id));
        body_return_type
            .unwrap_or_else(|| TypeKind::Error.intern(db))
            .concretize(db)
    };

    // var contains a storable type
    if TypeExpectation::Storable
        .try_match(db, return_type)
        .push_global_var_diagnostic(id, &mut result)
        .is_error()
    {
        // `make_ref` wants a storable type
        return_type = TypeKind::Error.intern(db);
    }

    // Verify that the type fits into the address space https://www.w3.org/TR/WGSL/#effective-value-type
    #[expect(clippy::match_same_arms, reason = "different todo comments")]
    match address_space {
        AddressSpace::Function => {
            // Function address space is not allowed at the module level
            // TODO: The error message could be better, see: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1732
            result.push_diagnostic(InferenceDiagnostic::UnexpectedTemplateArgument {
                expression: signature.template_parameters[0],
            });
        },
        AddressSpace::Private => {
            TypeExpectation::Constructible
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
        },
        AddressSpace::Workgroup => {
            // TODO: Implement this check, see: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1733
        },
        AddressSpace::Uniform => {
            TypeExpectation::Constructible
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
            TypeExpectation::HostShareable
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
            // TODO: Account for buffers https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1303
            if !inference.extensions.uniform_buffer_standard_layout {
                TypeExpectation::UniformBufferLayout
                    .try_match(db, return_type)
                    .push_global_var_diagnostic(id, &mut result);
            }
        },
        AddressSpace::Storage => {
            TypeExpectation::HostShareable
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
        },
        AddressSpace::Handle => {
            TypeExpectation::HandleType
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
        },
        AddressSpace::Immediate => {
            TypeExpectation::Constructible
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);

            TypeExpectation::HostShareable
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);

            TypeExpectation::NoArrays
                .try_match(db, return_type)
                .push_global_var_diagnostic(id, &mut result);
        },
        AddressSpace::TaskPayload => {
            // TODO: validate https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1360
        },
        // TODO: validate RayPayload
        // TODO: validate IncomingRayPayload
        AddressSpace::RayPayload => {},
        AddressSpace::IncomingRayPayload => {},
    }

    let return_type = make_ref(db, return_type, address_space, access_mode);

    VariableInference {
        inference: result,
        return_type,
    }
}

fn variable_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: GlobalVariableId,
) -> VariableInference<'_> {
    VariableInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::GlobalVariable(id)),
        return_type: TypeKind::Error.intern(db),
    }
}

#[derive(Clone, PartialEq, Eq, Debug, SalsaValue)]
pub(crate) struct VariableSignatureInference<'db> {
    pub(crate) inference: InferenceResult<'db>,
    pub(crate) return_type: Option<Type>,
}

/// A helper for variable signature inference. Avoids work at all costs. Used to seed the body inference.
#[salsa::tracked(returns(ref))]
pub(crate) fn variable_signature_infer_query(
    db: &dyn HirDatabase,
    id: GlobalVariableId,
) -> VariableSignatureInference<'_> {
    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = VariableSignature::of(db, id);
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    let return_type = signature
        .r#type
        .map(|type_ref| inference.lower_type(type_ref, &resolver, &mut result))
        .map(|return_type| {
            // Pointers and References are runtime, cannot be used to init a module level var
            if let TypeKind::Reference(_) | TypeKind::Pointer(_) = return_type.kind(db) {
                // TODO: Emit a diagnostic here when fixing the duplicate checks. See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/775
                // result.push_diagnostic(InferenceDiagnostic::UnexpectedRuntimeInitializer {
                //     expression: ...
                // });
                TypeKind::Error.intern(db)
            } else {
                return_type
            }
        });

    VariableSignatureInference {
        inference: result,
        return_type,
    }
}
