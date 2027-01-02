use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{DefinitionWithBodyId, GlobalConstantId, ModuleDefinitionId},
    resolver::Resolver,
    signature::ConstantSignature,
};
use salsa::SalsaValue;

use crate::{
    db::HirDatabase,
    infer::{InferenceResult, infer_expression::ExpressionInferenceContext},
    ty::{Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct ConstantInference<'db> {
    pub inference: InferenceResult<'db>,
    pub return_type: Type,
}

#[salsa::tracked]
impl<'db> ConstantInference<'db> {
    #[salsa::tracked(returns(ref), cycle_result = constant_infer_cycle)]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: GlobalConstantId,
    ) -> Self {
        constant_infer(db, id)
    }
}

fn constant_infer(
    db: &dyn HirDatabase,
    id: GlobalConstantId,
) -> ConstantInference<'_> {
    let signature_inference = constant_signature_infer_query(db, id);
    let result = signature_inference.inference.clone();

    // Some signatures are missing a return type. Infer it with the body.
    let return_type = if let Some(r#type) = signature_inference.return_type {
        r#type
    } else {
        let (_body, body_return_type) =
            InferenceResult::of_body(db, DefinitionWithBodyId::GlobalConstant(id));
        body_return_type.unwrap_or_else(|| TypeKind::Error.intern(db))
    };

    ConstantInference {
        inference: result,
        return_type,
    }
}

fn constant_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: GlobalConstantId,
) -> ConstantInference<'_> {
    ConstantInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::GlobalConstant(id)),
        return_type: TypeKind::Error.intern(db),
    }
}

#[derive(Clone, PartialEq, Eq, Debug, SalsaValue)]
pub(crate) struct ConstantSignatureInference<'db> {
    pub(crate) inference: InferenceResult<'db>,
    pub(crate) return_type: Option<Type>,
}

/// A helper for constant signature inference. Avoids work at all costs. Used to seed the body inference.
#[salsa::tracked(returns(ref))]
pub(crate) fn constant_signature_infer_query(
    db: &dyn HirDatabase,
    id: GlobalConstantId,
) -> ConstantSignatureInference<'_> {
    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = ConstantSignature::of(db, id);
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    let return_type = signature
        .r#type
        .map(|type_ref| inference.lower_type(type_ref, &resolver, &mut result));

    ConstantSignatureInference {
        inference: result,
        return_type,
    }
}
