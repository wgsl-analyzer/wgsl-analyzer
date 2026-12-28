//! The home of `HirDatabase`, which is the Salsa database containing all the
//! type inference-related queries.

use base_db::{EditionedFileId, Intern as _, SourceDatabase};
use hir_def::{
    db::{FunctionId, Location, StructId},
    item_tree::ItemTree,
    signature::FunctionSignature,
};
use wgsl_types::syntax::AddressSpace;

use crate::{
    function::{FunctionDetails, ResolvedFunctionId},
    infer::{FunctionInference, VariableInference},
    ty::TypeKind,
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

    fn struct_is_used_in_uniform(
        &self,
        key: StructId,
        file_id: EditionedFileId,
    ) -> bool {
        struct_is_used_in_uniform(self.as_dyn(), key, file_id)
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

#[salsa::tracked(returns(clone))]
fn struct_is_used_in_uniform(
    db: &dyn HirDatabase,
    r#struct: StructId,
    file_id: EditionedFileId,
) -> bool {
    let module_info = ItemTree::of(db, file_id);
    module_info
        .top_level_items()
        .iter()
        .any(|item| match *item {
            hir_def::item_tree::ModuleItemId::GlobalVariable(declaration) => {
                let declaration = Location::new(file_id, declaration).intern(db);
                let inference = VariableInference::of(db, declaration);

                if let TypeKind::Reference(crate::ty::Reference {
                    address_space,
                    inner: _,
                    access_mode: _,
                }) = inference.return_type.kind(db)
                    && !matches!(address_space, AddressSpace::Uniform)
                {
                    return false;
                }

                inference.return_type.contains_struct(db, r#struct)
            },
            hir_def::item_tree::ModuleItemId::Function(_)
            | hir_def::item_tree::ModuleItemId::Struct(_)
            | hir_def::item_tree::ModuleItemId::GlobalConstant(_)
            | hir_def::item_tree::ModuleItemId::Override(_)
            | hir_def::item_tree::ModuleItemId::GlobalAssertStatement(_)
            | hir_def::item_tree::ModuleItemId::TypeAlias(_)
            | hir_def::item_tree::ModuleItemId::ImportStatement(_) => false,
        })
}
