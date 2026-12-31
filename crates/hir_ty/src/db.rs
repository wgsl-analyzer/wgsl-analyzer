//! The home of `HirDatabase`, which is the Salsa database containing all the
//! type inference-related queries.

use base_db::{Intern as _, SourceDatabase};
use hir_def::{db::FunctionId, signature::FunctionSignature};

use crate::{
    function::{FunctionDetails, ResolvedFunctionId},
    infer::FunctionInference,
};

#[salsa::db]
pub trait HirDatabase: SourceDatabase + 'static {
    /// Manual implementation of upcasting from `dyn SourceDatabase` to `dyn HirDatabase`.
    ///
    /// This function is needed because Rust can't perform this upcasting automatically
    /// in the general case, as `Self` could be unsized.
    fn as_dyn(&self) -> &dyn HirDatabase;

    fn function_type(
        &self,
        key: FunctionId,
    ) -> ResolvedFunctionId {
        function_type(self.as_dyn(), key)
    }
}

#[salsa::db]
impl<T: SourceDatabase> HirDatabase for T {
    fn as_dyn(&self) -> &dyn HirDatabase {
        self
    }
}

#[salsa::tracked(returns(clone))]
fn function_type(
    db: &dyn HirDatabase,
    function: FunctionId,
) -> ResolvedFunctionId {
    let data = FunctionSignature::of(db, function);

    let inference = FunctionInference::of(db, function);

    let parameters = data
        .parameters
        .iter()
        .zip(&inference.parameters)
        .map(|((_, parameter), r#type)| (*r#type, parameter.name.clone()))
        .collect();

    FunctionDetails {
        name: data.name.clone(),
        return_type: inference.return_type,
        parameters,
    }
    .intern(db)
}
