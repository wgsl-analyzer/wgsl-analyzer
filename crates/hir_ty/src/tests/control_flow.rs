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
            40..41 '1': integer
            40..46 '1 == 1': bool
            45..46 '1': integer
            63..68 'false': bool
        "#]],
    );
}
