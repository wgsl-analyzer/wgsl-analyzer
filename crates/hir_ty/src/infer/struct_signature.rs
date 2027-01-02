use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{ModuleDefinitionId, StructId},
    resolver::Resolver,
    signature::{LocalFieldId, StructSignature},
};
use la_arena::ArenaMap;
use salsa::SalsaValue;

use crate::{
    db::HirDatabase,
    infer::{InferenceResult, infer_expression::ExpressionInferenceContext},
    ty::{Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct StructInference<'db> {
    pub inference: InferenceResult<'db>,
    pub fields: ArenaMap<LocalFieldId, Type>,
}

#[salsa::tracked]
impl<'db> StructInference<'db> {
    #[salsa::tracked(returns(ref), cycle_result = struct_infer_cycle)]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: StructId,
    ) -> Self {
        struct_infer(db, id)
    }
}

fn struct_infer(
    db: &dyn HirDatabase,
    id: StructId,
) -> StructInference<'_> {
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = StructSignature::of(db, id);
    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    inference.infer_attributes(signature.attributes, &resolver, &mut result);
    let mut fields = ArenaMap::default();
    for (index, field) in signature.fields.iter() {
        inference.infer_attributes(field.attributes, &resolver, &mut result);
        let r#type = inference.lower_type(field.r#type, &resolver, &mut result);
        fields.insert(index, r#type);
    }

    StructInference {
        inference: result,
        fields,
    }
}

fn struct_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: StructId,
) -> StructInference<'_> {
    StructInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::Struct(id)),
        fields: ArenaMap::new(),
    }
}
