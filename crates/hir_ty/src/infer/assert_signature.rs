use base_db::Intern as _;
use hir_def::db::GlobalAssertStatementId;
use salsa::SalsaValue;

use crate::{db::HirDatabase, infer::InferenceResult, ty::TypeKind};
#[derive(PartialEq, Eq, Debug, SalsaValue)]
pub struct AssertStatementInference<'db> {
    pub inference: InferenceResult<'db>,
}

#[salsa::tracked]
impl<'db> AssertStatementInference<'db> {
    #[salsa::tracked(returns(ref))]
    pub fn of(
        db: &'db dyn HirDatabase,
        id: GlobalAssertStatementId,
    ) -> Self {
        assert_statement_infer(db, id)
    }
}

fn assert_statement_infer(
    db: &dyn HirDatabase,
    _id: GlobalAssertStatementId,
) -> AssertStatementInference<'_> {
    let result = InferenceResult::new_signature(TypeKind::Error.intern(db));
    AssertStatementInference { inference: result }
}
