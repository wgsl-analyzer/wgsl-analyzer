use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{ModuleDefinitionId, TypeAliasId},
    resolver::Resolver,
    signature::TypeAliasSignature,
};
use salsa::SalsaValue;

use crate::{
    db::HirDatabase,
    infer::{InferenceResult, infer_expression::ExpressionInferenceContext},
    ty::{Type, TypeKind},
};
#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct TypeAliasInference<'db> {
    pub inference: InferenceResult<'db>,
    pub return_type: Type,
}

#[salsa::tracked]
impl<'db> TypeAliasInference<'db> {
    #[salsa::tracked(returns(ref), cycle_result = type_alias_infer_cycle)]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: TypeAliasId,
    ) -> Self {
        type_alias_infer(db, id)
    }
}

fn type_alias_infer(
    db: &dyn HirDatabase,
    id: TypeAliasId,
) -> TypeAliasInference<'_> {
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = TypeAliasSignature::of(db, id);
    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    let return_type = inference.lower_type(signature.r#type, &resolver, &mut result);

    TypeAliasInference {
        inference: result,
        return_type,
    }
}

fn type_alias_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: TypeAliasId,
) -> TypeAliasInference<'_> {
    TypeAliasInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::TypeAlias(id)),
        return_type: TypeKind::Error.intern(db),
    }
}
