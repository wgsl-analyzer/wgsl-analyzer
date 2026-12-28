use base_db::Intern as _;
use hir_def::db::GlobalAssertStatementId;

use crate::{db::HirDatabase, infer::InferenceResult, ty::TypeKind};
#[derive(PartialEq, Eq, Debug)]
pub struct AssertStatementInference {
    pub inference: InferenceResult,
}

#[salsa::tracked]
impl AssertStatementInference {
    #[salsa::tracked(returns(ref))]
    pub fn of(
        db: &dyn HirDatabase,
        id: GlobalAssertStatementId,
    ) -> Self {
        assert_statement_infer(db, id)
    }
}

fn assert_statement_infer(
    db: &dyn HirDatabase,
    _id: GlobalAssertStatementId,
) -> AssertStatementInference {
    let result = InferenceResult::new_signature(TypeKind::Error.intern(db));
    AssertStatementInference { inference: result }
}
