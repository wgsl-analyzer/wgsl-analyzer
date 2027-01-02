use expect_test::expect;

use crate::tests::check_infer;

#[test]
fn type_alias_in_struct() {
    check_infer(
        "
        alias Foo = u32;
        struct S { x: Foo }

        fn foo() {
            let a = S(5);
            let b = a.x + 10u;
        }
        ",
        expect![[r#"
            0..16 'Foo': u32
            57..58 'a': S
            61..65 'S(5)': S
            63..64 '5': integer
            75..76 'b': u32
            79..80 'a': S
            79..82 'a.x': u32
            79..88 'a.x + 10u': u32
            85..88 '10u': u32
        "#]],
    );
}

#[test]
fn field_expression_on_error_type() {
    check_infer(
        "
        fn foo() {
            let x = Nonsense();
            let a = x.nonsense;
        }
        ",
        expect![[r#"
            19..20 'x': [error]
            23..33 'Nonsense()': [error]
            43..44 'a': [error]
            47..48 'x': [error]
            47..57 'x.nonsense': [error]
            23..31 'Nonsense': `Nonsense` not found in scope
        "#]],
    );
}

#[test]
fn index_expression_on_error_type() {
    check_infer(
        "
        fn foo() {
            let x = Nonsense();
            let a = x[0];
        }
        ",
        expect![[r#"
            19..20 'x': [error]
            23..33 'Nonsense()': [error]
            43..44 'a': [error]
            47..48 'x': [error]
            47..51 'x[0]': [error]
            49..50 '0': integer
            23..31 'Nonsense': `Nonsense` not found in scope
        "#]],
    );
}

#[test]
fn ident_expression_infers_ref() {
    check_infer(
        "
        struct Bar { baz: u32 }

        fn foo() {
            var in_memory = Bar(5);
            let value = in_memory.baz + 10u;
        }
        ",
        expect![[r#"
            44..53 'in_memory': ref<function, Bar, read_write>
            56..62 'Bar(5)': Bar
            60..61 '5': integer
            72..77 'value': u32
            80..89 'in_memory': ref<function, Bar, read_write>
            80..93 'in_memory.baz': ref<function, u32, read_write>
            80..99 'in_mem... + 10u': u32
            96..99 '10u': u32
        "#]],
    );
}

#[test]
fn automatic_ptr_dereference() {
    check_infer(
        "
        struct MyData {
            alpha: f32,
            beta: f32,
        }

        @group(0) @binding(1)
        var<storage, read_write> mybuff: array<MyData>;

        fn my_op(index: u32) {
            mybuff[index].alpha = 1.0;
            let data = &mybuff[index];
            data.alpha = 1.0;
        }
        ",
        expect![[r#"
            72..119 'mybuff': ref<storage, array<MyData>, read_write>
            57..58 '0': integer
            69..70 '1': integer
            130..135 'index': u32
            148..154 'mybuff': ref<storage, array<MyData>, read_write>
            148..161 'mybuff[index]': ref<storage, MyData, read_write>
            148..167 'mybuff....alpha': ref<storage, f32, read_write>
            155..160 'index': u32
            170..173 '1.0': float
            183..187 'data': ptr<storage, MyData, read_write>
            190..204 '&mybuff[index]': ptr<storage, MyData, read_write>
            191..197 'mybuff': ref<storage, array<MyData>, read_write>
            191..204 'mybuff[index]': ref<storage, MyData, read_write>
            198..203 'index': u32
            210..214 'data': ptr<storage, MyData, read_write>
            210..220 'data.alpha': ref<storage, f32, read_write>
            223..226 '1.0': float
        "#]],
    );
}

#[test]
fn ptr_deref_is_ref() {
    check_infer(
        "
        fn foo() {
            var v = vec2(1, 2);
            let p = &v;
            p.x = 2;
        }
        ",
        expect![[r#"
            19..20 'v': ref<function, vec2<i32>, read_write>
            23..33 'vec2(1, 2)': vec2<integer>
            28..29 '1': integer
            31..32 '2': integer
            43..44 'p': ptr<function, vec2<i32>, read_write>
            47..49 '&v': ptr<function, vec2<i32>, read_write>
            48..49 'v': ref<function, vec2<i32>, read_write>
            55..56 'p': ptr<function, vec2<i32>, read_write>
            55..58 'p.x': ref<function, i32, read_write>
            61..62 '2': integer
        "#]],
    );
}

#[test]
fn vec_x_is_ref() {
    check_infer(
        "
        fn foo() {
            var v = vec2(1, 2);
            v.x = v.y;
        }
        ",
        expect![[r#"
            19..20 'v': ref<function, vec2<i32>, read_write>
            23..33 'vec2(1, 2)': vec2<integer>
            28..29 '1': integer
            31..32 '2': integer
            39..40 'v': ref<function, vec2<i32>, read_write>
            39..42 'v.x': ref<function, i32, read_write>
            45..46 'v': ref<function, vec2<i32>, read_write>
            45..48 'v.y': ref<function, i32, read_write>
        "#]],
    );
}

#[test]
fn vec_field_is_not_ref() {
    check_infer(
        "
        fn foo() {
            let not_ref = vec2(1, 2).x;
        }
        ",
        expect![[r#"
            19..26 'not_ref': i32
            29..39 'vec2(1, 2)': vec2<integer>
            29..41 'vec2(1, 2).x': integer
            34..35 '1': integer
            37..38 '2': integer
        "#]],
    );
}

#[test]
fn struct_field_is_not_ref() {
    check_infer(
        "
        struct Bar { baz: u32 }
        fn foo() {
            let not_ref = Bar(0).baz;
        }
        ",
        expect![[r#"
            43..50 'not_ref': u32
            53..59 'Bar(0)': Bar
            53..63 'Bar(0).baz': u32
            57..58 '0': integer
        "#]],
    );
}

#[test]
fn no_such_field_on_struct_ref() {
    check_infer(
        "
        struct Bar { baz: u32 }
        fn foo() {
            var bar = Bar(0);
            let xx = bar.bazzzzz;
        }
        ",
        expect![[r#"
            43..46 'bar': ref<function, Bar, read_write>
            49..55 'Bar(0)': Bar
            53..54 '0': integer
            65..67 'xx': [error]
            70..73 'bar': ref<function, Bar, read_write>
            70..81 'bar.bazzzzz': ref<function, [error], read_write>
            70..81 'bar.bazzzzz': no such field `bazzzzz` on type `ref<function, Bar, read_write>`
        "#]],
    );
}

#[test]
fn no_such_field_on_struct_ptr() {
    check_infer(
        "
        struct Bar { baz: u32 }
        fn foo() {
            var bar = Bar(0);
            let bar_ptr = &bar;
            let x = bar_ptr.bazzz;
        }
        ",
        expect![[r#"
            43..46 'bar': ref<function, Bar, read_write>
            49..55 'Bar(0)': Bar
            53..54 '0': integer
            65..72 'bar_ptr': ptr<function, Bar, read_write>
            75..79 '&bar': ptr<function, Bar, read_write>
            76..79 'bar': ref<function, Bar, read_write>
            89..90 'x': [error]
            93..100 'bar_ptr': ptr<function, Bar, read_write>
            93..106 'bar_ptr.bazzz': ref<function, [error], read_write>
            93..106 'bar_ptr.bazzz': no such field `bazzz` on type `ptr<function, Bar, read_write>`
        "#]],
    );
}

#[test]
fn store_type_must_be_storable() {
    check_infer(
        "
        fn foo() {
            var bar = 1;
            var bar_ptr = &bar;
        }
        ",
        expect![[r#"
            19..22 'bar': ref<function, i32, read_write>
            25..26 '1': integer
            36..43 'bar_ptr': ref<function, [error], read_write>
            46..50 '&bar': ptr<function, i32, read_write>
            47..50 'bar': ref<function, i32, read_write>
            46..50 '&bar': expected a storable type but got ptr<function, i32, read_write>
        "#]],
    );
}

#[test]
fn no_such_field_on_struct() {
    check_infer(
        "
        struct Bar { baz: u32 }
        fn foo() {
            let xx = Bar(0).bazzzzz;
        }
        ",
        expect![[r#"
            43..45 'xx': [error]
            48..54 'Bar(0)': Bar
            48..62 'Bar(0).bazzzzz': [error]
            52..53 '0': integer
            48..62 'Bar(0).bazzzzz': no such field `bazzzzz` on type `Bar`
        "#]],
    );
}

#[test]
fn no_such_field_on_vec() {
    check_infer(
        "
        fn foo() {
            let xyz = vec2(0, 0).xyz;
        }
        ",
        expect![[r#"
            19..22 'xyz': [error]
            25..35 'vec2(0, 0)': vec2<integer>
            25..39 'vec2(0, 0).xyz': [error]
            30..31 '0': integer
            33..34 '0': integer
            25..39 'vec2(0, 0).xyz': no such field `xyz` on type `vec2<integer>`
        "#]],
    );
}

#[test]
fn no_such_field_on_vec_ref() {
    check_infer(
        "
        fn foo() {
            var v = vec2(0, 0);
            let xyz = v.xyz;
        }
        ",
        expect![[r#"
            19..20 'v': ref<function, vec2<i32>, read_write>
            23..33 'vec2(0, 0)': vec2<integer>
            28..29 '0': integer
            31..32 '0': integer
            43..46 'xyz': [error]
            49..50 'v': ref<function, vec2<i32>, read_write>
            49..54 'v.xyz': [error]
            49..54 'v.xyz': no such field `xyz` on type `ref<function, vec2<i32>, read_write>`
        "#]],
    );
}

#[test]
fn no_such_field_on_vec_ptr() {
    check_infer(
        "
        fn foo() {
            var v = vec2(0, 0);
            let v_ptr = &v;
            let xyz = v_ptr.xyz;
        }
        ",
        expect![[r#"
            19..20 'v': ref<function, vec2<i32>, read_write>
            23..33 'vec2(0, 0)': vec2<integer>
            28..29 '0': integer
            31..32 '0': integer
            43..48 'v_ptr': ptr<function, vec2<i32>, read_write>
            51..53 '&v': ptr<function, vec2<i32>, read_write>
            52..53 'v': ref<function, vec2<i32>, read_write>
            63..66 'xyz': [error]
            69..74 'v_ptr': ptr<function, vec2<i32>, read_write>
            69..78 'v_ptr.xyz': [error]
            69..78 'v_ptr.xyz': no such field `xyz` on type `ptr<function, vec2<i32>, read_write>`
        "#]],
    );
}

#[test]
fn address_of_not_reference() {
    check_infer(
        "
        fn foo() {
            let x = 1;
            let x_ptr = &x;
        }
        ",
        expect![[r#"
            19..20 'x': i32
            23..24 '1': integer
            34..39 'x_ptr': [error]
            42..44 '&x': [error]
            43..44 'x': i32
            42..44 '&x': cannot use unary operator `&` on type `i32`
        "#]],
    );
}

#[test]
fn component_reference_from_a_composite_reference() {
    // From example in spec: <https://www.w3.org/TR/WGSL/#example-5aaac12b>
    check_infer(
        "
struct S {
    age: i32,
    weight: f32
}
var<private> person: S;
// Elsewhere, 'person' denotes the reference to the memory underlying the variable,
// and will have type ref<private,S,read_write>.

fn f() {
    var uv: vec2<f32>;
    // For the remainder of this function body, 'uv' denotes the reference
    // to the memory underlying the variable, and will have type
    // ref<function,vec2<f32>,read_write>.

    // Evaluate the left-hand side of the assignment:
    //   Evaluate 'uv.x' to yield a reference:
    //   1. First evaluate 'uv', yielding a reference to the memory for
    //      the 'uv' variable. The result has type ref<function,vec2<f32>,read_write>.
    //   2. Then apply the '.x' vector access phrase, yielding a reference to
    //      the memory for the first component of the vector pointed at by the
    //      reference value from the previous step.
    //      The result has type ref<function,f32,read_write>.
    // Evaluating the right-hand side of the assignment yields the f32 value 1.0.
    // Store the f32 value 1.0 into the storage memory locations referenced by uv.x.
    uv.x = 1.0;

    // Evaluate the left-hand side of the assignment:
    //   Evaluate 'uv[1]' to yield a reference:
    //   1. First evaluate 'uv', yielding a reference to the memory for
    //      the 'uv' variable. The result has type ref<function,vec2<f32>,read_write>.
    //   2. Then apply the '[1]' array index phrase, yielding a reference to
    //      the memory for second component of the vector referenced from
    //      the previous step.  The result has type ref<function,f32,read_write>.
    // Evaluating the right-hand side of the assignment yields the f32 value 2.0.
    // Store the f32 value 2.0 into the storage memory locations referenced by uv[1].
    uv[1] = 2.0;

    var m: mat3x2<f32>;
    // When evaluating 'm[2]':
    // 1. First evaluate 'm', yielding a reference to the memory for
    //    the 'm' variable. The result has type ref<function,mat3x2<f32>,read_write>.
    // 2. Then apply the '[2]' array index phrase, yielding a reference to
    //    the memory for the third column vector pointed at by the reference
    //    value from the previous step.
    //    Therefore the 'm[2]' expression has type ref<function,vec2<f32>,read_write>.
    // The 'let' declaration is for type vec2<f32>, so the declaration
    // statement requires the initializer to be of type vec2<f32>.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the vec2<f32> value loaded
    // from the memory locations referenced by 'm[2]' at the time the declaration
    // is executed.
    let p_m_col2: vec2<f32> = m[2];

    var A: array<i32,5>;
    // When evaluating 'A[4]'
    // 1. First evaluate 'A', yielding a reference to the memory for
    //    the 'A' variable. The result has type ref<function,array<i32,5>,read_write>.
    // 2. Then apply the '[4]' array index phrase, yielding a reference to
    //    the memory for the fifth element of the array referenced by
    //    the reference value from the previous step.
    //    The result value has type ref<function,i32,read_write>.
    // The let-declaration requires the right-hand-side to be of type i32.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the i32 value loaded from
    // the memory locations referenced by 'A[4]' at the time the declaration
    // is executed.
    let A_4_value: i32 = A[4];

    // When evaluating 'person.weight'
    // 1. First evaluate 'person', yielding a reference to the memory for
    //    the 'person' variable declared at module scope.
    //    The result has type ref<private,S,read_write>.
    // 2. Then apply the '.weight' member access phrase, yielding a reference to
    //    the memory for the second member of the memory referenced by
    //    the reference value from the previous step.
    //    The result has type ref<private,f32,read_write>.
    // The let-declaration requires the right-hand-side to be of type f32.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the f32 value loaded from
    // the memory locations referenced by 'person.weight' at the time the
    // declaration is executed.
    let person_weight: f32 = person.weight;

    // Alternatively, references can also be formed from pointers using
    // the same syntax.

    let uv_ptr = &uv;
    // For the remainder of this function body, 'uv_ptr' denotes a pointer
    // to the memory underlying 'uv', and will have the type
    // ptr<function,vec2<f32>,read_write>.

    // Evaluate the left-hand side of the assignment:
    //   Evaluate '*uv_ptr' to yield a reference:
    //   1. First evaluate 'uv_ptr', yielding a pointer to the memory for
    //      the 'uv' variable. The result has type ptr<function,vec2<f32>,read_write>.
    //   2. Then apply the indirection expression operator, yielding a
    //      reference to memory for 'uv'.
    // Evaluating the right-hand side of the assignment yields the vec2<f32> value (1.0, 2.0).
    // Store the value (1.0, 2.0) into the storage memory locations referenced by uv.
    *uv_ptr = vec2f(1.0, 2.0);

    // Evaluate the left-hand side of the assignment:
    //   Evaluate 'uv_ptr.x' to yield a reference:
    //   1. First evaluate 'uv_ptr', yielding a pointer to the memory for
    //      the 'uv' variable. The result has type ptr<function,vec2<f32>,read_write>.
    //   2. Then apply the '.x' vector access phrase, yielding a reference to
    //      the memory for the first component of the vector pointed at by the
    //      reference value from the previous step.
    //      The result has type ref<function,f32,read_write>.
    // Evaluating the right-hand side of the assignment yields the f32 value 1.0.
    // Store the f32 value 1.0 into the storage memory locations referenced by uv.x.
    uv_ptr.x = 1.0;

    // Evaluate the left-hand side of the assignment:
    //   Evaluate 'uv_ptr[1]' to yield a reference:
    //   1. First evaluate 'uv_ptr', yielding a pointer to the memory for
    //      the 'uv' variable. The result has type ptr<function,vec2<f32>,read_write>.
    //   2. Then apply the '[1]' array index phrase, yielding a reference to
    //      the memory for second component of the vector referenced from
    //      the previous step.  The result has type ref<function,f32,read_write>.
    // Evaluating the right-hand side of the assignment yields the f32 value 2.0.
    // Store the f32 value 2.0 into the storage memory locations referenced by uv[1].
    uv_ptr[1] = 2.0;

    let m_ptr = &m;
    // When evaluating 'm_ptr[2]':
    // 1. First evaluate 'm_ptr', yielding a pointer to the memory for
    //    the 'm' variable. The result has type ptr<function,mat3x2<f32>,read_write>.
    // 2. Then apply the '[2]' array index phrase, yielding a reference to
    //    the memory for the third column vector pointed at by the reference
    //    value from the previous step.
    //    Therefore the 'm[2]' expression has type ref<function,vec2<f32>,read_write>.
    // The 'let' declaration is for type vec2<f32>, so the declaration
    // statement requires the initializer to be of type vec2<f32>.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the vec2<f32> value loaded
    // from the memory locations referenced by 'm[2]' at the time the declaration
    // is executed.
    let p_m_col2: vec2<f32> = m_ptr[2];

    let A_ptr = &A;
    // When evaluating 'A[4]'
    // 1. First evaluate 'A', yielding a pointer to the memory for
    //    the 'A' variable. The result has type ptr<function,array<i32,5>,read_write>.
    // 2. Then apply the '[4]' array index phrase, yielding a reference to
    //    the memory for the fifth element of the array referenced by
    //    the reference value from the previous step.
    //    The result value has type ref<function,i32,read_write>.
    // The let-declaration requires the right-hand-side to be of type i32.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the i32 value loaded from
    // the memory locations referenced by 'A[4]' at the time the declaration
    // is executed.
    let A_4_value: i32 = A_ptr[4];

    let person_ptr = &person;
    // When evaluating 'person.weight'
    // 1. First evaluate 'person_ptr', yielding a pointer to the memory for
    //    the 'person' variable declared at module scope.
    //    The result has type ptr<private,S,read_write>.
    // 2. Then apply the '.weight' member access phrase, yielding a reference to
    //    the memory for the second member of the memory referenced by
    //    the reference value from the previous step.
    //    The result has type ref<private,f32,read_write>.
    // The let-declaration requires the right-hand-side to be of type f32.
    // The Load Rule applies (because no other type rule can apply), and
    // the evaluation of the initializer yields the f32 value loaded from
    // the memory locations referenced by 'person.weight' at the time the
    // declaration is executed.
    let person_weight: f32 = person_ptr.weight;
}
",
        expect![[r#"
            43..66 'person': ref<private, S, read_write>
            218..220 'uv': ref<function, vec2<f32>, read_write>
            1119..1121 'uv': ref<function, vec2<f32>, read_write>
            1119..1123 'uv.x': ref<function, f32, read_write>
            1126..1129 '1.0': float
            1798..1800 'uv': ref<function, vec2<f32>, read_write>
            1798..1803 'uv[1]': ref<function, f32, read_write>
            1801..1802 '1': integer
            1806..1809 '2.0': float
            1820..1821 'm': ref<function, mat3x2<f32>, read_write>
            2697..2705 'p_m_col2': vec2<f32>
            2719..2720 'm': ref<function, mat3x2<f32>, read_write>
            2719..2723 'm[2]': ref<function, vec2<f32>, read_write>
            2721..2722 '2': integer
            2734..2735 'A': ref<function, array<i32, 5>, read_write>
            3529..3538 'A_4_value': i32
            3546..3547 'A': ref<function, array<i32, 5>, read_write>
            3546..3550 'A[4]': ref<function, i32, read_write>
            3548..3549 '4': integer
            4382..4395 'person_weight': f32
            4403..4409 'person': ref<private, S, read_write>
            4403..4416 'person.weight': ref<private, f32, read_write>
            4524..4530 'uv_ptr': ptr<function, vec2<f32>, read_write>
            4533..4536 '&uv': ptr<function, vec2<f32>, read_write>
            4534..4536 'uv': ref<function, vec2<f32>, read_write>
            5281..5288 '*uv_ptr': ref<function, vec2<f32>, read_write>
            5282..5288 'uv_ptr': ptr<function, vec2<f32>, read_write>
            5291..5306 'vec2f(1.0, 2.0)': vec2<f32>
            5297..5300 '1.0': float
            5302..5305 '2.0': float
            6017..6023 'uv_ptr': ptr<function, vec2<f32>, read_write>
            6017..6025 'uv_ptr.x': ref<function, f32, read_write>
            6028..6031 '1.0': float
            6706..6712 'uv_ptr': ptr<function, vec2<f32>, read_write>
            6706..6715 'uv_ptr[1]': ref<function, f32, read_write>
            6713..6714 '1': integer
            6718..6721 '2.0': float
            6732..6737 'm_ptr': ptr<function, mat3x2<f32>, read_write>
            6740..6742 '&m': ptr<function, mat3x2<f32>, read_write>
            6741..6742 'm': ref<function, mat3x2<f32>, read_write>
            7611..7619 'p_m_col2': vec2<f32>
            7633..7638 'm_ptr': ptr<function, mat3x2<f32>, read_write>
            7633..7641 'm_ptr[2]': ref<function, vec2<f32>, read_write>
            7639..7640 '2': integer
            7652..7657 'A_ptr': ptr<function, array<i32, 5>, read_write>
            7660..7662 '&A': ptr<function, array<i32, 5>, read_write>
            7661..7662 'A': ref<function, array<i32, 5>, read_write>
            8440..8449 'A_4_value': i32
            8457..8462 'A_ptr': ptr<function, array<i32, 5>, read_write>
            8457..8465 'A_ptr[4]': ref<function, i32, read_write>
            8463..8464 '4': integer
            8476..8486 'person_ptr': ptr<private, S, read_write>
            8489..8496 '&person': ptr<private, S, read_write>
            8490..8496 'person': ref<private, S, read_write>
            9329..9342 'person_weight': f32
            9350..9360 'person_ptr': ptr<private, S, read_write>
            9350..9367 'person...weight': ref<private, f32, read_write>
        "#]],
    );
}

#[test]
fn vec_swizzle_too_high_one() {
    check_infer(
        "
        fn foo() {
            let x = vec2();
            let s = x.z;
        }
        ",
        expect![[r#"
            19..20 'x': vec2<i32>
            23..29 'vec2()': vec2<integer>
            39..40 's': [error]
            43..44 'x': vec2<i32>
            43..46 'x.z': [error]
            43..46 'x.z': no such field `z` on type `vec2<i32>`
        "#]],
    );
}

#[test]
fn vec_swizzle_too_high_multiple() {
    check_infer(
        "
        fn foo() {
            let x = vec2();
            let s = x.zz;
        }
        ",
        expect![[r#"
            19..20 'x': vec2<i32>
            23..29 'vec2()': vec2<integer>
            39..40 's': [error]
            43..44 'x': vec2<i32>
            43..47 'x.zz': [error]
            43..47 'x.zz': no such field `zz` on type `vec2<i32>`
        "#]],
    );
}

#[test]
fn vec_swizzle_bad() {
    check_infer(
        "
        fn foo() {
            let v = vec2();
            let s = v.c;
        }
        ",
        expect![[r#"
            19..20 'v': vec2<i32>
            23..29 'vec2()': vec2<integer>
            39..40 's': [error]
            43..44 'v': vec2<i32>
            43..46 'v.c': [error]
            43..46 'v.c': no such field `c` on type `vec2<i32>`
        "#]],
    );
}

#[test]
fn mixing_swizzles() {
    check_infer(
        "
fn foo() {
    let v = vec2().rx;
}
        ",
        expect![[r#"
            19..20 'v': [error]
            23..29 'vec2()': vec2<integer>
            23..32 'vec2().rx': [error]
            23..32 'vec2().rx': no such field `rx` on type `vec2<integer>`
        "#]],
    );
}

#[test]
fn more_than_four_swizzle_components() {
    check_infer(
        "
fn foo() {
    let v = vec2().rrrrr;
}
        ",
        expect![[r#"
            19..20 'v': [error]
            23..29 'vec2()': vec2<integer>
            23..35 'vec2().rrrrr': [error]
            23..35 'vec2().rrrrr': no such field `rrrrr` on type `vec2<integer>`
        "#]],
    );
}

#[test]
fn coverage_vec4_r() {
    check_infer(
        "
        fn foo() {
            let v = vec4().rrrr;
        }
        ",
        expect![[r#"
            19..20 'v': vec4<i32>
            23..29 'vec4()': vec4<integer>
            23..34 'vec4().rrrr': vec4<integer>
        "#]],
    );
}

#[test]
fn ref_vec_read_swizzle() {
    check_infer(
        "
        @group(0) @binding(0)
        var<storage, read> v: vec3<f32>;

        fn foo() {
            let x = v.yx;
        }
        ",
        expect![[r#"
            22..54 'v': ref<storage, vec3<f32>, read>
            7..8 '0': integer
            19..20 '0': integer
            75..76 'x': vec2<f32>
            79..80 'v': ref<storage, vec3<f32>, read>
            79..83 'v.yx': vec2<f32>
        "#]],
    );
}

#[test]
fn bad_swizzle_assignment() {
    check_infer(
        "
        fn foo() {
            var x = vec2();
            x.xy = true;
        }
        ",
        expect![[r#"
            19..20 'x': ref<function, vec2<i32>, read_write>
            23..29 'vec2()': vec2<integer>
            35..36 'x': ref<function, vec2<i32>, read_write>
            35..39 'x.xy': swizzle<function, i32, 2, 2>
            42..46 'true': bool
            42..46 'true': expected vec2<i32> but got bool
        "#]],
    );
}

#[test]
fn assign_to_error() {
    check_infer(
        "
        var<workgroup> x: Foo;

        fn foo() {
            x = x;
        }
        ",
        expect![[r#"
            0..22 'x': ref<workgroup, [error], read_write>
            18..21 'Foo': `Foo` not found in scope
            39..40 'x': ref<workgroup, [error], read_write>
            43..44 'x': ref<workgroup, [error], read_write>
        "#]],
    );
}

#[test]
fn struct_constructor_is_empty() {
    check_infer(
        "
        struct S { u: u32, a: array<f32, 3> };

        fn foo() {
            let s = S();
        }
        ",
        expect![[r#"
            59..60 's': S
            63..66 'S()': S
        "#]],
    );
}

#[test]
fn struct_constructor_is_correct() {
    check_infer(
        "
        struct S { u: u32, a: array<f32, 3> };

        fn foo() {
            let s = S(1u, array<f32, 3>(1.0, 2.0, 3.0));
        }
        ",
        expect![[r#"
            59..60 's': S
            63..98 'S(1u, ... 3.0))': S
            65..67 '1u': u32
            69..97 'array<..., 3.0)': array<f32, 3>
            83..86 '1.0': float
            88..91 '2.0': float
            93..96 '3.0': float
        "#]],
    );
}

#[test]
fn struct_constructor_unrefs() {
    check_infer(
        "
        struct S { u: u32, a: array<f32, 3> };

        fn foo() {
            var u = 1u;
            var a = array<f32, 3>(1.0, 2.0, 3.0);
            let s = S(u, a);
        }
        ",
        expect![[r#"
            59..60 'u': ref<function, u32, read_write>
            63..65 '1u': u32
            75..76 'a': ref<function, array<f32, 3>, read_write>
            79..107 'array<..., 3.0)': array<f32, 3>
            93..96 '1.0': float
            98..101 '2.0': float
            103..106 '3.0': float
            117..118 's': S
            121..128 'S(u, a)': S
            123..124 'u': ref<function, u32, read_write>
            126..127 'a': ref<function, array<f32, 3>, read_write>
        "#]],
    );
}

#[test]
fn struct_constructor_not_enough_args() {
    check_infer(
        "
        struct S { u: u32, a: array<f32, 3> };

        fn foo() {
            let s = S(1u);
        }
        ",
        expect![[r#"
            59..60 's': [error]
            63..68 'S(1u)': [error]
            65..67 '1u': u32
            63..64 'S': expected `2` arguments, but received `1`
        "#]],
    );
}

#[test]
fn struct_constructor_incorrect_types() {
    check_infer(
        "
        struct S { u: u32, a: array<f32, 3> };

        fn foo() {
            let s = S(1.0f, vec3f(1.0, 2.0, 3.0));
        }
        ",
        expect![[r#"
            59..60 's': [error]
            63..92 'S(1.0f... 3.0))': [error]
            65..69 '1.0f': f32
            71..91 'vec3f(..., 3.0)': vec3<f32>
            77..80 '1.0': float
            82..85 '2.0': float
            87..90 '3.0': float
            65..69 '1.0f': expected u32 but got f32
            71..91 'vec3f(..., 3.0)': expected array<f32, 3> but got vec3<f32>
        "#]],
    );
}

#[test]
fn const_array() {
    check_infer(
        "
        const a: array<f32, 1> = array(1);
        const b = array(1,2,3);
        ",
        expect![[r#"
            0..34 'a': array<f32, 1>
            25..33 'array(1)': array<integer, 1>
            31..32 '1': integer
            35..58 'b': array<integer, 3>
            45..57 'array(1,2,3)': array<integer, 3>
            51..52 '1': integer
            53..54 '2': integer
            55..56 '3': integer
        "#]],
    );
}

#[test]
fn const_vec() {
    check_infer(
        "
        const a: vec3<u32> = vec3(1);
        const b = vec2f();
        const c = vec2();
        ",
        expect![[r#"
            0..29 'a': vec3<u32>
            21..28 'vec3(1)': vec3<integer>
            26..27 '1': integer
            30..48 'b': vec2<f32>
            40..47 'vec2f()': vec2<f32>
            49..66 'c': vec2<integer>
            59..65 'vec2()': vec2<integer>
        "#]],
    );
}

#[test]
fn const_array_of_vec() {
    check_infer(
        "
        const pos = array(vec2(1.0,  1.0), vec2(1.0, -1.0));
        const pos_explicit = array<vec2f, 1>(vec2(-1.0, -1.0));
        ",
        expect![[r#"
            0..52 'pos': array<vec2<float>, 2>
            12..51 'array(...-1.0))': array<vec2<float>, 2>
            18..33 'vec2(1.0,  1.0)': vec2<float>
            23..26 '1.0': float
            29..32 '1.0': float
            35..50 'vec2(1.0, -1.0)': vec2<float>
            40..43 '1.0': float
            45..49 '-1.0': float
            46..49 '1.0': float
            53..108 'pos_explicit': array<vec2<f32>, 1>
            74..107 'array<...-1.0))': array<vec2<f32>, 1>
            90..106 'vec2(-... -1.0)': vec2<float>
            95..99 '-1.0': float
            96..99 '1.0': float
            101..105 '-1.0': float
            102..105 '1.0': float
        "#]],
    );
}

#[test]
fn const_u32_as_array_size() {
    check_infer(
        "
        const maxLayers = 12u;
        var<private> layers: array<f32, maxLayers>;
        ",
        expect![[r#"
            0..22 'maxLayers': u32
            18..21 '12u': u32
            23..66 'layers': ref<private, array<f32>, read_write>
            55..64 'maxLayers': expected integer but got [error]
            23..66 'layers': expected a constructible type but got array<f32>
        "#]],
    );
}

#[test]
fn multiply_with_minus_one() {
    check_infer(
        r#"
    const x: i32 = 1;
    const y = x * -1;
        "#,
        expect![[r#"
            0..17 'x': i32
            15..16 '1': integer
            18..35 'y': i32
            28..29 'x': i32
            28..34 'x * -1': i32
            32..34 '-1': integer
            33..34 '1': integer
        "#]],
    );
}

#[test]
fn var_array() {
    check_infer(
        "
        @group(0) @binding(0) var<storage, read_write> data: array<f32>;
        ",
        expect![[r#"
            22..64 'data': ref<storage, array<f32>, read_write>
            7..8 '0': integer
            19..20 '0': integer
        "#]],
    );
}

#[test]
fn break_if_bool() {
    check_infer(
        "
        fn foo() {
            let a = 3;
            loop { continuing { break if a > 2; } }
        }
        ",
        expect![[r#"
            19..20 'a': i32
            23..24 '3': integer
            59..60 'a': i32
            59..64 'a > 2': bool
            63..64 '2': integer
        "#]],
    );
}

#[test]
fn abstract_number_for_const() {
    check_infer(
        "
const some_integer = 1;
const some_i32: i32 = 1;
        ",
        expect![[r#"
            0..23 'some_integer': integer
            21..22 '1': integer
            24..48 'some_i32': i32
            46..47 '1': integer
        "#]],
    );
}

#[test]
fn assign_abstract_number() {
    check_infer(
        "
var<private> i32_from_type : i32 = 3;

fn main() {
let some_i32 = 2;
let some_u32: u32 = 2;
var i32_from_type : i32 = 3;
var f32_promotion : f32 = 5;
}
        ",
        expect![[r#"
            0..37 'i32_from_type': ref<private, i32, read_write>
            35..36 '3': integer
            55..63 'some_i32': i32
            66..67 '2': integer
            73..81 'some_u32': u32
            89..90 '2': integer
            96..109 'i32_from_type': ref<function, i32, read_write>
            118..119 '3': integer
            125..138 'f32_promotion': ref<function, f32, read_write>
            147..148 '5': integer
        "#]],
    );
}

#[test]
fn negate_abstract_number() {
    check_infer(
        "
const a = -4;
const b: f32 = -3.5;
        ",
        expect![[r#"
            0..13 'a': integer
            10..12 '-4': integer
            11..12 '4': integer
            14..34 'b': f32
            29..33 '-3.5': float
            30..33 '3.5': float
        "#]],
    );
}

#[test]
fn add_abstract_integers() {
    check_infer(
        "
fn main() {
var u32_expr1 = 6 + 1u;
var u32_expr2 = 1u + (1 + 2);
}
    ",
        expect![[r#"
            16..25 'u32_expr1': ref<function, u32, read_write>
            28..29 '6': integer
            28..34 '6 + 1u': u32
            32..34 '1u': u32
            40..49 'u32_expr2': ref<function, u32, read_write>
            52..54 '1u': u32
            52..64 '1u + (1 + 2)': u32
            57..64 '(1 + 2)': integer
            58..59 '1': integer
            62..63 '2': integer
        "#]],
    );
}

#[test]
fn add_abstract_floats() {
    check_infer(
        "
fn main() {
let f32_promotion1 = 1.0 + 2 + 3;
let f32_promotion2 = 2 + 1.0 + 3;
let f32_promotion3 = 1f + ((2 + 3) + 4);
let f32_promotion4 = ((2 + (3 + 1f)) + 4);
}
    ",
        expect![[r#"
            16..30 'f32_promotion1': f32
            33..36 '1.0': float
            33..40 '1.0 + 2': float
            33..44 '1.0 + 2 + 3': float
            39..40 '2': integer
            43..44 '3': integer
            50..64 'f32_promotion2': f32
            67..68 '2': integer
            67..74 '2 + 1.0': float
            67..78 '2 + 1.0 + 3': float
            71..74 '1.0': float
            77..78 '3': integer
            84..98 'f32_promotion3': f32
            101..103 '1f': f32
            101..119 '1f + (...) + 4)': f32
            106..119 '((2 + 3) + 4)': integer
            107..114 '(2 + 3)': integer
            108..109 '2': integer
            112..113 '3': integer
            117..118 '4': integer
            125..139 'f32_promotion4': f32
            142..162 '((2 + ...) + 4)': f32
            143..157 '(2 + (3 + 1f))': f32
            144..145 '2': integer
            148..156 '(3 + 1f)': f32
            149..150 '3': integer
            153..155 '1f': f32
            160..161 '4': integer
        "#]],
    );
}

#[test]
fn call_with_abstract_numbers() {
    check_infer(
        "
fn main() {
let i32_clamp = clamp(1, -5, 5);
let u32_clamp = clamp(5, 0, 1u);
let f32_clamp = clamp(0, 1f, 1);
}
    ",
        expect![[r#"
            16..25 'i32_clamp': i32
            28..43 'clamp(1, -5, 5)': integer
            34..35 '1': integer
            37..39 '-5': integer
            38..39 '5': integer
            41..42 '5': integer
            49..58 'u32_clamp': u32
            61..76 'clamp(5, 0, 1u)': u32
            67..68 '5': integer
            70..71 '0': integer
            73..75 '1u': u32
            82..91 'f32_clamp': f32
            94..109 'clamp(0, 1f, 1)': f32
            100..101 '0': integer
            103..105 '1f': f32
            107..108 '1': integer
        "#]],
    );
}

#[test]
fn call_user_defined_with_abstract_numbers() {
    check_infer(
        "
fn make_one(x: f32) -> u32 {
  return 1u;
}

fn main() {
    let a = make_one(0.333);
}


",
        expect![[r#"
            12..13 'x': f32
            38..40 '1u': u32
            65..66 'a': u32
            69..84 'make_one(0.333)': u32
            78..83 '0.333': float
        "#]],
    );
}

#[test]
fn vec_constructors() {
    check_infer(
        "
const a = vec3(1f, 2f, 3f);
fn main() {
let b = vec4(vec3f(1f), 1f);
}
    ",
        expect![[r#"
            0..27 'a': vec3<f32>
            10..26 'vec3(1...f, 3f)': vec3<f32>
            15..17 '1f': f32
            19..21 '2f': f32
            23..25 '3f': f32
            44..45 'b': vec4<f32>
            48..67 'vec4(v...), 1f)': vec4<f32>
            53..62 'vec3f(1f)': vec3<f32>
            59..61 '1f': f32
            64..66 '1f': f32
        "#]],
    );
}

#[test]
fn texture_storage_2d_template() {
    check_infer(
        "
var framebuffer : texture_storage_2d<rgba16float, write>;
    ",
        expect![[r#"
            0..57 'framebuffer': ref<handle, texture_storage_2d<rgba16float,write>, read>
        "#]],
    );
}

#[test]
fn global_assert_statement_correct() {
    check_infer(
        "
        const a = 29;
        const_assert 27 < a;
    ",
        expect![[r#"
            0..13 'a': integer
            10..12 '29': integer
            27..29 '27': integer
            27..33 '27 < a': bool
            32..33 'a': integer
        "#]],
    );
}

#[test]
fn global_assert_statement_wrong() {
    check_infer(
        "
        const a = 29;
        const_assert 27 + a;
    ",
        expect![[r#"
            0..13 'a': integer
            10..12 '29': integer
            27..29 '27': integer
            27..33 '27 + a': integer
            32..33 'a': integer
            27..33 '27 + a': expected bool but got integer
        "#]],
    );
}

#[test]
fn global_var_function_address_space_error() {
    check_infer(
        "var<function> not_allowed_at_module_level: u32;",
        expect![[r#"
            0..47 'not_al..._level': ref<function, u32, read_write>
            4..12 'function': unexpected template argument `function`
        "#]],
    );
}

#[test]
fn no_crash_on_hex_int() {
    // See: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/826
    check_infer(
        "
fn f() {
    let i2 = 0u;
    let p0 = (i2 >> 0u) & 0xf;
}
",
        expect![[r#"
            17..19 'i2': u32
            22..24 '0u': u32
            34..36 'p0': u32
            39..49 '(i2 >> 0u)': u32
            39..55 '(i2 >>... & 0xf': u32
            40..42 'i2': u32
            46..48 '0u': u32
            52..55 '0xf': integer
        "#]],
    );
}

#[test]
fn array_index_is_i32() {
    check_infer(
        "
        const index = 1i;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..17 'index': i32
            14..16 '1i': i32
            18..53 'arr': array<i32, 3>
            30..52 'array<... 2, 3)': array<i32, 3>
            44..45 '1': integer
            47..48 '2': integer
            50..51 '3': integer
            54..75 'a': i32
            64..67 'arr': array<i32, 3>
            64..74 'arr[index]': i32
            68..73 'index': i32
        "#]],
    );
}

#[test]
fn array_index_is_u32() {
    check_infer(
        "
        const index = 1u;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..17 'index': u32
            14..16 '1u': u32
            18..53 'arr': array<i32, 3>
            30..52 'array<... 2, 3)': array<i32, 3>
            44..45 '1': integer
            47..48 '2': integer
            50..51 '3': integer
            54..75 'a': i32
            64..67 'arr': array<i32, 3>
            64..74 'arr[index]': i32
            68..73 'index': u32
        "#]],
    );
}

#[test]
fn array_index_is_abstract_int() {
    check_infer(
        "
        const index = 1;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..16 'index': integer
            14..15 '1': integer
            17..52 'arr': array<i32, 3>
            29..51 'array<... 2, 3)': array<i32, 3>
            43..44 '1': integer
            46..47 '2': integer
            49..50 '3': integer
            53..74 'a': i32
            63..66 'arr': array<i32, 3>
            63..73 'arr[index]': i32
            67..72 'index': integer
        "#]],
    );
}

#[test]
fn array_index_is_not_f32() {
    check_infer(
        "
        const index = 1.0f;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..19 'index': f32
            14..18 '1.0f': f32
            20..55 'arr': array<i32, 3>
            32..54 'array<... 2, 3)': array<i32, 3>
            46..47 '1': integer
            49..50 '2': integer
            52..53 '3': integer
            56..77 'a': i32
            66..69 'arr': array<i32, 3>
            66..76 'arr[index]': i32
            70..75 'index': f32
            70..75 'index': expected i32 or u32 but got f32
        "#]],
    );
}

#[test]
fn array_index_is_ref_i32() {
    check_infer(
        "
        fn test() {
            var arr: array<i32, 1> = array(1);
            var index = 1i;
            const a = arr[index];
        }
        ",
        expect![[r#"
            20..23 'arr': ref<function, array<i32, 1>, read_write>
            41..49 'array(1)': array<integer, 1>
            47..48 '1': integer
            59..64 'index': ref<function, i32, read_write>
            67..69 '1i': i32
            81..82 'a': ref<function, i32, read_write>
            85..88 'arr': ref<function, array<i32, 1>, read_write>
            85..95 'arr[index]': ref<function, i32, read_write>
            89..94 'index': ref<function, i32, read_write>
        "#]],
    );
}

#[test]
fn array_index_is_not_ref_f32() {
    check_infer(
        "
        fn test() {
            var arr: array<i32, 1> = array(1);
            var index = 1.0f;
            const a = arr[index];
        }
        ",
        expect![[r#"
            20..23 'arr': ref<function, array<i32, 1>, read_write>
            41..49 'array(1)': array<integer, 1>
            47..48 '1': integer
            59..64 'index': ref<function, f32, read_write>
            67..71 '1.0f': f32
            83..84 'a': ref<function, i32, read_write>
            87..90 'arr': ref<function, array<i32, 1>, read_write>
            87..97 'arr[index]': ref<function, i32, read_write>
            91..96 'index': ref<function, f32, read_write>
            91..96 'index': expected i32 or u32 but got f32
        "#]],
    );
}

#[test]
fn array_index_is_not_abstract_float() {
    check_infer(
        "
        const index = 1.0;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..18 'index': float
            14..17 '1.0': float
            19..54 'arr': array<i32, 3>
            31..53 'array<... 2, 3)': array<i32, 3>
            45..46 '1': integer
            48..49 '2': integer
            51..52 '3': integer
            55..76 'a': i32
            65..68 'arr': array<i32, 3>
            65..75 'arr[index]': i32
            69..74 'index': float
            69..74 'index': expected i32 or u32 but got float
        "#]],
    );
}

#[test]
fn array_index_is_not_bool() {
    check_infer(
        "
        const index = true;
        const arr = array<i32, 3>(1, 2, 3);
        const a = arr[index];
        ",
        expect![[r#"
            0..19 'index': bool
            14..18 'true': bool
            20..55 'arr': array<i32, 3>
            32..54 'array<... 2, 3)': array<i32, 3>
            46..47 '1': integer
            49..50 '2': integer
            52..53 '3': integer
            56..77 'a': i32
            66..69 'arr': array<i32, 3>
            66..76 'arr[index]': i32
            70..75 'index': bool
            70..75 'index': expected i32 or u32 but got bool
        "#]],
    );
}

#[test]
fn vec_index_is_int() {
    check_infer(
        "
        const index = 1i;
        const vec = vec3<f32>(1.0, 2.0, 3.0);
        const a = vec[index];
        ",
        expect![[r#"
            0..17 'index': i32
            14..16 '1i': i32
            18..55 'vec': vec3<f32>
            30..54 'vec3<f..., 3.0)': vec3<f32>
            40..43 '1.0': float
            45..48 '2.0': float
            50..53 '3.0': float
            56..77 'a': f32
            66..69 'vec': vec3<f32>
            66..76 'vec[index]': f32
            70..75 'index': i32
        "#]],
    );
}

#[test]
fn vec_index_is_not_f32() {
    check_infer(
        "
        const index = 1.0f;
        const vec = vec3<f32>(1.0, 2.0, 3.0);
        const a = vec[index];
        ",
        expect![[r#"
            0..19 'index': f32
            14..18 '1.0f': f32
            20..57 'vec': vec3<f32>
            32..56 'vec3<f..., 3.0)': vec3<f32>
            42..45 '1.0': float
            47..50 '2.0': float
            52..55 '3.0': float
            58..79 'a': f32
            68..71 'vec': vec3<f32>
            68..78 'vec[index]': f32
            72..77 'index': f32
            72..77 'index': expected i32 or u32 but got f32
        "#]],
    );
}

#[test]
fn mat_index_is_int() {
    check_infer(
        "
        const index = 1i;
        const mat = mat2x2<f32>(1.0, 2.0, 3.0, 4.0);
        const a = mat[index][0];
        ",
        expect![[r#"
            0..17 'index': i32
            14..16 '1i': i32
            18..62 'mat': mat2x2<f32>
            30..61 'mat2x2..., 4.0)': mat2x2<f32>
            42..45 '1.0': float
            47..50 '2.0': float
            52..55 '3.0': float
            57..60 '4.0': float
            63..87 'a': f32
            73..76 'mat': mat2x2<f32>
            73..83 'mat[index]': vec2<f32>
            73..86 'mat[index][0]': f32
            77..82 'index': i32
            84..85 '0': integer
        "#]],
    );
}

#[test]
fn concretize_matrix() {
    check_infer(
        "
        fn foo() {
            let x = bar(mat2x2(0, 0, 0, 0));
        }
        fn bar(baz: mat2x2<f32>) -> u32 { return 0; }
        ",
        expect![[r#"
            19..20 'x': u32
            23..46 'bar(ma...0, 0))': u32
            27..45 'mat2x2... 0, 0)': mat2x2<float>
            34..35 '0': integer
            37..38 '0': integer
            40..41 '0': integer
            43..44 '0': integer
            57..60 'baz': mat2x2<f32>
            91..92 '0': integer
        "#]],
    );
}

#[test]
fn mat_index_i_is_not_f32() {
    check_infer(
        "
        const index = 1.0f;
        const mat = mat2x2<f32>(1.0, 2.0, 3.0, 4.0);
        const a = mat[index][0];
        ",
        expect![[r#"
            0..19 'index': f32
            14..18 '1.0f': f32
            20..64 'mat': mat2x2<f32>
            32..63 'mat2x2..., 4.0)': mat2x2<f32>
            44..47 '1.0': float
            49..52 '2.0': float
            54..57 '3.0': float
            59..62 '4.0': float
            65..89 'a': f32
            75..78 'mat': mat2x2<f32>
            75..85 'mat[index]': vec2<f32>
            75..88 'mat[index][0]': f32
            79..84 'index': f32
            86..87 '0': integer
            79..84 'index': expected i32 or u32 but got f32
        "#]],
    );
}

#[test]
fn mat_index_j_is_not_f32() {
    check_infer(
        "
        const index = 1.0f;
        const mat = mat2x2<f32>(1.0, 2.0, 3.0, 4.0);
        const a = mat[0][index];
        ",
        expect![[r#"
            0..19 'index': f32
            14..18 '1.0f': f32
            20..64 'mat': mat2x2<f32>
            32..63 'mat2x2..., 4.0)': mat2x2<f32>
            44..47 '1.0': float
            49..52 '2.0': float
            54..57 '3.0': float
            59..62 '4.0': float
            65..89 'a': f32
            75..78 'mat': mat2x2<f32>
            75..81 'mat[0]': vec2<f32>
            75..88 'mat[0][index]': f32
            79..80 '0': integer
            82..87 'index': f32
            82..87 'index': expected i32 or u32 but got f32
        "#]],
    );
}

#[test]
fn naga_shader_int64() {
    check_infer(
        "
enable wgpu_int64;
fn foo(bar: i64, baz: u64) {}
",
        expect![[r#"
            26..29 'bar': i64
            36..39 'baz': u64
        "#]],
    );
}

#[test]
fn no_builtin_overload() {
    check_infer(
        "
        const x = 1f + mat2x2f();
        ",
        expect![[r#"
            0..25 'x': [error]
            10..12 '1f': f32
            10..24 '1f + mat2x2f()': [error]
            15..24 'mat2x2f()': mat2x2<f32>
            10..24 '1f + mat2x2f()': cannot use binary operator `+` with operands `f32` and `mat2x2<f32>`
        "#]],
    );
}

#[test]
fn deref_not_a_pointer() {
    check_infer(
        "
        var<private> x = *1f;
        ",
        expect![[r#"
            0..21 'x': ref<private, [error], read_write>
            17..20 '*1f': [error]
            18..20 '1f': f32
            17..20 '*1f': cannot use unary operator `*` on type `f32`
        "#]],
    );
}

#[test]
fn no_constructor() {
    check_infer(
        "
        const x = vec2f(1, 2, 3);
        ",
        expect![[r#"
            0..25 'x': vec2<f32>
            10..24 'vec2f(1, 2, 3)': vec2<f32>
            16..17 '1': integer
            19..20 '2': integer
            22..23 '3': integer
            10..15 'vec2f': no overload of constructor `vec2<f32>` found for arguments of type (integer, integer, integer)
        "#]],
    );
}

#[test]
fn add_refs_and_ptrs() {
    check_infer(
        "
        struct MyData {
            a: u32,
            b: u32,
        }

        @group(0) @binding(9)
        var<storage, read_write> MyBuff: array<MyData>;

        fn MyFn(index: u32) -> u32 {
            let data = &MyBuff[index];

            var t = data.a;
            return t + data.b;
        }

        fn foo() {
            var a_ref = 1;
            var b_ref = 1;

            let a_ptr = &a_ref;
            let b_ptr = &b_ref;

            let test1 = a_ref + b_ref;
            let test2 = a_ptr + b_ptr;
            let test3 = a_ptr + b_ref;
        }
        ",
        expect![[r#"
            65..112 'MyBuff': ref<storage, array<MyData>, read_write>
            50..51 '0': integer
            62..63 '9': integer
            122..127 'index': u32
            151..155 'data': ptr<storage, MyData, read_write>
            158..172 '&MyBuff[index]': ptr<storage, MyData, read_write>
            159..165 'MyBuff': ref<storage, array<MyData>, read_write>
            159..172 'MyBuff[index]': ref<storage, MyData, read_write>
            166..171 'index': u32
            183..184 't': ref<function, u32, read_write>
            187..191 'data': ptr<storage, MyData, read_write>
            187..193 'data.a': ref<storage, u32, read_write>
            206..207 't': ref<function, u32, read_write>
            206..216 't + data.b': u32
            210..214 'data': ptr<storage, MyData, read_write>
            210..216 'data.b': ref<storage, u32, read_write>
            240..245 'a_ref': ref<function, i32, read_write>
            248..249 '1': integer
            259..264 'b_ref': ref<function, i32, read_write>
            267..268 '1': integer
            279..284 'a_ptr': ptr<function, i32, read_write>
            287..293 '&a_ref': ptr<function, i32, read_write>
            288..293 'a_ref': ref<function, i32, read_write>
            303..308 'b_ptr': ptr<function, i32, read_write>
            311..317 '&b_ref': ptr<function, i32, read_write>
            312..317 'b_ref': ref<function, i32, read_write>
            328..333 'test1': i32
            336..341 'a_ref': ref<function, i32, read_write>
            336..349 'a_ref + b_ref': i32
            344..349 'b_ref': ref<function, i32, read_write>
            359..364 'test2': [error]
            367..372 'a_ptr': ptr<function, i32, read_write>
            367..380 'a_ptr + b_ptr': [error]
            375..380 'b_ptr': ptr<function, i32, read_write>
            390..395 'test3': [error]
            398..403 'a_ptr': ptr<function, i32, read_write>
            398..411 'a_ptr + b_ref': [error]
            406..411 'b_ref': ref<function, i32, read_write>
            367..380 'a_ptr + b_ptr': cannot use binary operator `+` with operands `ptr<function, i32, read_write>` and `ptr<function, i32, read_write>`
            398..411 'a_ptr + b_ref': cannot use binary operator `+` with operands `ptr<function, i32, read_write>` and `i32`
        "#]],
    );
}

#[test]
fn unexpected_return_type() {
    check_infer(
        "
        fn foo() {
            return 0;
        }
        ",
        expect![[r#"
            22..23 '0': integer
            22..23 '0': unexpected return value of type `integer` in function with no return type
        "#]],
    );
}

#[test]
fn wrong_return_type() {
    check_infer(
        "
        fn foo() -> bool {
            return 0;
        }
        ",
        expect![[r#"
            30..31 '0': integer
            30..31 '0': expected bool but got integer
        "#]],
    );
}

#[test]
fn shift_operator_inference() {
    check_infer(
        "
        fn bit_repro() {
            let x = 1 << 4;
            let y = 5;
            let z = x & y;
        }
        ",
        expect![[r#"
            25..26 'x': i32
            29..30 '1': integer
            29..35 '1 << 4': integer
            34..35 '4': integer
            45..46 'y': i32
            49..50 '5': integer
            60..61 'z': i32
            64..65 'x': i32
            64..69 'x & y': i32
            68..69 'y': i32
        "#]],
    );
}

#[test]
fn lowering_type_missing_template_arguments() {
    check_infer(
        "
        var x: mat4x4;
        const m: mat4x4 = mat2x2(0, 1, 2, 3);
        ",
        expect![[r#"
            0..14 'x': ref<handle, [error], read>
            7..13 'mat4x4': expected 1 template arguments but got 0
            15..52 'm': [error]
            24..30 'mat4x4': expected 1 template arguments but got 0
            33..51 'mat2x2... 2, 3)': mat2x2<float>
            40..41 '0': integer
            43..44 '1': integer
            46..47 '2': integer
            49..50 '3': integer
        "#]],
    );
}

#[test]
fn lowering_type_missing_expected_type() {
    check_infer(
        "
        var x: modf;
        ",
        expect![[r#"
            0..12 'x': ref<handle, [error], read>
            7..11 'modf': expected type, but got function
        "#]],
    );
}

#[test]
fn to_wgsl_types_builtin_struct() {
    check_infer(
        "
        fn foo() {
            let x = modf(1.0);
            let y = modf(x);
        }
        ",
        expect![[r#"
            19..20 'x': __modf_result_abstract
            23..32 'modf(1.0)': __modf_result_abstract
            28..31 '1.0': float
            42..43 'y': [error]
            46..53 'modf(x)': [error]
            51..52 'x': __modf_result_abstract
            46..53 'modf(x)': `modf` expects a float scalar or vector argument
        "#]],
    );
}

#[test]
fn lower_function_as_template_argument() {
    check_infer(
        "
        fn foo() {
            let y = array<foo, 1>(1.0);
        }
        ",
        expect![[r#"
            19..20 'y': array<[error], 1>
            23..41 'array<...>(1.0)': array<[error], 1>
            37..40 '1.0': float
            29..32 'foo': function call (arguments) is missing
        "#]],
    );
}

#[test]
fn builtin_struct_not_constructible() {
    check_infer(
        "
        fn foo() {
            let y = __modf_result_abstract(1.0, 0.1);
        }
        ",
        expect![[r#"
            19..20 'y': [error]
            23..55 '__modf..., 0.1)': [error]
            46..49 '1.0': float
            51..54 '0.1': float
            23..45 '__modf...stract': `__modf_result_abstract` not found in scope
        "#]],
    );
}

#[test]
fn lower_call_uncallable_diagnostic() {
    check_infer(
        "
        fn foo() {
            let y = rgba16float();
        }
        ",
        expect![[r#"
            19..20 'y': [error]
            23..36 'rgba16float()': [error]
            23..34 'rgba16float': expected function, but got enumerant
        "#]],
    );
}

#[test]
fn not_convertible() {
    check_infer(
        "
        fn foo() {
            let x = 1i * 1.0f;
        }
        ",
        expect![[r#"
            19..20 'x': [error]
            23..25 '1i': i32
            23..32 '1i * 1.0f': [error]
            28..32 '1.0f': f32
            23..32 '1i * 1.0f': cannot use binary operator `*` with operands `i32` and `f32`
        "#]],
    );
}

#[test]
fn sampler_comparison_no_template() {
    check_infer(
        "
        var x: sampler_comparison<wrong>;
        ",
        expect![[r#"
            0..33 'x': ref<handle, sampler_comparison, read>
            26..31 'wrong': `wrong` not found in scope
            26..31 'wrong': unexpected template argument `wrong`
        "#]],
    );
}

#[test]
fn ptr_template() {
    check_infer(
        "
        fn foo1(bar1: ptr<rgba8unorm, i32, read_write>) { }
        fn foo2(bar2: ptr<storage, 123i, read_write>) { }
        fn foo3(bar3: ptr<storage, i32, rgba8unorm>) { }
        fn foo4(bar4: ptr<storage, i32>) { }
        fn foo5(bar5: ptr<f32, i32>) { }
        fn foo6(bar6: ptr<storage, acceleration_structure>) { }
        fn foo7(bar7: ptr<uniform, i32, write>) { }
        fn foo8(bar8: ptr<uniform, i32, 1u>) { }
        ",
        expect![[r#"
            18..28 'rgba8unorm': expected address space but got rgba8unorm
            8..12 'bar1': [error]
            79..83 '123i': expected a storable type but got 123i
            60..64 'bar2': ptr<storage, [error], read_write>
            134..144 'rgba8unorm': expected access mode but got rgba8unorm
            110..114 'bar3': [error]
            159..163 'bar4': ptr<storage, i32, read>
            206..209 'f32': expected address space but got f32
            196..200 'bar5': [error]
            229..233 'bar6': ptr<storage, acceleration_structure, read>
            309..314 'write': expected read but got write
            285..289 'bar7': ptr<uniform, i32, read>
            353..355 '1u': expected access mode but got 1u
            329..333 'bar8': [error]
        "#]],
    );
}

#[test]
fn storage_texture_template() {
    check_infer(
        "
        var tex_storage1: texture_storage_2d<rgba8unorm, read_write>;
        var tex_storage2: texture_storage_2d<i32, read_write>;
        var tex_storage3: texture_storage_2d<rgba8unorm, i32>;
        var tex_storage4: texture_storage_2d;
        var tex_storage5: texture_storage_2d<rgba8unorm>;
        var tex_storage5: texture_storage_2d<read_write>;
        var tex_storage3: texture_storage_2d<rgba8unorm, rgba8unorm>;
        ",
        expect![[r#"
            0..61 'tex_storage1': ref<handle, texture_storage_2d<rgba8unorm,read_write>, read>
            62..116 'tex_storage2': ref<handle, [error], read>
            99..102 'i32': expected texel format but got i32
            117..171 'tex_storage3': ref<handle, [error], read>
            166..169 'i32': expected access mode but got i32
            172..209 'tex_storage4': ref<handle, [error], read>
            190..208 'textur...age_2d': expected 2 template arguments but got 0
            210..259 'tex_storage5': ref<handle, [error], read>
            228..258 'textur...unorm>': expected 2 template arguments but got 1
            260..309 'tex_storage5': ref<handle, [error], read>
            278..308 'textur...write>': expected 2 template arguments but got 1
            297..307 'read_write': expected texel format but got read_write
            310..371 'tex_storage3': ref<handle, [error], read>
            359..369 'rgba8unorm': expected access mode but got rgba8unorm
        "#]],
    );
}

#[test]
fn small_fragment_shader() {
    check_infer(
        "
@fragment
fn main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    var x: f32;
    @if (true)
    {
        var x = 1i;
    }
    return vec4(vec3(x), 1);
}
        ",
        expect![[r#"
            62..63 '0': integer
            37..40 'pos': vec4<f32>
            81..82 'x': ref<function, f32, read_write>
            122..123 'x': ref<function, i32, read_write>
            126..128 '1i': i32
            147..163 'vec4(v...x), 1)': vec4<i32>
            152..159 'vec3(x)': vec3<i32>
            157..158 'x': ref<function, i32, read_write>
            161..162 '1': integer
            147..163 'vec4(v...x), 1)': expected vec4<f32> but got vec4<i32>
        "#]],
    );
}

#[test]
fn override_declaration() {
    check_infer(
        "
        override LEVELS: f32 = 4.0;
        fn foo() -> f32 { return LEVELS; }
        ",
        expect![[r#"
            0..27 'LEVELS': f32
            23..26 '4.0': float
            53..59 'LEVELS': f32
        "#]],
    );
}

#[test]
fn function_call_argument_type_mismatch() {
    check_infer(
        "
fn foo(x: i32, y: u32) {
    foo(y, x);
}
        ",
        expect![[r#"
            7..8 'x': i32
            15..16 'y': u32
            33..34 'y': u32
            36..37 'x': i32
            33..34 'y': expected i32 but got u32
            36..37 'x': expected u32 but got i32
        "#]],
    );
}

#[test]
fn void_function_call_in_expression() {
    check_infer(
        "
fn foo() { }
fn bar() {
    let x = (foo());
    let y = foo() + 3;
}
        ",
        expect![[r#"
            32..33 'x': [error]
            36..43 '(foo())': [error]
            53..54 'y': [error]
            57..62 'foo()': [error]
            57..66 'foo() + 3': [error]
            65..66 '3': integer
            36..43 '(foo())': function returns void
            57..62 'foo()': function returns void
        "#]],
    );
}

#[test]
fn ident_override_inference() {
    check_infer(
        "
override bar: u32;
fn foo() {
    let x = bar;
}
        ",
        expect![[r#"
            0..18 'bar': u32
            38..39 'x': u32
            42..45 'bar': u32
        "#]],
    );
}

#[test]
fn var_cycle() {
    check_infer(
        "
var x = y;
var y = x;
        ",
        expect![[r#"
            0..10 'x': [error]
            0..30: cyclic definition for variable `x`
            8..9 'y': [error]
            11..21 'y': [error]
            0..30: cyclic definition for variable `y`
            19..20 'x': [error]
        "#]],
    );
}

// TODO: https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1395
#[test]
fn struct_cycle() {
    check_infer(
        "
struct Foo { foo: Bar }
struct Bar { foo: Foo }
fn foo() {
    let x = Foo();
}
        ",
        expect![[r#"
            67..68 'x': Foo
            71..76 'Foo()': Foo
            71..76 'Foo()': expected a constructible type but got Foo
        "#]],
    );
}

// TODO https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1389
#[test]
fn function_cycle() {
    check_infer(
        "
fn foo() {
    foo();
}
fn bar() -> u32 {
    return bar();
}
        ",
        expect![[r#"
            53..58 'bar()': u32
        "#]],
    );
}

#[test]
fn alias_cycle() {
    check_infer(
        "
alias Foo = Bar;
alias Bar = Foo;
        ",
        expect![[r#"
            0..16 'Foo': [error]
            0..42: cyclic definition for type alias `Foo`
            17..33 'Bar': [error]
            0..42: cyclic definition for type alias `Bar`
        "#]],
    );
}

#[test]
fn not_a_reference() {
    check_infer(
        "
fn foo() {
    let x = 1;
    x = 2;
    x++;
    x += 1;
}
        ",
        expect![[r#"
            19..20 'x': i32
            23..24 '1': integer
            30..31 'x': i32
            34..35 '2': integer
            41..42 'x': i32
            50..51 'x': i32
            55..56 '1': integer
            30..31 'x': cannot assign to non-reference `i32`
            41..42 'x': cannot assign to non-reference `i32`
            50..51 'x': cannot assign to non-reference `i32`
        "#]],
    );
}

#[test]
fn error_in_template() {
    check_infer(
        "
fn foo() {
    let y = 0;
    let x = sqrt<&y>(y);
}
        ",
        expect![[r#"
            19..20 'y': i32
            23..24 '0': integer
            34..35 'x': [error]
            38..49 'sqrt<&y>(y)': [error]
            47..48 'y': i32
            44..45 'y': cannot use unary operator `&` on type `unknown`
            38..49 'sqrt<&y>(y)': invalid function call signature: `sqrt<[error]>(i32)`
        "#]],
    );
}

#[test]
fn matrix_no_constructor() {
    check_infer(
        "
fn foo() {
    let y = mat2x2f(true);
}
        ",
        expect![[r#"
            19..20 'y': mat2x2<f32>
            23..36 'mat2x2f(true)': mat2x2<f32>
            31..35 'true': bool
            23..30 'mat2x2f': no overload of constructor `mat2x2<f32>` found for arguments of type (bool)
        "#]],
    );
}

#[test]
fn vector_no_constructor() {
    check_infer(
        "
fn foo() {
    let y = vec2(true, true, true);
}
        ",
        expect![[r#"
            19..20 'y': vec2<[error]>
            23..45 'vec2(t... true)': vec2<[error]>
            28..32 'true': bool
            34..38 'true': bool
            40..44 'true': bool
            23..27 'vec2': no overload of function `vec2` found for arguments of type (bool, bool, bool)
        "#]],
    );
}

#[test]
fn array_zero_arguments() {
    check_infer(
        "
fn foo() {
    let y = array();
}
        ",
        expect![[r#"
            19..20 'y': array<[error], 1>
            23..30 'array()': array<[error], 1>
            23..28 'array': no overload of function `array` found that takes no arguments
        "#]],
    );
}

#[test]
fn vector_zero_arguments() {
    check_infer(
        "
fn foo() {
    let y = vec2();
}
        ",
        expect![[r#"
            19..20 'y': vec2<i32>
            23..29 'vec2()': vec2<integer>
        "#]],
    );
}

#[test]
fn matrix_zero_arguments() {
    check_infer(
        "
fn foo() {
    let y = mat2x2();
}
        ",
        expect![[r#"
            19..20 'y': mat2x2<[error]>
            23..31 'mat2x2()': mat2x2<[error]>
            23..29 'mat2x2': no overload of function `mat2x2` found that takes no arguments
        "#]],
    );
}

#[test]
fn matrix_missing_template_no_constructor() {
    check_infer(
        "
fn foo() {
    let y = mat2x2(true);
}
        ",
        expect![[r#"
            19..20 'y': mat2x2<[error]>
            23..35 'mat2x2(true)': mat2x2<[error]>
            30..34 'true': bool
            23..29 'mat2x2': no overload of function `mat2x2` found for arguments of type (bool)
        "#]],
    );
}

#[test]
fn array_templated_not_convertible() {
    check_infer(
        "
fn foo() {
    let y = array<bool, 1>(1);
}
        ",
        expect![[r#"
            19..20 'y': array<bool, 1>
            23..40 'array<... 1>(1)': array<bool, 1>
            38..39 '1': integer
            38..39 '1': expected bool but got integer
        "#]],
    );
}

#[test]
fn array_templated_wrong_number_arguments() {
    check_infer(
        "
fn foo() {
    let y = array<i32, 1>(1, 2);
}
        ",
        expect![[r#"
            19..20 'y': array<i32, 1>
            23..42 'array<...(1, 2)': array<i32, 1>
            37..38 '1': integer
            40..41 '2': integer
            23..36 'array<i32, 1>': expected `1` arguments, but received `2`
        "#]],
    );
}

#[test]
fn array_untemplated_not_convertible() {
    check_infer(
        "
fn foo() {
    let y = array(bool, 1);
}
        ",
        expect![[r#"
            19..20 'y': array<[error], 2>
            23..37 'array(bool, 1)': array<[error], 2>
            29..33 'bool': [error]
            35..36 '1': integer
            29..33 'bool': expected variable, but got type
        "#]],
    );
}

#[test]
fn array_untemplated_wrong_number_arguments() {
    check_infer(
        "
fn foo() {
    let y = array(1, 2);
}
        ",
        expect![[r#"
            19..20 'y': array<i32, 2>
            23..34 'array(1, 2)': array<integer, 2>
            29..30 '1': integer
            32..33 '2': integer
        "#]],
    );
}

#[test]
fn atomic_assignment() {
    check_infer(
        "
struct Foo {
    y: atomic<u32>,
}
var<storage, read_write> x: array<Foo>;
fn foo() {
    x[0].y = 0u;
}
        ",
        expect![[r#"
            35..74 'x': ref<storage, array<Foo>, read_write>
            90..91 'x': ref<storage, array<Foo>, read_write>
            90..94 'x[0]': ref<storage, Foo, read_write>
            90..96 'x[0].y': ref<storage, atomic<u32>, read_write>
            92..93 '0': integer
            99..101 '0u': u32
            99..101 '0u': expected atomic<u32> but got u32
        "#]],
    );
}

#[test]
fn atomic_assignment2() {
    check_infer(
        "
@fragment
fn shade_it() -> @location(0) vec4<f32> {
  _ = &buf;
  atomicStore(&buf.counter, 1u);
  return vec4<f32>();
}

struct BufferContents {
    counter: atomic<u32>,
    data: array<vec4<f32>>
}

@group(0) @binding(0) var<storage, read_write> buf: BufferContents;

        ",
        expect![[r#"
            37..38 '0': integer
            58..62 '&buf': ptr<storage, BufferContents, read_write>
            59..62 'buf': ref<storage, BufferContents, read_write>
            78..90 '&buf.counter': ptr<storage, atomic<u32>, read_write>
            79..82 'buf': ref<storage, BufferContents, read_write>
            79..90 'buf.counter': ref<storage, atomic<u32>, read_write>
            92..94 '1u': u32
            106..117 'vec4<f32>()': vec4<f32>
            224..269 'buf': ref<storage, BufferContents, read_write>
            209..210 '0': integer
            221..222 '0': integer
        "#]],
    );
}

#[test]
fn array_i32_template_parameter() {
    check_infer(
        "
fn foo() {
    let x = array<f32, 1i>(1);
}


        ",
        expect![[r#"
            19..20 'x': array<f32, 1>
            23..40 'array<...1i>(1)': array<f32, 1>
            38..39 '1': integer
        "#]],
    );
}

#[test]
fn array_u32_template_parameter() {
    check_infer(
        "
fn foo() {
    let x = array<f32, 1u>(1);
}


        ",
        expect![[r#"
            19..20 'x': array<f32, 1>
            23..40 'array<...1u>(1)': array<f32, 1>
            38..39 '1': integer
        "#]],
    );
}

#[test]
fn array_missing_template() {
    check_infer(
        "
fn foo() {
    let x = array<1, 1>(1);
}
        ",
        expect![[r#"
            19..20 'x': array<[error], 1>
            23..37 'array<1, 1>(1)': array<[error], 1>
            35..36 '1': integer
            29..30 '1': expected a type but got 1
        "#]],
    );
}

#[test]
fn array_template_second_not_instance() {
    check_infer(
        "
fn foo() {
    let x = array<1, f32>(1);
}
        ",
        expect![[r#"
            19..20 'x': array<[error]>
            23..39 'array<...32>(1)': array<[error]>
            37..38 '1': integer
            29..30 '1': expected a type but got 1
            32..35 'f32': expected integer but got f32
        "#]],
    );
}

// TODO: without the enable extension, this should have an error
// https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1461
#[test]
fn acceleration_structure() {
    check_infer(
        "
//enable wgpu_ray_query_vertex_return;
var x: acceleration_structure;
var x: acceleration_structure<vertex_return>;
        ",
        expect![[r#"
            39..69 'x': ref<handle, acceleration_structure, read>
            70..115 'x': ref<handle, acceleration_structure<vertex_return>, read>
        "#]],
    );
}

#[test]
fn acceleration_structure_bad_template() {
    check_infer(
        "
//enable wgpu_ray_query_vertex_return;
var x: acceleration_structure<f32>;
var y: acceleration_structure<r64uint>;
var y: acceleration_structure<0>;
        ",
        expect![[r#"
            39..74 'x': ref<handle, acceleration_structure<>, read>
            69..72 'f32': expected acceleration structure tag but got f32
            75..114 'y': ref<handle, acceleration_structure<>, read>
            105..112 'r64uint': expected acceleration structure tag but got r64uint
            115..148 'y': ref<handle, acceleration_structure<>, read>
            145..146 '0': expected acceleration structure tag but got 0
        "#]],
    );
}

#[test]
fn builtin_struct_zero_value() {
    check_infer(
        "
fn foo() {
    let r_d = RayDesc();
}
        ",
        expect![[r#"
            19..22 'r_d': RayDesc
            25..34 'RayDesc()': RayDesc
        "#]],
    );
}

#[test]
fn builtin_struct_arguments_len() {
    check_infer(
        "
fn foo() {
    let r_d = RayDesc(0);
}
        ",
        expect![[r#"
            19..22 'r_d': [error]
            25..35 'RayDesc(0)': [error]
            33..34 '0': integer
            25..32 'RayDesc': expected `6` arguments, but received `1`
        "#]],
    );
}

#[test]
fn builtin_struct_arguments_mismatch() {
    check_infer(
        "
fn foo() {
    let r_d = RayDesc(0i, 0, 0, 0, vec3f(), vec3f());
}
        ",
        expect![[r#"
            19..22 'r_d': [error]
            25..63 'RayDes...c3f())': [error]
            33..35 '0i': i32
            37..38 '0': integer
            40..41 '0': integer
            43..44 '0': integer
            46..53 'vec3f()': vec3<f32>
            55..62 'vec3f()': vec3<f32>
            33..35 '0i': expected u32 but got i32
        "#]],
    );
}

#[test]
fn builtin_struct_arguments_error() {
    check_infer(
        "
fn foo() {
    let r_d = RayDesc(NONE, 0, 0, 0, vec3f(), vec3f());
}
        ",
        expect![[r#"
            19..22 'r_d': RayDesc
            25..65 'RayDes...c3f())': RayDesc
            33..37 'NONE': [error]
            39..40 '0': integer
            42..43 '0': integer
            45..46 '0': integer
            48..55 'vec3f()': vec3<f32>
            57..64 'vec3f()': vec3<f32>
            33..37 'NONE': `NONE` not found in scope
        "#]],
    );
}

#[test]
fn unresolved_builtin_type_generator() {
    check_infer(
        "
fn foo() {
    let t = texture_multisampled_2d_array();
}
        ",
        expect![[r#"
            19..20 't': [error]
            23..54 'textur...rray()': [error]
            23..52 'textur..._array': builtin type `texture_multisampled_2d_array` not yet supported in wgsl-analyzer
        "#]],
    );
}

#[test]
fn abstract_constant() {
    check_infer(
        "
const NONE = 0x0;
        ",
        expect![[r#"
            0..17 'NONE': integer
            13..16 '0x0': integer
        "#]],
    );
}

#[test]
fn assignment_not_writable() {
    check_infer(
        "
@group(0) @binding(0) var<storage> x: vec2u;

fn foo() {
    x = vec2u();
}
",
        expect![[r#"
            22..44 'x': ref<storage, vec2<u32>, read>
            7..8 '0': integer
            19..20 '0': integer
            61..62 'x': ref<storage, vec2<u32>, read>
            65..72 'vec2u()': vec2<u32>
            61..62 'x': cannot assign to value with `read` access mode
        "#]],
    );
}

#[test]
fn switch_inference() {
    check_infer(
        "
fn foo() {
    switch 0 {
        case 0u: { }
        case 0: { }
        case 0i: { }
        default: { }
    }

    switch 0i {
        case 0u: { }
        case 0: { }
        case 0i: { }
        default: { }
    }

    switch 0u {
        case 0u: { }
        case 0: { }
        case 0i: { }
        default: { }
    }

    switch true {
        case true: { }
        case false: { }
        default: { }
    }
}
",
        expect![[r#"
            22..23 '0': integer
            39..41 '0u': u32
            60..61 '0': integer
            80..82 '0i': i32
            127..129 '0i': i32
            145..147 '0u': u32
            166..167 '0': integer
            186..188 '0i': i32
            233..235 '0u': u32
            251..253 '0u': u32
            272..273 '0': integer
            292..294 '0i': i32
            339..343 'true': bool
            359..363 'true': bool
            382..387 'false': bool
            39..41 '0u': expected i32 but got u32
            145..147 '0u': expected i32 but got u32
            292..294 '0i': expected u32 but got i32
            339..343 'true': expected i32 or u32 but got bool
            359..363 'true': expected i32 or u32 but got bool
            382..387 'false': expected i32 or u32 but got bool
        "#]],
    );
}

#[test]
fn cannot_take_address_of_vector_component() {
    check_infer(
        "
var<private> foo: array<f32,3>;
var<private> bar: vec3f;
fn foo1() {
    let a = &foo[2];
    let b = &bar[2];
}
",
        expect![[r#"
            0..31 'foo': ref<private, array<f32, 3>, read_write>
            32..56 'bar': ref<private, vec3<f32>, read_write>
            77..78 'a': ptr<private, f32, read_write>
            81..88 '&foo[2]': ptr<private, f32, read_write>
            82..85 'foo': ref<private, array<f32, 3>, read_write>
            82..88 'foo[2]': ref<private, f32, read_write>
            86..87 '2': integer
            98..99 'b': [error]
            102..109 '&bar[2]': [error]
            103..106 'bar': ref<private, vec3<f32>, read_write>
            103..109 'bar[2]': ref<private, f32, read_write>
            107..108 '2': integer
            102..109 '&bar[2]': cannot take the address of a vector component
        "#]],
    );
}

#[test]
fn address_of_swizzle() {
    check_infer(
        "
var<private> bar: vec3f;
fn foo1() {
    let b = &bar.xy;
}
",
        expect![[r#"
            0..24 'bar': ref<private, vec3<f32>, read_write>
            45..46 'b': [error]
            49..56 '&bar.xy': [error]
            50..53 'bar': ref<private, vec3<f32>, read_write>
            50..56 'bar.xy': swizzle<private, f32, 3, 2>
            49..56 '&bar.xy': cannot use unary operator `&` on type `vec2<f32>`
        "#]],
    );
}

#[test]
fn address_of_struct_field() {
    check_infer(
        "
struct Foo { x: u32 }
var<private> bar: Foo;
fn foo1() {
    let b = &bar.x;
}
",
        expect![[r#"
            22..44 'bar': ref<private, Foo, read_write>
            65..66 'b': ptr<private, u32, read_write>
            69..75 '&bar.x': ptr<private, u32, read_write>
            70..73 'bar': ref<private, Foo, read_write>
            70..75 'bar.x': ref<private, u32, read_write>
        "#]],
    );
}

#[test]
fn matrix_vector_pointers() {
    check_infer(
        "fn foo() {
            var v: vec2<f32>;
            let p = &v[0];
        }",
        expect![[r#"
            27..28 'v': ref<function, vec2<f32>, read_write>
            57..58 'p': [error]
            61..66 '&v[0]': [error]
            62..63 'v': ref<function, vec2<f32>, read_write>
            62..66 'v[0]': ref<function, f32, read_write>
            64..65 '0': integer
            61..66 '&v[0]': cannot take the address of a vector component
        "#]],
    );

    check_infer(
        "fn foo() {
            var v: vec2<f32>;
            let p = &v.x;
        }",
        expect![[r#"
            27..28 'v': ref<function, vec2<f32>, read_write>
            57..58 'p': [error]
            61..65 '&v.x': [error]
            62..63 'v': ref<function, vec2<f32>, read_write>
            62..65 'v.x': ref<function, f32, read_write>
            61..65 '&v.x': cannot take the address of a vector component
        "#]],
    );

    check_infer(
        "fn foo() {
            var m: mat2x2<f32>;
            let p = &m[0][0];
        }",
        expect![[r#"
            27..28 'm': ref<function, mat2x2<f32>, read_write>
            59..60 'p': [error]
            63..71 '&m[0][0]': [error]
            64..65 'm': ref<function, mat2x2<f32>, read_write>
            64..68 'm[0]': ref<function, vec2<f32>, read_write>
            64..71 'm[0][0]': ref<function, f32, read_write>
            66..67 '0': integer
            69..70 '0': integer
            63..71 '&m[0][0]': cannot take the address of a vector component
        "#]],
    );
}

#[test]
fn infer_literals_64() {
    check_infer(
        "
enable wgpu_f64, wgpu_int64;
const a: f64 = 3.0lf;
const b: u64 = 4lu;
const c: i64 = 4li;
",
        expect![[r#"
            29..50 'a': f64
            44..49 '3.0lf': f64
            51..70 'b': u64
            66..69 '4lu': u64
            71..90 'c': i64
            86..89 '4li': i64
        "#]],
    );
}

// TODO: validate function restrictions
// https://www.w3.org/TR/WGSL/#function-restriction
#[test]
fn bad_function_signature() {
    check_infer(
        "
        fn test(arr: array<i32>) -> array<i32> {
            return arr;
        }
        ",
        expect![[r#"
            8..11 'arr': array<i32>
            52..55 'arr': array<i32>
        "#]],
    );
}
