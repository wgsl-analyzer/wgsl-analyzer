use base_db::{Intern as _, Lookup as _};
use hir_def::{
    db::{FunctionId, ModuleDefinitionId},
    resolver::Resolver,
    signature::FunctionSignature,
};
use salsa::SalsaValue;

use crate::{
    db::HirDatabase,
    infer::{InferenceResult, infer_expression::ExpressionInferenceContext},
    ty::{Type, TypeKind},
};

#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct FunctionInference<'db> {
    pub inference: InferenceResult<'db>,
    pub parameters: Vec<Type>,
    pub return_type: Option<Type>,
}

#[salsa::tracked]
impl<'db> FunctionInference<'db> {
    #[salsa::tracked(returns(ref), cycle_result = function_infer_cycle)]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: FunctionId,
    ) -> Self {
        function_infer(db, id)
    }
}

fn function_infer(
    db: &dyn HirDatabase,
    id: FunctionId,
) -> FunctionInference<'_> {
    let mut result = InferenceResult::new_signature(TypeKind::Error.intern(db));

    let resolver = Resolver::module(db, id.lookup(db).file_id);
    let signature = FunctionSignature::of(db, id);
    let inference = ExpressionInferenceContext::new(db, resolver.file_id(), &signature.store);
    inference.infer_attributes(signature.attributes, &resolver, &mut result);
    let parameters = signature
        .parameters
        .iter()
        .map(|(_, parameter)| {
            inference.infer_attributes(parameter.attributes, &resolver, &mut result);
            inference.lower_type(parameter.r#type, &resolver, &mut result)
        })
        .collect();
    let r#type = signature.return_type.map(|(attributes, type_ref)| {
        inference.infer_attributes(attributes, &resolver, &mut result);
        inference.lower_type(type_ref, &resolver, &mut result)
    });

    FunctionInference {
        inference: result,
        parameters,
        return_type: r#type,
    }
}

fn function_infer_cycle(
    db: &dyn HirDatabase,
    _: salsa::Id,
    id: FunctionId,
) -> FunctionInference<'_> {
    FunctionInference {
        inference: InferenceResult::new_signature_cycle(db, ModuleDefinitionId::Function(id)),
        parameters: Vec::new(),
        return_type: Some(TypeKind::Error.intern(db)),
    }
}
