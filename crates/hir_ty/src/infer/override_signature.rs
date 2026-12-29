use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{DefinitionWithBodyId, ModuleDefinitionId, OverrideId},
    resolver::Resolver,
    signature::OverrideSignature,
};

use crate::{
    db::HirDatabase,
    infer::{InferenceResult, infer_expression::ExpressionInferenceContext},
    ty::{Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug)]
pub struct OverrideInference {
    pub inference: InferenceResult,
    pub return_type: Type,
}

#[salsa::tracked]
impl OverrideInference {
    #[salsa::tracked(returns(ref), cycle_result = override_infer_cycle)]
    pub fn of(
        db: &dyn HirDatabase,
        id: OverrideId,
    ) -> Self {
        override_infer(db, id)
    }
}

fn override_infer(
    db: &dyn HirDatabase,
    id: OverrideId,
) -> OverrideInference {
    let signature_inference = override_signature_infer_query(db, id);
    let mut result = signature_inference.inference.clone();

    let resolver = Resolver::new(db, id.lookup(db).file_id);
    let signature = OverrideSignature::of(db, id);
    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    inference.infer_attributes(signature.attributes, &resolver, &mut result);

    // Some signatures are missing a return type. Infer it with the body.
    let return_type = if let Some(r#type) = signature_inference.return_type {
        r#type
    } else {
        let (_body, body_return_type) =
            InferenceResult::of_body(db, DefinitionWithBodyId::Override(id));
        body_return_type.unwrap_or_else(|| TypeKind::Error.intern(db))
    };

    OverrideInference {
        inference: result,
        return_type,
    }
}

fn override_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: OverrideId,
) -> OverrideInference {
    OverrideInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::Override(id)),
        return_type: TypeKind::Error.intern(db),
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct OverrideSignatureInference {
    pub(crate) inference: InferenceResult,
    pub(crate) return_type: Option<Type>,
}

/// A helper for override signature inference. Avoids work at all costs. Used to seed the body inference.
#[salsa::tracked(returns(ref))]
pub(crate) fn override_signature_infer_query(
    db: &dyn HirDatabase,
    id: OverrideId,
) -> OverrideSignatureInference {
    let resolver = Resolver::new(db, id.lookup(db).file_id);
    let signature = OverrideSignature::of(db, id);
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    let return_type = signature
        .r#type
        .map(|type_ref| inference.lower_type(type_ref, &resolver, &mut result));

    OverrideSignatureInference {
        inference: result,
        return_type,
    }
}
