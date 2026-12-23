#![expect(clippy::too_many_lines, reason = "snapshot test data")]

use expect_test::expect;

use crate::tests::check_infer;

#[test]
fn all() {
    check_infer(
        "
fn foo() {
    let vec = all(vec2<bool>());
    let one = all(bool());
}
",
        expect![[r#"
            19..22 'vec': bool
            25..42 'all(ve...ol>())': bool
            29..41 'vec2<bool>()': vec2<bool>
            52..55 'one': bool
            58..69 'all(bool())': bool
            62..68 'bool()': bool
        "#]],
    );
}

#[test]
fn any() {
    check_infer(
        "
fn foo() {
    let vec = any(vec2<bool>());
    let one = any(bool());
}
",
        expect![[r#"
            19..22 'vec': bool
            25..42 'any(ve...ol>())': bool
            29..41 'vec2<bool>()': vec2<bool>
            52..55 'one': bool
            58..69 'any(bool())': bool
            62..68 'bool()': bool
        "#]],
    );
}

#[test]
fn select() {
    check_infer(
        "
enable f16, wgpu_int64;
fn foo() {
    let _bool = select(bool(), bool(), bool());
    let _AbstractInt = select(1, 1, bool());
    let _AbstractFloat = select(1.0, 1.0, bool());
    let _i32 = select(i32(), i32(), bool());
    let _u32 = select(u32(), u32(), bool());
    let _f32 = select(f32(), f32(), bool());
    let _f16 = select(f16(), f16(), bool());
    let _i64 = select(i64(), i64(), bool());
    let _u64 = select(u64(), u64(), bool());
    let _bool_vec = select(vec2<bool>(), vec2<bool>(), bool());
    let _AbstractInt_vec = select(vec2(1), vec2(1), bool());
    let _AbstractFloat_vec = select(vec2(1.0), vec2(1.0), bool());
    let _i32_vec = select(vec2<i32>(), vec2<i32>(), bool());
    let _u32_vec = select(vec2<u32>(), vec2<u32>(), bool());
    let _f32_vec = select(vec2<f32>(), vec2<f32>(), bool());
    let _f16_vec = select(vec2<f16>(), vec2<f16>(), bool());
    let _i64_vec = select(vec2<i64>(), vec2<i64>(), bool());
    let _u64_vec = select(vec2<u64>(), vec2<u64>(), bool());
}
",
        expect![[r#"
            43..48 '_bool': bool
            51..81 'select...ool())': bool
            58..64 'bool()': bool
            66..72 'bool()': bool
            74..80 'bool()': bool
            91..103 '_AbstractInt': i32
            106..126 'select...ool())': integer
            113..114 '1': integer
            116..117 '1': integer
            119..125 'bool()': bool
            136..150 '_AbstractFloat': f32
            153..177 'select...ool())': float
            160..163 '1.0': float
            165..168 '1.0': float
            170..176 'bool()': bool
            187..191 '_i32': i32
            194..222 'select...ool())': i32
            201..206 'i32()': i32
            208..213 'i32()': i32
            215..221 'bool()': bool
            232..236 '_u32': u32
            239..267 'select...ool())': u32
            246..251 'u32()': u32
            253..258 'u32()': u32
            260..266 'bool()': bool
            277..281 '_f32': f32
            284..312 'select...ool())': f32
            291..296 'f32()': f32
            298..303 'f32()': f32
            305..311 'bool()': bool
            322..326 '_f16': f16
            329..357 'select...ool())': f16
            336..341 'f16()': f16
            343..348 'f16()': f16
            350..356 'bool()': bool
            367..371 '_i64': i64
            374..402 'select...ool())': i64
            381..386 'i64()': i64
            388..393 'i64()': i64
            395..401 'bool()': bool
            412..416 '_u64': u64
            419..447 'select...ool())': u64
            426..431 'u64()': u64
            433..438 'u64()': u64
            440..446 'bool()': bool
            457..466 '_bool_vec': vec2<bool>
            469..511 'select...ool())': vec2<bool>
            476..488 'vec2<bool>()': vec2<bool>
            490..502 'vec2<bool>()': vec2<bool>
            504..510 'bool()': bool
            521..537 '_Abstr...nt_vec': vec2<i32>
            540..572 'select...ool())': vec2<integer>
            547..554 'vec2(1)': vec2<integer>
            552..553 '1': integer
            556..563 'vec2(1)': vec2<integer>
            561..562 '1': integer
            565..571 'bool()': bool
            582..600 '_Abstr...at_vec': vec2<f32>
            603..639 'select...ool())': vec2<float>
            610..619 'vec2(1.0)': vec2<float>
            615..618 '1.0': float
            621..630 'vec2(1.0)': vec2<float>
            626..629 '1.0': float
            632..638 'bool()': bool
            649..657 '_i32_vec': vec2<i32>
            660..700 'select...ool())': vec2<i32>
            667..678 'vec2<i32>()': vec2<i32>
            680..691 'vec2<i32>()': vec2<i32>
            693..699 'bool()': bool
            710..718 '_u32_vec': vec2<u32>
            721..761 'select...ool())': vec2<u32>
            728..739 'vec2<u32>()': vec2<u32>
            741..752 'vec2<u32>()': vec2<u32>
            754..760 'bool()': bool
            771..779 '_f32_vec': vec2<f32>
            782..822 'select...ool())': vec2<f32>
            789..800 'vec2<f32>()': vec2<f32>
            802..813 'vec2<f32>()': vec2<f32>
            815..821 'bool()': bool
            832..840 '_f16_vec': vec2<f16>
            843..883 'select...ool())': vec2<f16>
            850..861 'vec2<f16>()': vec2<f16>
            863..874 'vec2<f16>()': vec2<f16>
            876..882 'bool()': bool
            893..901 '_i64_vec': vec2<i64>
            904..944 'select...ool())': vec2<i64>
            911..922 'vec2<i64>()': vec2<i64>
            924..935 'vec2<i64>()': vec2<i64>
            937..943 'bool()': bool
            954..962 '_u64_vec': vec2<u64>
            965..1005 'select...ool())': vec2<u64>
            972..983 'vec2<u64>()': vec2<u64>
            985..996 'vec2<u64>()': vec2<u64>
            998..1004 'bool()': bool
        "#]],
    );
}
