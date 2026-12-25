use expect_test::expect;

use crate::tests::check_infer;

#[test]
fn if_chain_conditions() {
    check_infer(
        "
        fn foo() {
            if false {
            } else if 1 == 1 {
            } else if false {
            } else {
            }
        }
        ",
        expect![[r#"
            18..23 'false': bool
        "#]],
    );
}
