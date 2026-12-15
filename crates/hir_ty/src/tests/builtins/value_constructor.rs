#![expect(clippy::too_many_lines, reason = "snapshot test data")]

use expect_test::expect;
use syntax::Capabilities;

use crate::tests::{check_infer, check_infer_with_capabilities};

#[test]
fn array() {
    check_infer(
        "
fn foo() {
    array<i32, 1>(1);
    array(1);
}
",
        expect![[r#"
            15..31 'array<... 1>(1)': array<i32, 1>
            29..30 '1': integer
            37..45 'array(1)': array<integer, 1>
            43..44 '1': integer
        "#]],
    );
}

#[test]
fn bool() {
    check_infer(
        "
fn foo() {
    bool(1);
}
",
        expect![[r#"
            15..22 'bool(1)': bool
            20..21 '1': integer
        "#]],
    );
}

#[test]
fn f16() {
    check_infer(
        "
enable f16;
fn foo() {
    f16(1);
}
",
        expect![[r#"
            27..33 'f16(1)': f16
            31..32 '1': integer
        "#]],
    );
}

#[test]
fn f32() {
    check_infer(
        "
fn foo() {
    f32(1);
}
",
        expect![[r#"
            15..21 'f32(1)': f32
            19..20 '1': integer
        "#]],
    );
}

#[test]
fn i32() {
    check_infer(
        "
fn foo() {
    i32(1);
}
",
        expect![[r#"
            15..21 'i32(1)': i32
            19..20 '1': integer
        "#]],
    );
}

#[test]
fn u64() {
    check_infer_with_capabilities(
        Capabilities {
            shader_int64: true,
            ..Default::default()
        },
        "
fn foo() {
    u64(1);
}
",
        expect![[r#"
            15..21 'u64(1)': u64
            19..20 '1': integer
        "#]],
    );
}

#[test]
fn i64() {
    check_infer_with_capabilities(
        Capabilities {
            shader_int64: true,
            ..Default::default()
        },
        "
fn foo() {
    i64(1);
}
",
        expect![[r#"
            15..21 'i64(1)': i64
            19..20 '1': integer
        "#]],
    );
}

#[test]
fn mat2x2() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs = mat2x2(1, 2, 3, 4);
    let f16_f16_f16_f16 = mat2x2(1h, 2h, 3h, 4h);
    let f32_f32_f32_f32 = mat2x2(1f, 2f, 3f, 4f);
    let __f16__f16_f16_f16_f16 = mat2x2<f16>(1h, 2h, 3h, 4h);
    let __f32__f32_f32_f32_f32 = mat2x2<f32>(1f, 2f, 3f, 4f);

    let vec2_vec2 = mat2x2(vec2(1, 2), vec2(3, 4));
    let vec2h_vec2h = mat2x2(vec2h(1h, 2h), vec2h(3, 4));
    let vec2f_vec2f = mat2x2(vec2(1f, 2f), vec2f(3, 4));
    let __f16__vec2h_vec2h = mat2x2<f16>(vec2h(1, 2), vec2h(3, 4));
    let __f32__vec2f_vec2f = mat2x2<f32>(vec2f(1, 2), vec2f(3, 4));

    let __f16__mat2x2 = mat2x2<f16>(abs_abs_abs_abs);
    let __f16__mat2x2h = mat2x2<f16>(f16_f16_f16_f16);
    let __f16__mat2x2f = mat2x2<f16>(f32_f32_f32_f32);
    let __f32__mat2x2 = mat2x2<f32>(abs_abs_abs_abs);
    let __f32__mat2x2h = mat2x2<f32>(f16_f16_f16_f16);
    let __f32__mat2x2f = mat2x2<f32>(f32_f32_f32_f32);
    let mat2x2_identity = mat2x2(abs_abs_abs_abs);
    let mat2x2h_identity = mat2x2(f16_f16_f16_f16);
    let mat2x2f_identity = mat2x2(f32_f32_f32_f32);
}
",
        expect![[r#"
            31..46 'abs_abs_abs_abs': mat2x2<f32>
            49..67 'mat2x2... 3, 4)': mat2x2<float>
            56..57 '1': integer
            59..60 '2': integer
            62..63 '3': integer
            65..66 '4': integer
            77..92 'f16_f16_f16_f16': mat2x2<f16>
            95..117 'mat2x2...h, 4h)': mat2x2<f16>
            102..104 '1h': f16
            106..108 '2h': f16
            110..112 '3h': f16
            114..116 '4h': f16
            127..142 'f32_f32_f32_f32': mat2x2<f32>
            145..167 'mat2x2...f, 4f)': mat2x2<f32>
            152..154 '1f': f32
            156..158 '2f': f32
            160..162 '3f': f32
            164..166 '4f': f32
            177..199 '__f16_...16_f16': mat2x2<f16>
            202..229 'mat2x2...h, 4h)': mat2x2<f16>
            214..216 '1h': f16
            218..220 '2h': f16
            222..224 '3h': f16
            226..228 '4h': f16
            239..261 '__f32_...32_f32': mat2x2<f32>
            264..291 'mat2x2...f, 4f)': mat2x2<f32>
            276..278 '1f': f32
            280..282 '2f': f32
            284..286 '3f': f32
            288..290 '4f': f32
            302..311 'vec2_vec2': mat2x2<f32>
            314..344 'mat2x2...3, 4))': mat2x2<float>
            321..331 'vec2(1, 2)': vec2<integer>
            326..327 '1': integer
            329..330 '2': integer
            333..343 'vec2(3, 4)': vec2<integer>
            338..339 '3': integer
            341..342 '4': integer
            354..365 'vec2h_vec2h': mat2x2<f16>
            368..402 'mat2x2...3, 4))': mat2x2<f16>
            375..388 'vec2h(1h, 2h)': vec2<f16>
            381..383 '1h': f16
            385..387 '2h': f16
            390..401 'vec2h(3, 4)': vec2<f16>
            396..397 '3': integer
            399..400 '4': integer
            412..423 'vec2f_vec2f': mat2x2<f32>
            426..459 'mat2x2...3, 4))': mat2x2<f32>
            433..445 'vec2(1f, 2f)': vec2<f32>
            438..440 '1f': f32
            442..444 '2f': f32
            447..458 'vec2f(3, 4)': vec2<f32>
            453..454 '3': integer
            456..457 '4': integer
            469..487 '__f16_..._vec2h': mat2x2<f16>
            490..527 'mat2x2...3, 4))': mat2x2<f16>
            502..513 'vec2h(1, 2)': vec2<f16>
            508..509 '1': integer
            511..512 '2': integer
            515..526 'vec2h(3, 4)': vec2<f16>
            521..522 '3': integer
            524..525 '4': integer
            537..555 '__f32_..._vec2f': mat2x2<f32>
            558..595 'mat2x2...3, 4))': mat2x2<f32>
            570..581 'vec2f(1, 2)': vec2<f32>
            576..577 '1': integer
            579..580 '2': integer
            583..594 'vec2f(3, 4)': vec2<f32>
            589..590 '3': integer
            592..593 '4': integer
            606..619 '__f16__mat2x2': mat2x2<f16>
            622..650 'mat2x2...s_abs)': mat2x2<f16>
            634..649 'abs_abs_abs_abs': mat2x2<f32>
            660..674 '__f16__mat2x2h': mat2x2<f16>
            677..705 'mat2x2...6_f16)': mat2x2<f16>
            689..704 'f16_f16_f16_f16': mat2x2<f16>
            715..729 '__f16__mat2x2f': mat2x2<f16>
            732..760 'mat2x2...2_f32)': mat2x2<f16>
            744..759 'f32_f32_f32_f32': mat2x2<f32>
            770..783 '__f32__mat2x2': mat2x2<f32>
            786..814 'mat2x2...s_abs)': mat2x2<f32>
            798..813 'abs_abs_abs_abs': mat2x2<f32>
            824..838 '__f32__mat2x2h': mat2x2<f32>
            841..869 'mat2x2...6_f16)': mat2x2<f32>
            853..868 'f16_f16_f16_f16': mat2x2<f16>
            879..893 '__f32__mat2x2f': mat2x2<f32>
            896..924 'mat2x2...2_f32)': mat2x2<f32>
            908..923 'f32_f32_f32_f32': mat2x2<f32>
            934..949 'mat2x2_identity': mat2x2<f32>
            952..975 'mat2x2...s_abs)': mat2x2<f32>
            959..974 'abs_abs_abs_abs': mat2x2<f32>
            985..1001 'mat2x2...entity': mat2x2<f16>
            1004..1027 'mat2x2...6_f16)': mat2x2<f16>
            1011..1026 'f16_f16_f16_f16': mat2x2<f16>
            1037..1053 'mat2x2...entity': mat2x2<f32>
            1056..1079 'mat2x2...2_f32)': mat2x2<f32>
            1063..1078 'f32_f32_f32_f32': mat2x2<f32>
        "#]],
    );
}
#[test]
fn mat2x3() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs = mat2x3(1, 2, 3, 4, 5, 6);
    let f16_f16_f16_f16_f16_f16 = mat2x3(1h, 2h, 3h, 4h, 5h, 6h);
    let f32_f32_f32_f32_f32_f32 = mat2x3(1f, 2f, 3f, 4f, 5f, 6f);
    let __f16__f16_f16_f16_f16_f16_f16 = mat2x3<f16>(1h, 2h, 3h, 4h, 5h, 6h);
    let __f32__f32_f32_f32_f32_f32_f32 = mat2x3<f32>(1f, 2f, 3f, 4f, 5f, 6f);

    let vec3_vec3 = mat2x3(vec3(1, 2, 3), vec3(4, 5, 6));
    let vec3h_vec3h = mat2x3(vec3h(1h, 2h, 3h), vec3h(4, 5, 6));
    let vec3f_vec3f = mat2x3(vec3(1f, 2f, 3f), vec3f(4, 5, 6));
    let __f16__vec3h_vec3h = mat2x3<f16>(vec3h(1, 2, 3), vec3h(4, 5, 6));
    let __f32__vec3f_vec3f = mat2x3<f32>(vec3f(1, 2, 3), vec3f(4, 5, 6));

    let __f16__mat2x3 = mat2x3<f16>(abs_abs_abs_abs_abs_abs);
    let __f16__mat2x3h = mat2x3<f16>(f16_f16_f16_f16_f16_f16);
    let __f16__mat2x3f = mat2x3<f16>(f32_f32_f32_f32_f32_f32);
    let __f32__mat2x3 = mat2x3<f32>(abs_abs_abs_abs_abs_abs);
    let __f32__mat2x3h = mat2x3<f32>(f16_f16_f16_f16_f16_f16);
    let __f32__mat2x3f = mat2x3<f32>(f32_f32_f32_f32_f32_f32);
    let mat2x3_identity = mat2x3(abs_abs_abs_abs_abs_abs);
    let mat2x3h_identity = mat2x3(f16_f16_f16_f16_f16_f16);
    let mat2x3f_identity = mat2x3(f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..54 'abs_ab...bs_abs': mat2x3<f32>
            57..81 'mat2x3... 5, 6)': mat2x3<float>
            64..65 '1': integer
            67..68 '2': integer
            70..71 '3': integer
            73..74 '4': integer
            76..77 '5': integer
            79..80 '6': integer
            91..114 'f16_f1...16_f16': mat2x3<f16>
            117..147 'mat2x3...h, 6h)': mat2x3<f16>
            124..126 '1h': f16
            128..130 '2h': f16
            132..134 '3h': f16
            136..138 '4h': f16
            140..142 '5h': f16
            144..146 '6h': f16
            157..180 'f32_f3...32_f32': mat2x3<f32>
            183..213 'mat2x3...f, 6f)': mat2x3<f32>
            190..192 '1f': f32
            194..196 '2f': f32
            198..200 '3f': f32
            202..204 '4f': f32
            206..208 '5f': f32
            210..212 '6f': f32
            223..253 '__f16_...16_f16': mat2x3<f16>
            256..291 'mat2x3...h, 6h)': mat2x3<f16>
            268..270 '1h': f16
            272..274 '2h': f16
            276..278 '3h': f16
            280..282 '4h': f16
            284..286 '5h': f16
            288..290 '6h': f16
            301..331 '__f32_...32_f32': mat2x3<f32>
            334..369 'mat2x3...f, 6f)': mat2x3<f32>
            346..348 '1f': f32
            350..352 '2f': f32
            354..356 '3f': f32
            358..360 '4f': f32
            362..364 '5f': f32
            366..368 '6f': f32
            380..389 'vec3_vec3': mat2x3<f32>
            392..428 'mat2x3...5, 6))': mat2x3<float>
            399..412 'vec3(1, 2, 3)': vec3<integer>
            404..405 '1': integer
            407..408 '2': integer
            410..411 '3': integer
            414..427 'vec3(4, 5, 6)': vec3<integer>
            419..420 '4': integer
            422..423 '5': integer
            425..426 '6': integer
            438..449 'vec3h_vec3h': mat2x3<f16>
            452..493 'mat2x3...5, 6))': mat2x3<f16>
            459..476 'vec3h(...h, 3h)': vec3<f16>
            465..467 '1h': f16
            469..471 '2h': f16
            473..475 '3h': f16
            478..492 'vec3h(4, 5, 6)': vec3<f16>
            484..485 '4': integer
            487..488 '5': integer
            490..491 '6': integer
            503..514 'vec3f_vec3f': mat2x3<f32>
            517..557 'mat2x3...5, 6))': mat2x3<f32>
            524..540 'vec3(1...f, 3f)': vec3<f32>
            529..531 '1f': f32
            533..535 '2f': f32
            537..539 '3f': f32
            542..556 'vec3f(4, 5, 6)': vec3<f32>
            548..549 '4': integer
            551..552 '5': integer
            554..555 '6': integer
            567..585 '__f16_..._vec3h': mat2x3<f16>
            588..631 'mat2x3...5, 6))': mat2x3<f16>
            600..614 'vec3h(1, 2, 3)': vec3<f16>
            606..607 '1': integer
            609..610 '2': integer
            612..613 '3': integer
            616..630 'vec3h(4, 5, 6)': vec3<f16>
            622..623 '4': integer
            625..626 '5': integer
            628..629 '6': integer
            641..659 '__f32_..._vec3f': mat2x3<f32>
            662..705 'mat2x3...5, 6))': mat2x3<f32>
            674..688 'vec3f(1, 2, 3)': vec3<f32>
            680..681 '1': integer
            683..684 '2': integer
            686..687 '3': integer
            690..704 'vec3f(4, 5, 6)': vec3<f32>
            696..697 '4': integer
            699..700 '5': integer
            702..703 '6': integer
            716..729 '__f16__mat2x3': mat2x3<f16>
            732..768 'mat2x3...s_abs)': mat2x3<f16>
            744..767 'abs_ab...bs_abs': mat2x3<f32>
            778..792 '__f16__mat2x3h': mat2x3<f16>
            795..831 'mat2x3...6_f16)': mat2x3<f16>
            807..830 'f16_f1...16_f16': mat2x3<f16>
            841..855 '__f16__mat2x3f': mat2x3<f16>
            858..894 'mat2x3...2_f32)': mat2x3<f16>
            870..893 'f32_f3...32_f32': mat2x3<f32>
            904..917 '__f32__mat2x3': mat2x3<f32>
            920..956 'mat2x3...s_abs)': mat2x3<f32>
            932..955 'abs_ab...bs_abs': mat2x3<f32>
            966..980 '__f32__mat2x3h': mat2x3<f32>
            983..1019 'mat2x3...6_f16)': mat2x3<f32>
            995..1018 'f16_f1...16_f16': mat2x3<f16>
            1029..1043 '__f32__mat2x3f': mat2x3<f32>
            1046..1082 'mat2x3...2_f32)': mat2x3<f32>
            1058..1081 'f32_f3...32_f32': mat2x3<f32>
            1092..1107 'mat2x3_identity': mat2x3<f32>
            1110..1141 'mat2x3...s_abs)': mat2x3<f32>
            1117..1140 'abs_ab...bs_abs': mat2x3<f32>
            1151..1167 'mat2x3...entity': mat2x3<f16>
            1170..1201 'mat2x3...6_f16)': mat2x3<f16>
            1177..1200 'f16_f1...16_f16': mat2x3<f16>
            1211..1227 'mat2x3...entity': mat2x3<f32>
            1230..1261 'mat2x3...2_f32)': mat2x3<f32>
            1237..1260 'f32_f3...32_f32': mat2x3<f32>
        "#]],
    );
}

#[test]
fn mat2x4() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs = mat2x4(1, 2, 3, 4, 5, 6, 7, 8);
    let f16_f16_f16_f16_f16_f16_f16_f16 = mat2x4(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h);
    let f32_f32_f32_f32_f32_f32_f32_f32 = mat2x4(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16 = mat2x4<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32 = mat2x4<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f);

    let vec4_vec4 = mat2x4(vec4(1, 2, 3, 4), vec4(5, 6, 7, 8));
    let vec4h_vec4h = mat2x4(vec4h(1h, 2h, 3h, 4h), vec4h(5, 6, 7, 8));
    let vec4f_vec4f = mat2x4(vec4(1f, 2f, 3f, 4f), vec4f(5, 6, 7, 8));
    let __f16__vec4h_vec4h = mat2x4<f16>(vec4h(1, 2, 3, 4), vec4h(5, 6, 7, 8));
    let __f32__vec4f_vec4f = mat2x4<f32>(vec4f(1, 2, 3, 4), vec4f(5, 6, 7, 8));

    let __f16__mat2x4 = mat2x4<f16>(abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat2x4h = mat2x4<f16>(f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat2x4f = mat2x4<f16>(f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat2x4 = mat2x4<f32>(abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat2x4h = mat2x4<f32>(f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat2x4f = mat2x4<f32>(f32_f32_f32_f32_f32_f32_f32_f32);
    let mat2x4_identity = mat2x4(abs_abs_abs_abs_abs_abs_abs_abs);
    let mat2x4h_identity = mat2x4(f16_f16_f16_f16_f16_f16_f16_f16);
    let mat2x4f_identity = mat2x4(f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..62 'abs_ab...bs_abs': mat2x4<f32>
            65..95 'mat2x4... 7, 8)': mat2x4<float>
            72..73 '1': integer
            75..76 '2': integer
            78..79 '3': integer
            81..82 '4': integer
            84..85 '5': integer
            87..88 '6': integer
            90..91 '7': integer
            93..94 '8': integer
            105..136 'f16_f1...16_f16': mat2x4<f16>
            139..177 'mat2x4...h, 8h)': mat2x4<f16>
            146..148 '1h': f16
            150..152 '2h': f16
            154..156 '3h': f16
            158..160 '4h': f16
            162..164 '5h': f16
            166..168 '6h': f16
            170..172 '7h': f16
            174..176 '8h': f16
            187..218 'f32_f3...32_f32': mat2x4<f32>
            221..259 'mat2x4...f, 8f)': mat2x4<f32>
            228..230 '1f': f32
            232..234 '2f': f32
            236..238 '3f': f32
            240..242 '4f': f32
            244..246 '5f': f32
            248..250 '6f': f32
            252..254 '7f': f32
            256..258 '8f': f32
            269..307 '__f16_...16_f16': mat2x4<f16>
            310..353 'mat2x4...h, 8h)': mat2x4<f16>
            322..324 '1h': f16
            326..328 '2h': f16
            330..332 '3h': f16
            334..336 '4h': f16
            338..340 '5h': f16
            342..344 '6h': f16
            346..348 '7h': f16
            350..352 '8h': f16
            363..401 '__f32_...32_f32': mat2x4<f32>
            404..447 'mat2x4...f, 8f)': mat2x4<f32>
            416..418 '1f': f32
            420..422 '2f': f32
            424..426 '3f': f32
            428..430 '4f': f32
            432..434 '5f': f32
            436..438 '6f': f32
            440..442 '7f': f32
            444..446 '8f': f32
            458..467 'vec4_vec4': mat2x4<f32>
            470..512 'mat2x4...7, 8))': mat2x4<float>
            477..493 'vec4(1... 3, 4)': vec4<integer>
            482..483 '1': integer
            485..486 '2': integer
            488..489 '3': integer
            491..492 '4': integer
            495..511 'vec4(5... 7, 8)': vec4<integer>
            500..501 '5': integer
            503..504 '6': integer
            506..507 '7': integer
            509..510 '8': integer
            522..533 'vec4h_vec4h': mat2x4<f16>
            536..584 'mat2x4...7, 8))': mat2x4<f16>
            543..564 'vec4h(...h, 4h)': vec4<f16>
            549..551 '1h': f16
            553..555 '2h': f16
            557..559 '3h': f16
            561..563 '4h': f16
            566..583 'vec4h(... 7, 8)': vec4<f16>
            572..573 '5': integer
            575..576 '6': integer
            578..579 '7': integer
            581..582 '8': integer
            594..605 'vec4f_vec4f': mat2x4<f32>
            608..655 'mat2x4...7, 8))': mat2x4<f32>
            615..635 'vec4(1...f, 4f)': vec4<f32>
            620..622 '1f': f32
            624..626 '2f': f32
            628..630 '3f': f32
            632..634 '4f': f32
            637..654 'vec4f(... 7, 8)': vec4<f32>
            643..644 '5': integer
            646..647 '6': integer
            649..650 '7': integer
            652..653 '8': integer
            665..683 '__f16_..._vec4h': mat2x4<f16>
            686..735 'mat2x4...7, 8))': mat2x4<f16>
            698..715 'vec4h(... 3, 4)': vec4<f16>
            704..705 '1': integer
            707..708 '2': integer
            710..711 '3': integer
            713..714 '4': integer
            717..734 'vec4h(... 7, 8)': vec4<f16>
            723..724 '5': integer
            726..727 '6': integer
            729..730 '7': integer
            732..733 '8': integer
            745..763 '__f32_..._vec4f': mat2x4<f32>
            766..815 'mat2x4...7, 8))': mat2x4<f32>
            778..795 'vec4f(... 3, 4)': vec4<f32>
            784..785 '1': integer
            787..788 '2': integer
            790..791 '3': integer
            793..794 '4': integer
            797..814 'vec4f(... 7, 8)': vec4<f32>
            803..804 '5': integer
            806..807 '6': integer
            809..810 '7': integer
            812..813 '8': integer
            826..839 '__f16__mat2x4': mat2x4<f16>
            842..886 'mat2x4...s_abs)': mat2x4<f16>
            854..885 'abs_ab...bs_abs': mat2x4<f32>
            896..910 '__f16__mat2x4h': mat2x4<f16>
            913..957 'mat2x4...6_f16)': mat2x4<f16>
            925..956 'f16_f1...16_f16': mat2x4<f16>
            967..981 '__f16__mat2x4f': mat2x4<f16>
            984..1028 'mat2x4...2_f32)': mat2x4<f16>
            996..1027 'f32_f3...32_f32': mat2x4<f32>
            1038..1051 '__f32__mat2x4': mat2x4<f32>
            1054..1098 'mat2x4...s_abs)': mat2x4<f32>
            1066..1097 'abs_ab...bs_abs': mat2x4<f32>
            1108..1122 '__f32__mat2x4h': mat2x4<f32>
            1125..1169 'mat2x4...6_f16)': mat2x4<f32>
            1137..1168 'f16_f1...16_f16': mat2x4<f16>
            1179..1193 '__f32__mat2x4f': mat2x4<f32>
            1196..1240 'mat2x4...2_f32)': mat2x4<f32>
            1208..1239 'f32_f3...32_f32': mat2x4<f32>
            1250..1265 'mat2x4_identity': mat2x4<f32>
            1268..1307 'mat2x4...s_abs)': mat2x4<f32>
            1275..1306 'abs_ab...bs_abs': mat2x4<f32>
            1317..1333 'mat2x4...entity': mat2x4<f16>
            1336..1375 'mat2x4...6_f16)': mat2x4<f16>
            1343..1374 'f16_f1...16_f16': mat2x4<f16>
            1385..1401 'mat2x4...entity': mat2x4<f32>
            1404..1443 'mat2x4...2_f32)': mat2x4<f32>
            1411..1442 'f32_f3...32_f32': mat2x4<f32>
        "#]],
    );
}

#[test]
fn mat3x2() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs = mat3x2(1, 2, 3, 4, 5, 6);
    let f16_f16_f16_f16_f16_f16 = mat3x2(1h, 2h, 3h, 4h, 5h, 6h);
    let f32_f32_f32_f32_f32_f32 = mat3x2(1f, 2f, 3f, 4f, 5f, 6f);
    let __f16__f16_f16_f16_f16_f16_f16 = mat3x2<f16>(1h, 2h, 3h, 4h, 5h, 6h);
    let __f32__f32_f32_f32_f32_f32_f32 = mat3x2<f32>(1f, 2f, 3f, 4f, 5f, 6f);

    let vec2_vec2_vec2 = mat3x2(vec2(1, 2), vec2(3, 4), vec2(5, 6));
    let vec2h_vec2h_vec2h = mat3x2(vec2h(1h, 2h), vec2h(3, 4), vec2h(5, 6));
    let vec2f_vec2f_vec2f = mat3x2(vec2(1f, 2f), vec2f(3, 4), vec2f(5, 6));
    let __f16__vec2h_vec2h_vec2h = mat3x2<f16>(vec2h(1, 2), vec2h(3, 4), vec2h(5, 6));
    let __f32__vec2f_vec2f_vec2f = mat3x2<f32>(vec2f(1, 2), vec2f(3, 4), vec2f(5, 6));

    let __f16__mat3x2 = mat3x2<f16>(abs_abs_abs_abs_abs_abs);
    let __f16__mat3x2h = mat3x2<f16>(f16_f16_f16_f16_f16_f16);
    let __f16__mat3x2f = mat3x2<f16>(f32_f32_f32_f32_f32_f32);
    let __f32__mat3x2 = mat3x2<f32>(abs_abs_abs_abs_abs_abs);
    let __f32__mat3x2h = mat3x2<f32>(f16_f16_f16_f16_f16_f16);
    let __f32__mat3x2f = mat3x2<f32>(f32_f32_f32_f32_f32_f32);
    let mat3x2_identity = mat3x2(abs_abs_abs_abs_abs_abs);
    let mat3x2h_identity = mat3x2(f16_f16_f16_f16_f16_f16);
    let mat3x2f_identity = mat3x2(f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..54 'abs_ab...bs_abs': mat3x2<f32>
            57..81 'mat3x2... 5, 6)': mat3x2<float>
            64..65 '1': integer
            67..68 '2': integer
            70..71 '3': integer
            73..74 '4': integer
            76..77 '5': integer
            79..80 '6': integer
            91..114 'f16_f1...16_f16': mat3x2<f16>
            117..147 'mat3x2...h, 6h)': mat3x2<f16>
            124..126 '1h': f16
            128..130 '2h': f16
            132..134 '3h': f16
            136..138 '4h': f16
            140..142 '5h': f16
            144..146 '6h': f16
            157..180 'f32_f3...32_f32': mat3x2<f32>
            183..213 'mat3x2...f, 6f)': mat3x2<f32>
            190..192 '1f': f32
            194..196 '2f': f32
            198..200 '3f': f32
            202..204 '4f': f32
            206..208 '5f': f32
            210..212 '6f': f32
            223..253 '__f16_...16_f16': mat3x2<f16>
            256..291 'mat3x2...h, 6h)': mat3x2<f16>
            268..270 '1h': f16
            272..274 '2h': f16
            276..278 '3h': f16
            280..282 '4h': f16
            284..286 '5h': f16
            288..290 '6h': f16
            301..331 '__f32_...32_f32': mat3x2<f32>
            334..369 'mat3x2...f, 6f)': mat3x2<f32>
            346..348 '1f': f32
            350..352 '2f': f32
            354..356 '3f': f32
            358..360 '4f': f32
            362..364 '5f': f32
            366..368 '6f': f32
            380..394 'vec2_vec2_vec2': mat3x2<f32>
            397..439 'mat3x2...5, 6))': mat3x2<float>
            404..414 'vec2(1, 2)': vec2<integer>
            409..410 '1': integer
            412..413 '2': integer
            416..426 'vec2(3, 4)': vec2<integer>
            421..422 '3': integer
            424..425 '4': integer
            428..438 'vec2(5, 6)': vec2<integer>
            433..434 '5': integer
            436..437 '6': integer
            449..466 'vec2h_..._vec2h': mat3x2<f16>
            469..516 'mat3x2...5, 6))': mat3x2<f16>
            476..489 'vec2h(1h, 2h)': vec2<f16>
            482..484 '1h': f16
            486..488 '2h': f16
            491..502 'vec2h(3, 4)': vec2<f16>
            497..498 '3': integer
            500..501 '4': integer
            504..515 'vec2h(5, 6)': vec2<f16>
            510..511 '5': integer
            513..514 '6': integer
            526..543 'vec2f_..._vec2f': mat3x2<f32>
            546..592 'mat3x2...5, 6))': mat3x2<f32>
            553..565 'vec2(1f, 2f)': vec2<f32>
            558..560 '1f': f32
            562..564 '2f': f32
            567..578 'vec2f(3, 4)': vec2<f32>
            573..574 '3': integer
            576..577 '4': integer
            580..591 'vec2f(5, 6)': vec2<f32>
            586..587 '5': integer
            589..590 '6': integer
            602..626 '__f16_..._vec2h': mat3x2<f16>
            629..679 'mat3x2...5, 6))': mat3x2<f16>
            641..652 'vec2h(1, 2)': vec2<f16>
            647..648 '1': integer
            650..651 '2': integer
            654..665 'vec2h(3, 4)': vec2<f16>
            660..661 '3': integer
            663..664 '4': integer
            667..678 'vec2h(5, 6)': vec2<f16>
            673..674 '5': integer
            676..677 '6': integer
            689..713 '__f32_..._vec2f': mat3x2<f32>
            716..766 'mat3x2...5, 6))': mat3x2<f32>
            728..739 'vec2f(1, 2)': vec2<f32>
            734..735 '1': integer
            737..738 '2': integer
            741..752 'vec2f(3, 4)': vec2<f32>
            747..748 '3': integer
            750..751 '4': integer
            754..765 'vec2f(5, 6)': vec2<f32>
            760..761 '5': integer
            763..764 '6': integer
            777..790 '__f16__mat3x2': mat3x2<f16>
            793..829 'mat3x2...s_abs)': mat3x2<f16>
            805..828 'abs_ab...bs_abs': mat3x2<f32>
            839..853 '__f16__mat3x2h': mat3x2<f16>
            856..892 'mat3x2...6_f16)': mat3x2<f16>
            868..891 'f16_f1...16_f16': mat3x2<f16>
            902..916 '__f16__mat3x2f': mat3x2<f16>
            919..955 'mat3x2...2_f32)': mat3x2<f16>
            931..954 'f32_f3...32_f32': mat3x2<f32>
            965..978 '__f32__mat3x2': mat3x2<f32>
            981..1017 'mat3x2...s_abs)': mat3x2<f32>
            993..1016 'abs_ab...bs_abs': mat3x2<f32>
            1027..1041 '__f32__mat3x2h': mat3x2<f32>
            1044..1080 'mat3x2...6_f16)': mat3x2<f32>
            1056..1079 'f16_f1...16_f16': mat3x2<f16>
            1090..1104 '__f32__mat3x2f': mat3x2<f32>
            1107..1143 'mat3x2...2_f32)': mat3x2<f32>
            1119..1142 'f32_f3...32_f32': mat3x2<f32>
            1153..1168 'mat3x2_identity': mat3x2<f32>
            1171..1202 'mat3x2...s_abs)': mat3x2<f32>
            1178..1201 'abs_ab...bs_abs': mat3x2<f32>
            1212..1228 'mat3x2...entity': mat3x2<f16>
            1231..1262 'mat3x2...6_f16)': mat3x2<f16>
            1238..1261 'f16_f1...16_f16': mat3x2<f16>
            1272..1288 'mat3x2...entity': mat3x2<f32>
            1291..1322 'mat3x2...2_f32)': mat3x2<f32>
            1298..1321 'f32_f3...32_f32': mat3x2<f32>
        "#]],
    );
}

#[test]
fn mat3x3() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs_abs = mat3x3(1, 2, 3, 4, 5, 6, 7, 8, 9);
    let f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat3x3(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h);
    let f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat3x3(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat3x3<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat3x3<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f);

    let vec3_vec3_vec3 = mat3x3(vec3(1, 2, 3), vec3(4, 5, 6), vec3(7, 8, 9));
    let vec3h_vec3h_vec3h = mat3x3(vec3h(1h, 2h, 3h), vec3h(4, 5, 6), vec3h(7, 8, 9));
    let vec3f_vec3f_vec3f = mat3x3(vec3(1f, 2f, 3f), vec3f(4, 5, 6), vec3f(7, 8, 9));
    let __f16__vec3h_vec3h_vec3h = mat3x3<f16>(vec3h(1, 2, 3), vec3h(4, 5, 6), vec3h(7, 8, 9));
    let __f32__vec3f_vec3f_vec3f = mat3x3<f32>(vec3f(1, 2, 3), vec3f(4, 5, 6), vec3f(7, 8, 9));

    let __f16__mat3x3 = mat3x3<f16>(abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat3x3h = mat3x3<f16>(f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat3x3f = mat3x3<f16>(f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat3x3 = mat3x3<f32>(abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat3x3h = mat3x3<f32>(f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat3x3f = mat3x3<f32>(f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let mat3x3_identity = mat3x3(abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let mat3x3h_identity = mat3x3(f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let mat3x3f_identity = mat3x3(f32_f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..66 'abs_ab...bs_abs': mat3x3<f32>
            69..102 'mat3x3... 8, 9)': mat3x3<float>
            76..77 '1': integer
            79..80 '2': integer
            82..83 '3': integer
            85..86 '4': integer
            88..89 '5': integer
            91..92 '6': integer
            94..95 '7': integer
            97..98 '8': integer
            100..101 '9': integer
            112..147 'f16_f1...16_f16': mat3x3<f16>
            150..192 'mat3x3...h, 9h)': mat3x3<f16>
            157..159 '1h': f16
            161..163 '2h': f16
            165..167 '3h': f16
            169..171 '4h': f16
            173..175 '5h': f16
            177..179 '6h': f16
            181..183 '7h': f16
            185..187 '8h': f16
            189..191 '9h': f16
            202..237 'f32_f3...32_f32': mat3x3<f32>
            240..282 'mat3x3...f, 9f)': mat3x3<f32>
            247..249 '1f': f32
            251..253 '2f': f32
            255..257 '3f': f32
            259..261 '4f': f32
            263..265 '5f': f32
            267..269 '6f': f32
            271..273 '7f': f32
            275..277 '8f': f32
            279..281 '9f': f32
            292..334 '__f16_...16_f16': mat3x3<f16>
            337..384 'mat3x3...h, 9h)': mat3x3<f16>
            349..351 '1h': f16
            353..355 '2h': f16
            357..359 '3h': f16
            361..363 '4h': f16
            365..367 '5h': f16
            369..371 '6h': f16
            373..375 '7h': f16
            377..379 '8h': f16
            381..383 '9h': f16
            394..436 '__f32_...32_f32': mat3x3<f32>
            439..486 'mat3x3...f, 9f)': mat3x3<f32>
            451..453 '1f': f32
            455..457 '2f': f32
            459..461 '3f': f32
            463..465 '4f': f32
            467..469 '5f': f32
            471..473 '6f': f32
            475..477 '7f': f32
            479..481 '8f': f32
            483..485 '9f': f32
            497..511 'vec3_vec3_vec3': mat3x3<f32>
            514..565 'mat3x3...8, 9))': mat3x3<float>
            521..534 'vec3(1, 2, 3)': vec3<integer>
            526..527 '1': integer
            529..530 '2': integer
            532..533 '3': integer
            536..549 'vec3(4, 5, 6)': vec3<integer>
            541..542 '4': integer
            544..545 '5': integer
            547..548 '6': integer
            551..564 'vec3(7, 8, 9)': vec3<integer>
            556..557 '7': integer
            559..560 '8': integer
            562..563 '9': integer
            575..592 'vec3h_..._vec3h': mat3x3<f16>
            595..652 'mat3x3...8, 9))': mat3x3<f16>
            602..619 'vec3h(...h, 3h)': vec3<f16>
            608..610 '1h': f16
            612..614 '2h': f16
            616..618 '3h': f16
            621..635 'vec3h(4, 5, 6)': vec3<f16>
            627..628 '4': integer
            630..631 '5': integer
            633..634 '6': integer
            637..651 'vec3h(7, 8, 9)': vec3<f16>
            643..644 '7': integer
            646..647 '8': integer
            649..650 '9': integer
            662..679 'vec3f_..._vec3f': mat3x3<f32>
            682..738 'mat3x3...8, 9))': mat3x3<f32>
            689..705 'vec3(1...f, 3f)': vec3<f32>
            694..696 '1f': f32
            698..700 '2f': f32
            702..704 '3f': f32
            707..721 'vec3f(4, 5, 6)': vec3<f32>
            713..714 '4': integer
            716..717 '5': integer
            719..720 '6': integer
            723..737 'vec3f(7, 8, 9)': vec3<f32>
            729..730 '7': integer
            732..733 '8': integer
            735..736 '9': integer
            748..772 '__f16_..._vec3h': mat3x3<f16>
            775..834 'mat3x3...8, 9))': mat3x3<f16>
            787..801 'vec3h(1, 2, 3)': vec3<f16>
            793..794 '1': integer
            796..797 '2': integer
            799..800 '3': integer
            803..817 'vec3h(4, 5, 6)': vec3<f16>
            809..810 '4': integer
            812..813 '5': integer
            815..816 '6': integer
            819..833 'vec3h(7, 8, 9)': vec3<f16>
            825..826 '7': integer
            828..829 '8': integer
            831..832 '9': integer
            844..868 '__f32_..._vec3f': mat3x3<f32>
            871..930 'mat3x3...8, 9))': mat3x3<f32>
            883..897 'vec3f(1, 2, 3)': vec3<f32>
            889..890 '1': integer
            892..893 '2': integer
            895..896 '3': integer
            899..913 'vec3f(4, 5, 6)': vec3<f32>
            905..906 '4': integer
            908..909 '5': integer
            911..912 '6': integer
            915..929 'vec3f(7, 8, 9)': vec3<f32>
            921..922 '7': integer
            924..925 '8': integer
            927..928 '9': integer
            941..954 '__f16__mat3x3': mat3x3<f16>
            957..1005 'mat3x3...s_abs)': mat3x3<f16>
            969..1004 'abs_ab...bs_abs': mat3x3<f32>
            1015..1029 '__f16__mat3x3h': mat3x3<f16>
            1032..1080 'mat3x3...6_f16)': mat3x3<f16>
            1044..1079 'f16_f1...16_f16': mat3x3<f16>
            1090..1104 '__f16__mat3x3f': mat3x3<f16>
            1107..1155 'mat3x3...2_f32)': mat3x3<f16>
            1119..1154 'f32_f3...32_f32': mat3x3<f32>
            1165..1178 '__f32__mat3x3': mat3x3<f32>
            1181..1229 'mat3x3...s_abs)': mat3x3<f32>
            1193..1228 'abs_ab...bs_abs': mat3x3<f32>
            1239..1253 '__f32__mat3x3h': mat3x3<f32>
            1256..1304 'mat3x3...6_f16)': mat3x3<f32>
            1268..1303 'f16_f1...16_f16': mat3x3<f16>
            1314..1328 '__f32__mat3x3f': mat3x3<f32>
            1331..1379 'mat3x3...2_f32)': mat3x3<f32>
            1343..1378 'f32_f3...32_f32': mat3x3<f32>
            1389..1404 'mat3x3_identity': mat3x3<f32>
            1407..1450 'mat3x3...s_abs)': mat3x3<f32>
            1414..1449 'abs_ab...bs_abs': mat3x3<f32>
            1460..1476 'mat3x3...entity': mat3x3<f16>
            1479..1522 'mat3x3...6_f16)': mat3x3<f16>
            1486..1521 'f16_f1...16_f16': mat3x3<f16>
            1532..1548 'mat3x3...entity': mat3x3<f32>
            1551..1594 'mat3x3...2_f32)': mat3x3<f32>
            1558..1593 'f32_f3...32_f32': mat3x3<f32>
        "#]],
    );
}

#[test]
fn mat3x4() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs = mat3x4(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    let f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat3x4(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h);
    let f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat3x4(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat3x4<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat3x4<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f);

    let vec4_vec4_vec4 = mat3x4(vec4(1, 2, 3, 4), vec4(5, 6, 7, 8), vec4(9, 10, 11, 12));
    let vec4h_vec4h_vec4h = mat3x4(vec4h(1h, 2h, 3h, 4h), vec4h(5, 6, 7, 8), vec4h(9, 10, 11, 12));
    let vec4f_vec4f_vec4f = mat3x4(vec4(1f, 2f, 3f, 4f), vec4f(5, 6, 7, 8), vec4f(9, 10, 11, 12));
    let __f16__vec4h_vec4h_vec4h = mat3x4<f16>(vec4h(1, 2, 3, 4), vec4h(5, 6, 7, 8), vec4h(9, 10, 11, 12));
    let __f32__vec4f_vec4f_vec4f = mat3x4<f32>(vec4f(1, 2, 3, 4), vec4f(5, 6, 7, 8), vec4f(9, 10, 11, 12));

    let __f16__mat3x4 = mat3x4<f16>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat3x4h = mat3x4<f16>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat3x4f = mat3x4<f16>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat3x4 = mat3x4<f32>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat3x4h = mat3x4<f32>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat3x4f = mat3x4<f32>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let mat3x4_identity = mat3x4(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let mat3x4h_identity = mat3x4(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let mat3x4f_identity = mat3x4(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..78 'abs_ab...bs_abs': mat3x4<f32>
            81..126 'mat3x4...1, 12)': mat3x4<float>
            88..89 '1': integer
            91..92 '2': integer
            94..95 '3': integer
            97..98 '4': integer
            100..101 '5': integer
            103..104 '6': integer
            106..107 '7': integer
            109..110 '8': integer
            112..113 '9': integer
            115..117 '10': integer
            119..121 '11': integer
            123..125 '12': integer
            136..183 'f16_f1...16_f16': mat3x4<f16>
            186..243 'mat3x4..., 12h)': mat3x4<f16>
            193..195 '1h': f16
            197..199 '2h': f16
            201..203 '3h': f16
            205..207 '4h': f16
            209..211 '5h': f16
            213..215 '6h': f16
            217..219 '7h': f16
            221..223 '8h': f16
            225..227 '9h': f16
            229..232 '10h': f16
            234..237 '11h': f16
            239..242 '12h': f16
            253..300 'f32_f3...32_f32': mat3x4<f32>
            303..360 'mat3x4..., 12f)': mat3x4<f32>
            310..312 '1f': f32
            314..316 '2f': f32
            318..320 '3f': f32
            322..324 '4f': f32
            326..328 '5f': f32
            330..332 '6f': f32
            334..336 '7f': f32
            338..340 '8f': f32
            342..344 '9f': f32
            346..349 '10f': f32
            351..354 '11f': f32
            356..359 '12f': f32
            370..424 '__f16_...16_f16': mat3x4<f16>
            427..489 'mat3x4..., 12h)': mat3x4<f16>
            439..441 '1h': f16
            443..445 '2h': f16
            447..449 '3h': f16
            451..453 '4h': f16
            455..457 '5h': f16
            459..461 '6h': f16
            463..465 '7h': f16
            467..469 '8h': f16
            471..473 '9h': f16
            475..478 '10h': f16
            480..483 '11h': f16
            485..488 '12h': f16
            499..553 '__f32_...32_f32': mat3x4<f32>
            556..618 'mat3x4..., 12f)': mat3x4<f32>
            568..570 '1f': f32
            572..574 '2f': f32
            576..578 '3f': f32
            580..582 '4f': f32
            584..586 '5f': f32
            588..590 '6f': f32
            592..594 '7f': f32
            596..598 '8f': f32
            600..602 '9f': f32
            604..607 '10f': f32
            609..612 '11f': f32
            614..617 '12f': f32
            629..643 'vec4_vec4_vec4': mat3x4<f32>
            646..709 'mat3x4..., 12))': mat3x4<float>
            653..669 'vec4(1... 3, 4)': vec4<integer>
            658..659 '1': integer
            661..662 '2': integer
            664..665 '3': integer
            667..668 '4': integer
            671..687 'vec4(5... 7, 8)': vec4<integer>
            676..677 '5': integer
            679..680 '6': integer
            682..683 '7': integer
            685..686 '8': integer
            689..708 'vec4(9...1, 12)': vec4<integer>
            694..695 '9': integer
            697..699 '10': integer
            701..703 '11': integer
            705..707 '12': integer
            719..736 'vec4h_..._vec4h': mat3x4<f16>
            739..809 'mat3x4..., 12))': mat3x4<f16>
            746..767 'vec4h(...h, 4h)': vec4<f16>
            752..754 '1h': f16
            756..758 '2h': f16
            760..762 '3h': f16
            764..766 '4h': f16
            769..786 'vec4h(... 7, 8)': vec4<f16>
            775..776 '5': integer
            778..779 '6': integer
            781..782 '7': integer
            784..785 '8': integer
            788..808 'vec4h(...1, 12)': vec4<f16>
            794..795 '9': integer
            797..799 '10': integer
            801..803 '11': integer
            805..807 '12': integer
            819..836 'vec4f_..._vec4f': mat3x4<f32>
            839..908 'mat3x4..., 12))': mat3x4<f32>
            846..866 'vec4(1...f, 4f)': vec4<f32>
            851..853 '1f': f32
            855..857 '2f': f32
            859..861 '3f': f32
            863..865 '4f': f32
            868..885 'vec4f(... 7, 8)': vec4<f32>
            874..875 '5': integer
            877..878 '6': integer
            880..881 '7': integer
            883..884 '8': integer
            887..907 'vec4f(...1, 12)': vec4<f32>
            893..894 '9': integer
            896..898 '10': integer
            900..902 '11': integer
            904..906 '12': integer
            918..942 '__f16_..._vec4h': mat3x4<f16>
            945..1016 'mat3x4..., 12))': mat3x4<f16>
            957..974 'vec4h(... 3, 4)': vec4<f16>
            963..964 '1': integer
            966..967 '2': integer
            969..970 '3': integer
            972..973 '4': integer
            976..993 'vec4h(... 7, 8)': vec4<f16>
            982..983 '5': integer
            985..986 '6': integer
            988..989 '7': integer
            991..992 '8': integer
            995..1015 'vec4h(...1, 12)': vec4<f16>
            1001..1002 '9': integer
            1004..1006 '10': integer
            1008..1010 '11': integer
            1012..1014 '12': integer
            1026..1050 '__f32_..._vec4f': mat3x4<f32>
            1053..1124 'mat3x4..., 12))': mat3x4<f32>
            1065..1082 'vec4f(... 3, 4)': vec4<f32>
            1071..1072 '1': integer
            1074..1075 '2': integer
            1077..1078 '3': integer
            1080..1081 '4': integer
            1084..1101 'vec4f(... 7, 8)': vec4<f32>
            1090..1091 '5': integer
            1093..1094 '6': integer
            1096..1097 '7': integer
            1099..1100 '8': integer
            1103..1123 'vec4f(...1, 12)': vec4<f32>
            1109..1110 '9': integer
            1112..1114 '10': integer
            1116..1118 '11': integer
            1120..1122 '12': integer
            1135..1148 '__f16__mat3x4': mat3x4<f16>
            1151..1211 'mat3x4...s_abs)': mat3x4<f16>
            1163..1210 'abs_ab...bs_abs': mat3x4<f32>
            1221..1235 '__f16__mat3x4h': mat3x4<f16>
            1238..1298 'mat3x4...6_f16)': mat3x4<f16>
            1250..1297 'f16_f1...16_f16': mat3x4<f16>
            1308..1322 '__f16__mat3x4f': mat3x4<f16>
            1325..1385 'mat3x4...2_f32)': mat3x4<f16>
            1337..1384 'f32_f3...32_f32': mat3x4<f32>
            1395..1408 '__f32__mat3x4': mat3x4<f32>
            1411..1471 'mat3x4...s_abs)': mat3x4<f32>
            1423..1470 'abs_ab...bs_abs': mat3x4<f32>
            1481..1495 '__f32__mat3x4h': mat3x4<f32>
            1498..1558 'mat3x4...6_f16)': mat3x4<f32>
            1510..1557 'f16_f1...16_f16': mat3x4<f16>
            1568..1582 '__f32__mat3x4f': mat3x4<f32>
            1585..1645 'mat3x4...2_f32)': mat3x4<f32>
            1597..1644 'f32_f3...32_f32': mat3x4<f32>
            1655..1670 'mat3x4_identity': mat3x4<f32>
            1673..1728 'mat3x4...s_abs)': mat3x4<f32>
            1680..1727 'abs_ab...bs_abs': mat3x4<f32>
            1738..1754 'mat3x4...entity': mat3x4<f16>
            1757..1812 'mat3x4...6_f16)': mat3x4<f16>
            1764..1811 'f16_f1...16_f16': mat3x4<f16>
            1822..1838 'mat3x4...entity': mat3x4<f32>
            1841..1896 'mat3x4...2_f32)': mat3x4<f32>
            1848..1895 'f32_f3...32_f32': mat3x4<f32>
        "#]],
    );
}

#[test]
fn mat4x2() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs = mat4x2(1, 2, 3, 4, 5, 6, 7, 8);
    let f16_f16_f16_f16_f16_f16_f16_f16 = mat4x2(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h);
    let f32_f32_f32_f32_f32_f32_f32_f32 = mat4x2(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16 = mat4x2<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32 = mat4x2<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f);

    let vec2_vec2_vec2_vec2 = mat4x2(vec2(1, 2), vec2(3, 4), vec2(5, 6), vec2(7, 8));
    let vec2h_vec2h_vec2h_vec2h = mat4x2(vec2h(1h, 2h), vec2h(3, 4), vec2h(5, 6), vec2h(7, 8));
    let vec2f_vec2f_vec2f_vec2f = mat4x2(vec2(1f, 2f), vec2f(3, 4), vec2f(5, 6), vec2f(7, 8));
    let __f16__vec2h_vec2h_vec2h_vec2h = mat4x2<f16>(vec2h(1, 2), vec2h(3, 4), vec2h(5, 6), vec2h(7, 8));
    let __f32__vec2f_vec2f_vec2f_vec2f = mat4x2<f32>(vec2f(1, 2), vec2f(3, 4), vec2f(5, 6), vec2f(7, 8));

    let __f16__mat4x2 = mat4x2<f16>(abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat4x2h = mat4x2<f16>(f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat4x2f = mat4x2<f16>(f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat4x2 = mat4x2<f32>(abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat4x2h = mat4x2<f32>(f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat4x2f = mat4x2<f32>(f32_f32_f32_f32_f32_f32_f32_f32);
    let mat4x2_identity = mat4x2(abs_abs_abs_abs_abs_abs_abs_abs);
    let mat4x2h_identity = mat4x2(f16_f16_f16_f16_f16_f16_f16_f16);
    let mat4x2f_identity = mat4x2(f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..62 'abs_ab...bs_abs': mat4x2<f32>
            65..95 'mat4x2... 7, 8)': mat4x2<float>
            72..73 '1': integer
            75..76 '2': integer
            78..79 '3': integer
            81..82 '4': integer
            84..85 '5': integer
            87..88 '6': integer
            90..91 '7': integer
            93..94 '8': integer
            105..136 'f16_f1...16_f16': mat4x2<f16>
            139..177 'mat4x2...h, 8h)': mat4x2<f16>
            146..148 '1h': f16
            150..152 '2h': f16
            154..156 '3h': f16
            158..160 '4h': f16
            162..164 '5h': f16
            166..168 '6h': f16
            170..172 '7h': f16
            174..176 '8h': f16
            187..218 'f32_f3...32_f32': mat4x2<f32>
            221..259 'mat4x2...f, 8f)': mat4x2<f32>
            228..230 '1f': f32
            232..234 '2f': f32
            236..238 '3f': f32
            240..242 '4f': f32
            244..246 '5f': f32
            248..250 '6f': f32
            252..254 '7f': f32
            256..258 '8f': f32
            269..307 '__f16_...16_f16': mat4x2<f16>
            310..353 'mat4x2...h, 8h)': mat4x2<f16>
            322..324 '1h': f16
            326..328 '2h': f16
            330..332 '3h': f16
            334..336 '4h': f16
            338..340 '5h': f16
            342..344 '6h': f16
            346..348 '7h': f16
            350..352 '8h': f16
            363..401 '__f32_...32_f32': mat4x2<f32>
            404..447 'mat4x2...f, 8f)': mat4x2<f32>
            416..418 '1f': f32
            420..422 '2f': f32
            424..426 '3f': f32
            428..430 '4f': f32
            432..434 '5f': f32
            436..438 '6f': f32
            440..442 '7f': f32
            444..446 '8f': f32
            458..477 'vec2_v...2_vec2': mat4x2<f32>
            480..534 'mat4x2...7, 8))': mat4x2<float>
            487..497 'vec2(1, 2)': vec2<integer>
            492..493 '1': integer
            495..496 '2': integer
            499..509 'vec2(3, 4)': vec2<integer>
            504..505 '3': integer
            507..508 '4': integer
            511..521 'vec2(5, 6)': vec2<integer>
            516..517 '5': integer
            519..520 '6': integer
            523..533 'vec2(7, 8)': vec2<integer>
            528..529 '7': integer
            531..532 '8': integer
            544..567 'vec2h_..._vec2h': mat4x2<f16>
            570..630 'mat4x2...7, 8))': mat4x2<f16>
            577..590 'vec2h(1h, 2h)': vec2<f16>
            583..585 '1h': f16
            587..589 '2h': f16
            592..603 'vec2h(3, 4)': vec2<f16>
            598..599 '3': integer
            601..602 '4': integer
            605..616 'vec2h(5, 6)': vec2<f16>
            611..612 '5': integer
            614..615 '6': integer
            618..629 'vec2h(7, 8)': vec2<f16>
            624..625 '7': integer
            627..628 '8': integer
            640..663 'vec2f_..._vec2f': mat4x2<f32>
            666..725 'mat4x2...7, 8))': mat4x2<f32>
            673..685 'vec2(1f, 2f)': vec2<f32>
            678..680 '1f': f32
            682..684 '2f': f32
            687..698 'vec2f(3, 4)': vec2<f32>
            693..694 '3': integer
            696..697 '4': integer
            700..711 'vec2f(5, 6)': vec2<f32>
            706..707 '5': integer
            709..710 '6': integer
            713..724 'vec2f(7, 8)': vec2<f32>
            719..720 '7': integer
            722..723 '8': integer
            735..765 '__f16_..._vec2h': mat4x2<f16>
            768..831 'mat4x2...7, 8))': mat4x2<f16>
            780..791 'vec2h(1, 2)': vec2<f16>
            786..787 '1': integer
            789..790 '2': integer
            793..804 'vec2h(3, 4)': vec2<f16>
            799..800 '3': integer
            802..803 '4': integer
            806..817 'vec2h(5, 6)': vec2<f16>
            812..813 '5': integer
            815..816 '6': integer
            819..830 'vec2h(7, 8)': vec2<f16>
            825..826 '7': integer
            828..829 '8': integer
            841..871 '__f32_..._vec2f': mat4x2<f32>
            874..937 'mat4x2...7, 8))': mat4x2<f32>
            886..897 'vec2f(1, 2)': vec2<f32>
            892..893 '1': integer
            895..896 '2': integer
            899..910 'vec2f(3, 4)': vec2<f32>
            905..906 '3': integer
            908..909 '4': integer
            912..923 'vec2f(5, 6)': vec2<f32>
            918..919 '5': integer
            921..922 '6': integer
            925..936 'vec2f(7, 8)': vec2<f32>
            931..932 '7': integer
            934..935 '8': integer
            948..961 '__f16__mat4x2': mat4x2<f16>
            964..1008 'mat4x2...s_abs)': mat4x2<f16>
            976..1007 'abs_ab...bs_abs': mat4x2<f32>
            1018..1032 '__f16__mat4x2h': mat4x2<f16>
            1035..1079 'mat4x2...6_f16)': mat4x2<f16>
            1047..1078 'f16_f1...16_f16': mat4x2<f16>
            1089..1103 '__f16__mat4x2f': mat4x2<f16>
            1106..1150 'mat4x2...2_f32)': mat4x2<f16>
            1118..1149 'f32_f3...32_f32': mat4x2<f32>
            1160..1173 '__f32__mat4x2': mat4x2<f32>
            1176..1220 'mat4x2...s_abs)': mat4x2<f32>
            1188..1219 'abs_ab...bs_abs': mat4x2<f32>
            1230..1244 '__f32__mat4x2h': mat4x2<f32>
            1247..1291 'mat4x2...6_f16)': mat4x2<f32>
            1259..1290 'f16_f1...16_f16': mat4x2<f16>
            1301..1315 '__f32__mat4x2f': mat4x2<f32>
            1318..1362 'mat4x2...2_f32)': mat4x2<f32>
            1330..1361 'f32_f3...32_f32': mat4x2<f32>
            1372..1387 'mat4x2_identity': mat4x2<f32>
            1390..1429 'mat4x2...s_abs)': mat4x2<f32>
            1397..1428 'abs_ab...bs_abs': mat4x2<f32>
            1439..1455 'mat4x2...entity': mat4x2<f16>
            1458..1497 'mat4x2...6_f16)': mat4x2<f16>
            1465..1496 'f16_f1...16_f16': mat4x2<f16>
            1507..1523 'mat4x2...entity': mat4x2<f32>
            1526..1565 'mat4x2...2_f32)': mat4x2<f32>
            1533..1564 'f32_f3...32_f32': mat4x2<f32>
        "#]],
    );
}

#[test]
fn mat4x3() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs = mat4x3(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    let f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat4x3(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h);
    let f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat4x3(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat4x3<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat4x3<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f);

    let vec3_vec3_vec3_vec3 = mat4x3(vec3(1, 2, 3), vec3(4, 5, 6), vec3(7, 8, 9), vec3(10, 11, 12));
    let vec3h_vec3h_vec3h_vec3h = mat4x3(vec3h(1h, 2h, 3h), vec3h(4, 5, 6), vec3h(7, 8, 9), vec3h(10, 11, 12));
    let vec3f_vec3f_vec3f_vec3f = mat4x3(vec3(1f, 2f, 3f), vec3f(4, 5, 6), vec3f(7, 8, 9), vec3f(10, 11, 12));
    let __f16__vec3h_vec3h_vec3h_vec3h = mat4x3<f16>(vec3h(1, 2, 3), vec3h(4, 5, 6), vec3h(7, 8, 9), vec3h(10, 11, 12));
    let __f32__vec3f_vec3f_vec3f_vec3f = mat4x3<f32>(vec3f(1, 2, 3), vec3f(4, 5, 6), vec3f(7, 8, 9), vec3f(10, 11, 12));

    let __f16__mat4x3 = mat4x3<f16>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat4x3h = mat4x3<f16>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat4x3f = mat4x3<f16>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat4x3 = mat4x3<f32>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat4x3h = mat4x3<f32>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat4x3f = mat4x3<f32>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let mat4x3_identity = mat4x3(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let mat4x3h_identity = mat4x3(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let mat4x3f_identity = mat4x3(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..78 'abs_ab...bs_abs': mat4x3<f32>
            81..126 'mat4x3...1, 12)': mat4x3<float>
            88..89 '1': integer
            91..92 '2': integer
            94..95 '3': integer
            97..98 '4': integer
            100..101 '5': integer
            103..104 '6': integer
            106..107 '7': integer
            109..110 '8': integer
            112..113 '9': integer
            115..117 '10': integer
            119..121 '11': integer
            123..125 '12': integer
            136..183 'f16_f1...16_f16': mat4x3<f16>
            186..243 'mat4x3..., 12h)': mat4x3<f16>
            193..195 '1h': f16
            197..199 '2h': f16
            201..203 '3h': f16
            205..207 '4h': f16
            209..211 '5h': f16
            213..215 '6h': f16
            217..219 '7h': f16
            221..223 '8h': f16
            225..227 '9h': f16
            229..232 '10h': f16
            234..237 '11h': f16
            239..242 '12h': f16
            253..300 'f32_f3...32_f32': mat4x3<f32>
            303..360 'mat4x3..., 12f)': mat4x3<f32>
            310..312 '1f': f32
            314..316 '2f': f32
            318..320 '3f': f32
            322..324 '4f': f32
            326..328 '5f': f32
            330..332 '6f': f32
            334..336 '7f': f32
            338..340 '8f': f32
            342..344 '9f': f32
            346..349 '10f': f32
            351..354 '11f': f32
            356..359 '12f': f32
            370..424 '__f16_...16_f16': mat4x3<f16>
            427..489 'mat4x3..., 12h)': mat4x3<f16>
            439..441 '1h': f16
            443..445 '2h': f16
            447..449 '3h': f16
            451..453 '4h': f16
            455..457 '5h': f16
            459..461 '6h': f16
            463..465 '7h': f16
            467..469 '8h': f16
            471..473 '9h': f16
            475..478 '10h': f16
            480..483 '11h': f16
            485..488 '12h': f16
            499..553 '__f32_...32_f32': mat4x3<f32>
            556..618 'mat4x3..., 12f)': mat4x3<f32>
            568..570 '1f': f32
            572..574 '2f': f32
            576..578 '3f': f32
            580..582 '4f': f32
            584..586 '5f': f32
            588..590 '6f': f32
            592..594 '7f': f32
            596..598 '8f': f32
            600..602 '9f': f32
            604..607 '10f': f32
            609..612 '11f': f32
            614..617 '12f': f32
            629..648 'vec3_v...3_vec3': mat4x3<f32>
            651..720 'mat4x3..., 12))': mat4x3<float>
            658..671 'vec3(1, 2, 3)': vec3<integer>
            663..664 '1': integer
            666..667 '2': integer
            669..670 '3': integer
            673..686 'vec3(4, 5, 6)': vec3<integer>
            678..679 '4': integer
            681..682 '5': integer
            684..685 '6': integer
            688..701 'vec3(7, 8, 9)': vec3<integer>
            693..694 '7': integer
            696..697 '8': integer
            699..700 '9': integer
            703..719 'vec3(1...1, 12)': vec3<integer>
            708..710 '10': integer
            712..714 '11': integer
            716..718 '12': integer
            730..753 'vec3h_..._vec3h': mat4x3<f16>
            756..832 'mat4x3..., 12))': mat4x3<f16>
            763..780 'vec3h(...h, 3h)': vec3<f16>
            769..771 '1h': f16
            773..775 '2h': f16
            777..779 '3h': f16
            782..796 'vec3h(4, 5, 6)': vec3<f16>
            788..789 '4': integer
            791..792 '5': integer
            794..795 '6': integer
            798..812 'vec3h(7, 8, 9)': vec3<f16>
            804..805 '7': integer
            807..808 '8': integer
            810..811 '9': integer
            814..831 'vec3h(...1, 12)': vec3<f16>
            820..822 '10': integer
            824..826 '11': integer
            828..830 '12': integer
            842..865 'vec3f_..._vec3f': mat4x3<f32>
            868..943 'mat4x3..., 12))': mat4x3<f32>
            875..891 'vec3(1...f, 3f)': vec3<f32>
            880..882 '1f': f32
            884..886 '2f': f32
            888..890 '3f': f32
            893..907 'vec3f(4, 5, 6)': vec3<f32>
            899..900 '4': integer
            902..903 '5': integer
            905..906 '6': integer
            909..923 'vec3f(7, 8, 9)': vec3<f32>
            915..916 '7': integer
            918..919 '8': integer
            921..922 '9': integer
            925..942 'vec3f(...1, 12)': vec3<f32>
            931..933 '10': integer
            935..937 '11': integer
            939..941 '12': integer
            953..983 '__f16_..._vec3h': mat4x3<f16>
            986..1064 'mat4x3..., 12))': mat4x3<f16>
            998..1012 'vec3h(1, 2, 3)': vec3<f16>
            1004..1005 '1': integer
            1007..1008 '2': integer
            1010..1011 '3': integer
            1014..1028 'vec3h(4, 5, 6)': vec3<f16>
            1020..1021 '4': integer
            1023..1024 '5': integer
            1026..1027 '6': integer
            1030..1044 'vec3h(7, 8, 9)': vec3<f16>
            1036..1037 '7': integer
            1039..1040 '8': integer
            1042..1043 '9': integer
            1046..1063 'vec3h(...1, 12)': vec3<f16>
            1052..1054 '10': integer
            1056..1058 '11': integer
            1060..1062 '12': integer
            1074..1104 '__f32_..._vec3f': mat4x3<f32>
            1107..1185 'mat4x3..., 12))': mat4x3<f32>
            1119..1133 'vec3f(1, 2, 3)': vec3<f32>
            1125..1126 '1': integer
            1128..1129 '2': integer
            1131..1132 '3': integer
            1135..1149 'vec3f(4, 5, 6)': vec3<f32>
            1141..1142 '4': integer
            1144..1145 '5': integer
            1147..1148 '6': integer
            1151..1165 'vec3f(7, 8, 9)': vec3<f32>
            1157..1158 '7': integer
            1160..1161 '8': integer
            1163..1164 '9': integer
            1167..1184 'vec3f(...1, 12)': vec3<f32>
            1173..1175 '10': integer
            1177..1179 '11': integer
            1181..1183 '12': integer
            1196..1209 '__f16__mat4x3': mat4x3<f16>
            1212..1272 'mat4x3...s_abs)': mat4x3<f16>
            1224..1271 'abs_ab...bs_abs': mat4x3<f32>
            1282..1296 '__f16__mat4x3h': mat4x3<f16>
            1299..1359 'mat4x3...6_f16)': mat4x3<f16>
            1311..1358 'f16_f1...16_f16': mat4x3<f16>
            1369..1383 '__f16__mat4x3f': mat4x3<f16>
            1386..1446 'mat4x3...2_f32)': mat4x3<f16>
            1398..1445 'f32_f3...32_f32': mat4x3<f32>
            1456..1469 '__f32__mat4x3': mat4x3<f32>
            1472..1532 'mat4x3...s_abs)': mat4x3<f32>
            1484..1531 'abs_ab...bs_abs': mat4x3<f32>
            1542..1556 '__f32__mat4x3h': mat4x3<f32>
            1559..1619 'mat4x3...6_f16)': mat4x3<f32>
            1571..1618 'f16_f1...16_f16': mat4x3<f16>
            1629..1643 '__f32__mat4x3f': mat4x3<f32>
            1646..1706 'mat4x3...2_f32)': mat4x3<f32>
            1658..1705 'f32_f3...32_f32': mat4x3<f32>
            1716..1731 'mat4x3_identity': mat4x3<f32>
            1734..1789 'mat4x3...s_abs)': mat4x3<f32>
            1741..1788 'abs_ab...bs_abs': mat4x3<f32>
            1799..1815 'mat4x3...entity': mat4x3<f16>
            1818..1873 'mat4x3...6_f16)': mat4x3<f16>
            1825..1872 'f16_f1...16_f16': mat4x3<f16>
            1883..1899 'mat4x3...entity': mat4x3<f32>
            1902..1957 'mat4x3...2_f32)': mat4x3<f32>
            1909..1956 'f32_f3...32_f32': mat4x3<f32>
        "#]],
    );
}

#[test]
fn mat4x4() {
    check_infer(
        "
enable f16;
fn foo() {
    let abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs = mat4x4(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
    let f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat4x4(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h, 13h, 14h, 15h, 16h);
    let f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat4x4(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f, 13f, 14f, 15f, 16f);
    let __f16__f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16 = mat4x4<f16>(1h, 2h, 3h, 4h, 5h, 6h, 7h, 8h, 9h, 10h, 11h, 12h, 13h, 14h, 15h, 16h);
    let __f32__f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32 = mat4x4<f32>(1f, 2f, 3f, 4f, 5f, 6f, 7f, 8f, 9f, 10f, 11f, 12f, 13f, 14f, 15f, 16f);

    let vec4_vec4_vec4_vec4 = mat4x4(vec4(1, 2, 3, 4), vec4(5, 6, 7, 8), vec4(9, 10, 11, 12), vec4(13, 14, 15, 16));
    let vec4h_vec4h_vec4h_vec4h = mat4x4(vec4h(1h, 2h, 3h, 4h), vec4h(5, 6, 7, 8), vec4h(9, 10, 11, 12), vec4h(13, 14, 15, 16));
    let vec4f_vec4f_vec4f_vec4f = mat4x4(vec4(1f, 2f, 3f, 4f), vec4f(5, 6, 7, 8), vec4f(9, 10, 11, 12), vec4f(13, 14, 15, 16));
    let __f16__vec4h_vec4h_vec4h_vec4h = mat4x4<f16>(vec4h(1, 2, 3, 4), vec4h(5, 6, 7, 8), vec4h(9, 10, 11, 12), vec4h(13, 14, 15, 16));
    let __f32__vec4f_vec4f_vec4f_vec4f = mat4x4<f32>(vec4f(1, 2, 3, 4), vec4f(5, 6, 7, 8), vec4f(9, 10, 11, 12), vec4f(13, 14, 15, 16));

    let __f16__mat4x4 = mat4x4<f16>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f16__mat4x4h = mat4x4<f16>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f16__mat4x4f = mat4x4<f16>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let __f32__mat4x4 = mat4x4<f32>(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let __f32__mat4x4h = mat4x4<f32>(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let __f32__mat4x4f = mat4x4<f32>(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
    let mat4x4_identity = mat4x4(abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs_abs);
    let mat4x4h_identity = mat4x4(f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16_f16);
    let mat4x4f_identity = mat4x4(f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32);
}
",
        expect![[r#"
            31..94 'abs_ab...bs_abs': mat4x4<f32>
            97..158 'mat4x4...5, 16)': mat4x4<float>
            104..105 '1': integer
            107..108 '2': integer
            110..111 '3': integer
            113..114 '4': integer
            116..117 '5': integer
            119..120 '6': integer
            122..123 '7': integer
            125..126 '8': integer
            128..129 '9': integer
            131..133 '10': integer
            135..137 '11': integer
            139..141 '12': integer
            143..145 '13': integer
            147..149 '14': integer
            151..153 '15': integer
            155..157 '16': integer
            168..231 'f16_f1...16_f16': mat4x4<f16>
            234..311 'mat4x4..., 16h)': mat4x4<f16>
            241..243 '1h': f16
            245..247 '2h': f16
            249..251 '3h': f16
            253..255 '4h': f16
            257..259 '5h': f16
            261..263 '6h': f16
            265..267 '7h': f16
            269..271 '8h': f16
            273..275 '9h': f16
            277..280 '10h': f16
            282..285 '11h': f16
            287..290 '12h': f16
            292..295 '13h': f16
            297..300 '14h': f16
            302..305 '15h': f16
            307..310 '16h': f16
            321..384 'f32_f3...32_f32': mat4x4<f32>
            387..464 'mat4x4..., 16f)': mat4x4<f32>
            394..396 '1f': f32
            398..400 '2f': f32
            402..404 '3f': f32
            406..408 '4f': f32
            410..412 '5f': f32
            414..416 '6f': f32
            418..420 '7f': f32
            422..424 '8f': f32
            426..428 '9f': f32
            430..433 '10f': f32
            435..438 '11f': f32
            440..443 '12f': f32
            445..448 '13f': f32
            450..453 '14f': f32
            455..458 '15f': f32
            460..463 '16f': f32
            474..544 '__f16_...16_f16': mat4x4<f16>
            547..629 'mat4x4..., 16h)': mat4x4<f16>
            559..561 '1h': f16
            563..565 '2h': f16
            567..569 '3h': f16
            571..573 '4h': f16
            575..577 '5h': f16
            579..581 '6h': f16
            583..585 '7h': f16
            587..589 '8h': f16
            591..593 '9h': f16
            595..598 '10h': f16
            600..603 '11h': f16
            605..608 '12h': f16
            610..613 '13h': f16
            615..618 '14h': f16
            620..623 '15h': f16
            625..628 '16h': f16
            639..709 '__f32_...32_f32': mat4x4<f32>
            712..794 'mat4x4..., 16f)': mat4x4<f32>
            724..726 '1f': f32
            728..730 '2f': f32
            732..734 '3f': f32
            736..738 '4f': f32
            740..742 '5f': f32
            744..746 '6f': f32
            748..750 '7f': f32
            752..754 '8f': f32
            756..758 '9f': f32
            760..763 '10f': f32
            765..768 '11f': f32
            770..773 '12f': f32
            775..778 '13f': f32
            780..783 '14f': f32
            785..788 '15f': f32
            790..793 '16f': f32
            805..824 'vec4_v...4_vec4': mat4x4<f32>
            827..912 'mat4x4..., 16))': mat4x4<float>
            834..850 'vec4(1... 3, 4)': vec4<integer>
            839..840 '1': integer
            842..843 '2': integer
            845..846 '3': integer
            848..849 '4': integer
            852..868 'vec4(5... 7, 8)': vec4<integer>
            857..858 '5': integer
            860..861 '6': integer
            863..864 '7': integer
            866..867 '8': integer
            870..889 'vec4(9...1, 12)': vec4<integer>
            875..876 '9': integer
            878..880 '10': integer
            882..884 '11': integer
            886..888 '12': integer
            891..911 'vec4(1...5, 16)': vec4<integer>
            896..898 '13': integer
            900..902 '14': integer
            904..906 '15': integer
            908..910 '16': integer
            922..945 'vec4h_..._vec4h': mat4x4<f16>
            948..1041 'mat4x4..., 16))': mat4x4<f16>
            955..976 'vec4h(...h, 4h)': vec4<f16>
            961..963 '1h': f16
            965..967 '2h': f16
            969..971 '3h': f16
            973..975 '4h': f16
            978..995 'vec4h(... 7, 8)': vec4<f16>
            984..985 '5': integer
            987..988 '6': integer
            990..991 '7': integer
            993..994 '8': integer
            997..1017 'vec4h(...1, 12)': vec4<f16>
            1003..1004 '9': integer
            1006..1008 '10': integer
            1010..1012 '11': integer
            1014..1016 '12': integer
            1019..1040 'vec4h(...5, 16)': vec4<f16>
            1025..1027 '13': integer
            1029..1031 '14': integer
            1033..1035 '15': integer
            1037..1039 '16': integer
            1051..1074 'vec4f_..._vec4f': mat4x4<f32>
            1077..1169 'mat4x4..., 16))': mat4x4<f32>
            1084..1104 'vec4(1...f, 4f)': vec4<f32>
            1089..1091 '1f': f32
            1093..1095 '2f': f32
            1097..1099 '3f': f32
            1101..1103 '4f': f32
            1106..1123 'vec4f(... 7, 8)': vec4<f32>
            1112..1113 '5': integer
            1115..1116 '6': integer
            1118..1119 '7': integer
            1121..1122 '8': integer
            1125..1145 'vec4f(...1, 12)': vec4<f32>
            1131..1132 '9': integer
            1134..1136 '10': integer
            1138..1140 '11': integer
            1142..1144 '12': integer
            1147..1168 'vec4f(...5, 16)': vec4<f32>
            1153..1155 '13': integer
            1157..1159 '14': integer
            1161..1163 '15': integer
            1165..1167 '16': integer
            1179..1209 '__f16_..._vec4h': mat4x4<f16>
            1212..1306 'mat4x4..., 16))': mat4x4<f16>
            1224..1241 'vec4h(... 3, 4)': vec4<f16>
            1230..1231 '1': integer
            1233..1234 '2': integer
            1236..1237 '3': integer
            1239..1240 '4': integer
            1243..1260 'vec4h(... 7, 8)': vec4<f16>
            1249..1250 '5': integer
            1252..1253 '6': integer
            1255..1256 '7': integer
            1258..1259 '8': integer
            1262..1282 'vec4h(...1, 12)': vec4<f16>
            1268..1269 '9': integer
            1271..1273 '10': integer
            1275..1277 '11': integer
            1279..1281 '12': integer
            1284..1305 'vec4h(...5, 16)': vec4<f16>
            1290..1292 '13': integer
            1294..1296 '14': integer
            1298..1300 '15': integer
            1302..1304 '16': integer
            1316..1346 '__f32_..._vec4f': mat4x4<f32>
            1349..1443 'mat4x4..., 16))': mat4x4<f32>
            1361..1378 'vec4f(... 3, 4)': vec4<f32>
            1367..1368 '1': integer
            1370..1371 '2': integer
            1373..1374 '3': integer
            1376..1377 '4': integer
            1380..1397 'vec4f(... 7, 8)': vec4<f32>
            1386..1387 '5': integer
            1389..1390 '6': integer
            1392..1393 '7': integer
            1395..1396 '8': integer
            1399..1419 'vec4f(...1, 12)': vec4<f32>
            1405..1406 '9': integer
            1408..1410 '10': integer
            1412..1414 '11': integer
            1416..1418 '12': integer
            1421..1442 'vec4f(...5, 16)': vec4<f32>
            1427..1429 '13': integer
            1431..1433 '14': integer
            1435..1437 '15': integer
            1439..1441 '16': integer
            1454..1467 '__f16__mat4x4': mat4x4<f16>
            1470..1546 'mat4x4...s_abs)': mat4x4<f16>
            1482..1545 'abs_ab...bs_abs': mat4x4<f32>
            1556..1570 '__f16__mat4x4h': mat4x4<f16>
            1573..1649 'mat4x4...6_f16)': mat4x4<f16>
            1585..1648 'f16_f1...16_f16': mat4x4<f16>
            1659..1673 '__f16__mat4x4f': mat4x4<f16>
            1676..1752 'mat4x4...2_f32)': mat4x4<f16>
            1688..1751 'f32_f3...32_f32': mat4x4<f32>
            1762..1775 '__f32__mat4x4': mat4x4<f32>
            1778..1854 'mat4x4...s_abs)': mat4x4<f32>
            1790..1853 'abs_ab...bs_abs': mat4x4<f32>
            1864..1878 '__f32__mat4x4h': mat4x4<f32>
            1881..1957 'mat4x4...6_f16)': mat4x4<f32>
            1893..1956 'f16_f1...16_f16': mat4x4<f16>
            1967..1981 '__f32__mat4x4f': mat4x4<f32>
            1984..2060 'mat4x4...2_f32)': mat4x4<f32>
            1996..2059 'f32_f3...32_f32': mat4x4<f32>
            2070..2085 'mat4x4_identity': mat4x4<f32>
            2088..2159 'mat4x4...s_abs)': mat4x4<f32>
            2095..2158 'abs_ab...bs_abs': mat4x4<f32>
            2169..2185 'mat4x4...entity': mat4x4<f16>
            2188..2259 'mat4x4...6_f16)': mat4x4<f16>
            2195..2258 'f16_f1...16_f16': mat4x4<f16>
            2269..2285 'mat4x4...entity': mat4x4<f32>
            2288..2359 'mat4x4...2_f32)': mat4x4<f32>
            2295..2358 'f32_f3...32_f32': mat4x4<f32>
        "#]],
    );
}

#[test]
fn vec2() {
    check_infer(
        "
fn foo() {
    let vec2_abstract_float = vec2(1.0);
    let vec2_abstract_integer = vec2(1);
}
",
        expect![[r#"
            19..38 'vec2_a..._float': vec2<f32>
            41..50 'vec2(1.0)': vec2<float>
            46..49 '1.0': float
            60..81 'vec2_a...nteger': vec2<i32>
            84..91 'vec2(1)': vec2<integer>
            89..90 '1': integer
        "#]],
    );
}

#[test]
fn vec2t() {
    check_infer_with_capabilities(
        Capabilities {
            shader_int64: true,
            ..Default::default()
        },
        "
enable f16;
fn foo() {
    vec2<bool>(bool());
    vec2<i32>(i32());
    vec2<u32>(u32());
    vec2<f32>(f32());
    vec2<f16>(f16());
    vec2<u64>(u64());
    vec2<i64>(i64());
}
",
        expect![[r#"
            27..45 'vec2<b...ool())': vec2<bool>
            38..44 'bool()': bool
            51..67 'vec2<i...i32())': vec2<i32>
            61..66 'i32()': i32
            73..89 'vec2<u...u32())': vec2<u32>
            83..88 'u32()': u32
            95..111 'vec2<f...f32())': vec2<f32>
            105..110 'f32()': f32
            117..133 'vec2<f...f16())': vec2<f16>
            127..132 'f16()': f16
            139..155 'vec2<u...u64())': vec2<u64>
            149..154 'u64()': u64
            161..177 'vec2<i...i64())': vec2<i64>
            171..176 'i64()': i64
        "#]],
    );
}

// op_vec2_constructor(e: bool) -> vec2<bool>
// op_vec2_constructor(e: AbstractFloat) -> vec2<AbstractFloat>
// op_vec2_constructor(e: AbstractInt) -> vec2<AbstractInt>
// op_vec2_constructor(e: i32) -> vec2<i32>
// op_vec2_constructor(e: u32) -> vec2<u32>
// op_vec2_constructor(e: f32) -> vec2<f32>
// op_vec2_constructor(e: f16) -> vec2<f16>

// op_vec2_constructor<bool>(e: vec2<bool>) -> vec2<bool>
// op_vec2_constructor<i32>(e: vec2<i32>) -> vec2<i32>
// op_vec2_constructor<u32>(e: vec2<u32>) -> vec2<u32>
// op_vec2_constructor<f32>(e: vec2<f32>) -> vec2<f32>
// op_vec2_constructor<f16>(e: vec2<f16>) -> vec2<f16>
// op_vec2_constructor(e: vec2<bool>) -> vec2<bool>
// op_vec2_constructor(e: vec2<AbstractFloat>) -> vec2<AbstractFloat>
// op_vec2_constructor(e: vec2<AbstractInt>) -> vec2<AbstractInt>
// op_vec2_constructor(e: vec2<i32>) -> vec2<i32>
// op_vec2_constructor(e: vec2<u32>) -> vec2<u32>
// op_vec2_constructor(e: vec2<f32>) -> vec2<f32>
// op_vec2_constructor(e: vec2<f16>) -> vec2<f16>

// op_vec2_constructor<bool>(e1: bool, e2: bool) -> vec2<bool>
// op_vec2_constructor<i32>(e1: i32, e2: i32) -> vec2<i32>
// op_vec2_constructor<u32>(e1: u32, e2: u32) -> vec2<u32>
// op_vec2_constructor<f32>(e1: f32, e2: f32) -> vec2<f32>
// op_vec2_constructor<f16>(e1: f16, e2: f16) -> vec2<f16>
// op_vec2_constructor(e1: bool, e2: bool) -> vec2<bool>
// op_vec2_constructor(e1: AbstractFloat, e2: AbstractFloat) -> vec2<AbstractFloat>
// op_vec2_constructor(e1: AbstractInt, e2: AbstractInt) -> vec2<AbstractInt>
// op_vec2_constructor(e1: i32, e2: i32) -> vec2<i32>
// op_vec2_constructor(e1: u32, e2: u32) -> vec2<u32>
// op_vec2_constructor(e1: f32, e2: f32) -> vec2<f32>
// op_vec2_constructor(e1: f16, e2: f16) -> vec2<f16>

// // parameterless is handled in Rust code

// op_vec3_constructor<bool>(e: bool) -> vec3<bool>
// op_vec3_constructor<i32>(e: i32) -> vec3<i32>
// op_vec3_constructor<u32>(e: u32) -> vec3<u32>
// op_vec3_constructor<f32>(e: f32) -> vec3<f32>
// op_vec3_constructor<f16>(e: f16) -> vec3<f16>
// op_vec3_constructor(e: bool) -> vec3<bool>
// op_vec3_constructor(e: AbstractFloat) -> vec3<AbstractFloat>
// op_vec3_constructor(e: AbstractInt) -> vec3<AbstractInt>
// op_vec3_constructor(e: i32) -> vec3<i32>
// op_vec3_constructor(e: u32) -> vec3<u32>
// op_vec3_constructor(e: f32) -> vec3<f32>
// op_vec3_constructor(e: f16) -> vec3<f16>

// op_vec3_constructor<bool>(e: vec3<bool>) -> vec3<bool>
// op_vec3_constructor<i32>(e: vec3<i32>) -> vec3<i32>
// op_vec3_constructor<u32>(e: vec3<u32>) -> vec3<u32>
// op_vec3_constructor<f32>(e: vec3<f32>) -> vec3<f32>
// op_vec3_constructor<f16>(e: vec3<f16>) -> vec3<f16>
// op_vec3_constructor(e: vec3<bool>) -> vec3<bool>
// op_vec3_constructor(e: vec3<AbstractFloat>) -> vec3<AbstractFloat>
// op_vec3_constructor(e: vec3<AbstractInt>) -> vec3<AbstractInt>
// op_vec3_constructor(e: vec3<i32>) -> vec3<i32>
// op_vec3_constructor(e: vec3<u32>) -> vec3<u32>
// op_vec3_constructor(e: vec3<f32>) -> vec3<f32>
// op_vec3_constructor(e: vec3<f16>) -> vec3<f16>

// op_vec3_constructor<bool>(e1: bool, e2: bool, e3: bool) -> vec3<bool>
// op_vec3_constructor<i32>(e1: i32, e2: i32, e3: i32) -> vec3<i32>
// op_vec3_constructor<u32>(e1: u32, e2: u32, e3: u32) -> vec3<u32>
// op_vec3_constructor<f32>(e1: f32, e2: f32, e3: f32) -> vec3<f32>
// op_vec3_constructor<f16>(e1: f16, e2: f16, e3: f16) -> vec3<f16>
// op_vec3_constructor(e1: bool, e2: bool, e3: bool) -> vec3<bool>
// op_vec3_constructor(e1: AbstractFloat, e2: AbstractFloat, e3: AbstractFloat) -> vec3<AbstractFloat>
// op_vec3_constructor(e1: AbstractInt, e2: AbstractInt, e3: AbstractInt) -> vec3<AbstractInt>
// op_vec3_constructor(e1: i32, e2: i32, e3: i32) -> vec3<i32>
// op_vec3_constructor(e1: u32, e2: u32, e3: u32) -> vec3<u32>
// op_vec3_constructor(e1: f32, e2: f32, e3: f32) -> vec3<f32>
// op_vec3_constructor(e1: f16, e2: f16, e3: f16) -> vec3<f16>

// op_vec3_constructor<bool>(v1: vec2<bool>, e1: bool) -> vec3<bool>
// op_vec3_constructor<i32>(v1: vec2<i32>, e1: i32) -> vec3<i32>
// op_vec3_constructor<u32>(v1: vec2<u32>, e1: u32) -> vec3<u32>
// op_vec3_constructor<f32>(v1: vec2<f32>, e1: f32) -> vec3<f32>
// op_vec3_constructor<f16>(v1: vec2<f16>, e1: f16) -> vec3<f16>
// op_vec3_constructor(v1: vec2<bool>, e1: bool) -> vec3<bool>
// op_vec3_constructor(v1: vec2<AbstractFloat>, e1: AbstractFloat) -> vec3<AbstractFloat>
// op_vec3_constructor(v1: vec2<AbstractInt>, e1: AbstractInt) -> vec3<AbstractInt>
// op_vec3_constructor(v1: vec2<i32>, e1: i32) -> vec3<i32>
// op_vec3_constructor(v1: vec2<u32>, e1: u32) -> vec3<u32>
// op_vec3_constructor(v1: vec2<f32>, e1: f32) -> vec3<f32>
// op_vec3_constructor(v1: vec2<f16>, e1: f16) -> vec3<f16>

// op_vec3_constructor<bool>(e1: bool, v1: vec2<bool>) -> vec3<bool>
// op_vec3_constructor<i32>(e1: i32, v1: vec2<i32>) -> vec3<i32>
// op_vec3_constructor<u32>(e1: u32, v1: vec2<u32>) -> vec3<u32>
// op_vec3_constructor<f32>(e1: f32, v1: vec2<f32>) -> vec3<f32>
// op_vec3_constructor<f16>(e1: f16, v1: vec2<f16>) -> vec3<f16>
// op_vec3_constructor(e1: bool, v1: vec2<bool>) -> vec3<bool>
// op_vec3_constructor(e1: AbstractFloat, v1: vec2<AbstractFloat>) -> vec3<AbstractFloat>
// op_vec3_constructor(e1: AbstractInt, v1: vec2<AbstractInt>) -> vec3<AbstractInt>
// op_vec3_constructor(e1: i32, v1: vec2<i32>) -> vec3<i32>
// op_vec3_constructor(e1: u32, v1: vec2<u32>) -> vec3<u32>
// op_vec3_constructor(e1: f32, v1: vec2<f32>) -> vec3<f32>
// op_vec3_constructor(e1: f16, v1: vec2<f16>) -> vec3<f16>

// // parameterless is handled in Rust code

// op_vec4_constructor<bool>(e: bool) -> vec4<bool>
// op_vec4_constructor<i32>(e: i32) -> vec4<i32>
// op_vec4_constructor<u32>(e: u32) -> vec4<u32>
// op_vec4_constructor<f32>(e: f32) -> vec4<f32>
// op_vec4_constructor<f16>(e: f16) -> vec4<f16>
// op_vec4_constructor(e: bool) -> vec4<bool>
// op_vec4_constructor(e: AbstractFloat) -> vec4<AbstractFloat>
// op_vec4_constructor(e: AbstractInt) -> vec4<AbstractInt>
// op_vec4_constructor(e: i32) -> vec4<i32>
// op_vec4_constructor(e: u32) -> vec4<u32>
// op_vec4_constructor(e: f32) -> vec4<f32>
// op_vec4_constructor(e: f16) -> vec4<f16>

// op_vec4_constructor<bool>(e: vec4<bool>) -> vec4<bool>
// op_vec4_constructor<i32>(e: vec4<i32>) -> vec4<i32>
// op_vec4_constructor<u32>(e: vec4<u32>) -> vec4<u32>
// op_vec4_constructor<f32>(e: vec4<f32>) -> vec4<f32>
// op_vec4_constructor<f16>(e: vec4<f16>) -> vec4<f16>
// op_vec4_constructor(e: vec4<bool>) -> vec4<bool>
// op_vec4_constructor(e: vec4<AbstractFloat>) -> vec4<AbstractFloat>
// op_vec4_constructor(e: vec4<AbstractInt>) -> vec4<AbstractInt>
// op_vec4_constructor(e: vec4<i32>) -> vec4<i32>
// op_vec4_constructor(e: vec4<u32>) -> vec4<u32>
// op_vec4_constructor(e: vec4<f32>) -> vec4<f32>
// op_vec4_constructor(e: vec4<f16>) -> vec4<f16>

// op_vec4_constructor<bool>(e1: bool, e2: bool, e3: bool, e4: bool) -> vec4<bool>
// op_vec4_constructor<i32>(e1: i32, e2: i32, e3: i32, e4: i32) -> vec4<i32>
// op_vec4_constructor<u32>(e1: u32, e2: u32, e3: u32, e4: u32) -> vec4<u32>
// op_vec4_constructor<f32>(e1: f32, e2: f32, e3: f32, e4: f32) -> vec4<f32>
// op_vec4_constructor<f16>(e1: f16, e2: f16, e3: f16, e4: f16) -> vec4<f16>
// op_vec4_constructor(e1: bool, e2: bool, e3: bool, e4: bool) -> vec4<bool>
// op_vec4_constructor(e1: AbstractFloat, e2: AbstractFloat, e3: AbstractFloat, e4: AbstractFloat) -> vec4<AbstractFloat>
// op_vec4_constructor(e1: AbstractInt, e2: AbstractInt, e3: AbstractInt, e4: AbstractInt) -> vec4<AbstractInt>
// op_vec4_constructor(e1: i32, e2: i32, e3: i32, e4: i32) -> vec4<i32>
// op_vec4_constructor(e1: u32, e2: u32, e3: u32, e4: u32) -> vec4<u32>
// op_vec4_constructor(e1: f32, e2: f32, e3: f32, e4: f32) -> vec4<f32>
// op_vec4_constructor(e1: f16, e2: f16, e3: f16, e4: f16) -> vec4<f16>

// op_vec4_constructor<bool>(e1: bool, v1: vec2<bool>, e2: bool) -> vec4<bool>
// op_vec4_constructor<i32>(e1: i32, v1: vec2<i32>, e2: i32) -> vec4<i32>
// op_vec4_constructor<u32>(e1: u32, v1: vec2<u32>, e2: u32) -> vec4<u32>
// op_vec4_constructor<f32>(e1: f32, v1: vec2<f32>, e2: f32) -> vec4<f32>
// op_vec4_constructor<f16>(e1: f16, v1: vec2<f16>, e2: f16) -> vec4<f16>
// op_vec4_constructor(e1: bool, v1: vec2<bool>, e2: bool) -> vec4<bool>
// op_vec4_constructor(e1: AbstractFloat, v1: vec2<AbstractFloat>, e2: AbstractFloat) -> vec4<AbstractFloat>
// op_vec4_constructor(e1: AbstractInt, v1: vec2<AbstractInt>, e2: AbstractInt) -> vec4<AbstractInt>
// op_vec4_constructor(e1: i32, v1: vec2<i32>, e2: i32) -> vec4<i32>
// op_vec4_constructor(e1: u32, v1: vec2<u32>, e2: u32) -> vec4<u32>
// op_vec4_constructor(e1: f32, v1: vec2<f32>, e2: f32) -> vec4<f32>
// op_vec4_constructor(e1: f16, v1: vec2<f16>, e2: f16) -> vec4<f16>

// op_vec4_constructor<bool>(e1: bool, e2: bool, v1: vec2<bool>) -> vec4<bool>
// op_vec4_constructor<i32>(e1: i32, e2: i32, v1: vec2<i32>) -> vec4<i32>
// op_vec4_constructor<u32>(e1: u32, e2: u32, v1: vec2<u32>) -> vec4<u32>
// op_vec4_constructor<f32>(e1: f32, e2: f32, v1: vec2<f32>) -> vec4<f32>
// op_vec4_constructor<f16>(e1: f16, e2: f16, v1: vec2<f16>) -> vec4<f16>
// op_vec4_constructor(e1: bool, e2: bool, v1: vec2<bool>) -> vec4<bool>
// op_vec4_constructor(e1: AbstractFloat, e2: AbstractFloat, v1: vec2<AbstractFloat>) -> vec4<AbstractFloat>
// op_vec4_constructor(e1: AbstractInt, e2: AbstractInt, v1: vec2<AbstractInt>) -> vec4<AbstractInt>
// op_vec4_constructor(e1: i32, e2: i32, v1: vec2<i32>) -> vec4<i32>
// op_vec4_constructor(e1: u32, e2: u32, v1: vec2<u32>) -> vec4<u32>
// op_vec4_constructor(e1: f32, e2: f32, v1: vec2<f32>) -> vec4<f32>
// op_vec4_constructor(e1: f16, e2: f16, v1: vec2<f16>) -> vec4<f16>

// op_vec4_constructor<bool>(v1: vec2<bool>, v2: vec2<bool>) -> vec4<bool>
// op_vec4_constructor<i32>(v1: vec2<i32>, v2: vec2<i32>) -> vec4<i32>
// op_vec4_constructor<u32>(v1: vec2<u32>, v2: vec2<u32>) -> vec4<u32>
// op_vec4_constructor<f32>(v1: vec2<f32>, v2: vec2<f32>) -> vec4<f32>
// op_vec4_constructor<f16>(v1: vec2<f16>, v2: vec2<f16>) -> vec4<f16>
// op_vec4_constructor(v1: vec2<bool>, v2: vec2<bool>) -> vec4<bool>
// op_vec4_constructor(v1: vec2<AbstractFloat>, v2: vec2<AbstractFloat>) -> vec4<AbstractFloat>
// op_vec4_constructor(v1: vec2<AbstractInt>, v2: vec2<AbstractInt>) -> vec4<AbstractInt>
// op_vec4_constructor(v1: vec2<i32>, v2: vec2<i32>) -> vec4<i32>
// op_vec4_constructor(v1: vec2<u32>, v2: vec2<u32>) -> vec4<u32>
// op_vec4_constructor(v1: vec2<f32>, v2: vec2<f32>) -> vec4<f32>
// op_vec4_constructor(v1: vec2<f16>, v2: vec2<f16>) -> vec4<f16>

// op_vec4_constructor<bool>(v1: vec2<bool>, e1: bool, e2: bool) -> vec4<bool>
// op_vec4_constructor<i32>(v1: vec2<i32>, e1: i32, e2: i32) -> vec4<i32>
// op_vec4_constructor<u32>(v1: vec2<u32>, e1: u32, e2: u32) -> vec4<u32>
// op_vec4_constructor<f32>(v1: vec2<f32>, e1: f32, e2: f32) -> vec4<f32>
// op_vec4_constructor<f16>(v1: vec2<f16>, e1: f16, e2: f16) -> vec4<f16>
// op_vec4_constructor(v1: vec2<bool>, e1: bool, e2: bool) -> vec4<bool>
// op_vec4_constructor(v1: vec2<AbstractFloat>, e1: AbstractFloat, e2: AbstractFloat) -> vec4<AbstractFloat>
// op_vec4_constructor(v1: vec2<AbstractInt>, e1: AbstractInt, e2: AbstractInt) -> vec4<AbstractInt>
// op_vec4_constructor(v1: vec2<i32>, e1: i32, e2: i32) -> vec4<i32>
// op_vec4_constructor(v1: vec2<u32>, e1: u32, e2: u32) -> vec4<u32>
// op_vec4_constructor(v1: vec2<f32>, e1: f32, e2: f32) -> vec4<f32>
// op_vec4_constructor(v1: vec2<f16>, e1: f16, e2: f16) -> vec4<f16>

// op_vec4_constructor<bool>(v1: vec3<bool>, e1: bool) -> vec4<bool>
// op_vec4_constructor<i32>(v1: vec3<i32>, e1: i32) -> vec4<i32>
// op_vec4_constructor<u32>(v1: vec3<u32>, e1: u32) -> vec4<u32>
// op_vec4_constructor<f32>(v1: vec3<f32>, e1: f32) -> vec4<f32>
// op_vec4_constructor<f16>(v1: vec3<f16>, e1: f16) -> vec4<f16>
// op_vec4_constructor(v1: vec3<bool>, e1: bool) -> vec4<bool>
// op_vec4_constructor(v1: vec3<AbstractFloat>, e1: AbstractFloat) -> vec4<AbstractFloat>
// op_vec4_constructor(v1: vec3<AbstractInt>, e1: AbstractInt) -> vec4<AbstractInt>
// op_vec4_constructor(v1: vec3<i32>, e1: i32) -> vec4<i32>
// op_vec4_constructor(v1: vec3<u32>, e1: u32) -> vec4<u32>
// op_vec4_constructor(v1: vec3<f32>, e1: f32) -> vec4<f32>
// op_vec4_constructor(v1: vec3<f16>, e1: f16) -> vec4<f16>

// op_vec4_constructor<bool>(e1: bool, v1: vec3<bool>) -> vec4<bool>
// op_vec4_constructor<i32>(e1: i32, v1: vec3<i32>) -> vec4<i32>
// op_vec4_constructor<u32>(e1: u32, v1: vec3<u32>) -> vec4<u32>
// op_vec4_constructor<f32>(e1: f32, v1: vec3<f32>) -> vec4<f32>
// op_vec4_constructor<f16>(e1: f16, v1: vec3<f16>) -> vec4<f16>
// op_vec4_constructor(e1: bool, v1: vec3<bool>) -> vec4<bool>
// op_vec4_constructor(e1: AbstractFloat, v1: vec3<AbstractFloat>) -> vec4<AbstractFloat>
// op_vec4_constructor(e1: AbstractInt, v1: vec3<AbstractInt>) -> vec4<AbstractInt>
// op_vec4_constructor(e1: i32, v1: vec3<i32>) -> vec4<i32>
// op_vec4_constructor(e1: u32, v1: vec3<u32>) -> vec4<u32>
// op_vec4_constructor(e1: f32, v1: vec3<f32>) -> vec4<f32>
// op_vec4_constructor(e1: f16, v1: vec3<f16>) -> vec4<f16>

#[test]
fn aliases() {
    check_infer(
        "
fn f() {
    let _mat2x2f = mat2x2f();
    let _mat2x3f = mat2x3f();
    let _mat2x4f = mat2x4f();
    let _mat3x2f = mat3x2f();
    let _mat3x3f = mat3x3f();
    let _mat3x4f = mat3x4f();
    let _mat4x2f = mat4x2f();
    let _mat4x3f = mat4x3f();
    let _mat4x4f = mat4x4f();

    let _mat2x2h = mat2x2h();
    let _mat2x3h = mat2x3h();
    let _mat2x4h = mat2x4h();
    let _mat3x2h = mat3x2h();
    let _mat3x3h = mat3x3h();
    let _mat3x4h = mat3x4h();
    let _mat4x2h = mat4x2h();
    let _mat4x3h = mat4x3h();
    let _mat4x4h = mat4x4h();
}
",
        expect![[r#"
            17..25 '_mat2x2f': mat2x2<f32>
            28..37 'mat2x2f()': mat2x2<f32>
            47..55 '_mat2x3f': mat2x3<f32>
            58..67 'mat2x3f()': mat2x3<f32>
            77..85 '_mat2x4f': mat2x4<f32>
            88..97 'mat2x4f()': mat2x4<f32>
            107..115 '_mat3x2f': mat3x2<f32>
            118..127 'mat3x2f()': mat3x2<f32>
            137..145 '_mat3x3f': mat3x3<f32>
            148..157 'mat3x3f()': mat3x3<f32>
            167..175 '_mat3x4f': mat3x4<f32>
            178..187 'mat3x4f()': mat3x4<f32>
            197..205 '_mat4x2f': mat4x2<f32>
            208..217 'mat4x2f()': mat4x2<f32>
            227..235 '_mat4x3f': mat4x3<f32>
            238..247 'mat4x3f()': mat4x3<f32>
            257..265 '_mat4x4f': mat4x4<f32>
            268..277 'mat4x4f()': mat4x4<f32>
            288..296 '_mat2x2h': mat2x2<f16>
            299..308 'mat2x2h()': mat2x2<f16>
            318..326 '_mat2x3h': mat2x3<f16>
            329..338 'mat2x3h()': mat2x3<f16>
            348..356 '_mat2x4h': mat2x4<f16>
            359..368 'mat2x4h()': mat2x4<f16>
            378..386 '_mat3x2h': mat3x2<f16>
            389..398 'mat3x2h()': mat3x2<f16>
            408..416 '_mat3x3h': mat3x3<f16>
            419..428 'mat3x3h()': mat3x3<f16>
            438..446 '_mat3x4h': mat3x4<f16>
            449..458 'mat3x4h()': mat3x4<f16>
            468..476 '_mat4x2h': mat4x2<f16>
            479..488 'mat4x2h()': mat4x2<f16>
            498..506 '_mat4x3h': mat4x3<f16>
            509..518 'mat4x3h()': mat4x3<f16>
            528..536 '_mat4x4h': mat4x4<f16>
            539..548 'mat4x4h()': mat4x4<f16>
        "#]],
    );
}

#[test]
fn arrays() {
    check_infer(
        "
var texture_array: array<texture_2d<f32>>;
var texture_array_unbounded: binding_array<texture_2d<f32>, 1>;

fn f() {
    let _array = array(1);
    let _binding_array = binding_array(1);
}
",
        expect![[r#"
            4..17 'texture_array': ref<handle, array<texture_2d<f32>>, read>
            47..70 'textur...ounded': ref<handle, binding_array<texture_2d<f32>, 1>, read>
            125..131 '_array': array<i32, 1>
            134..142 'array(1)': array<integer, 1>
            140..141 '1': integer
            152..166 '_binding_array': array<i32, 1>
            169..185 'bindin...ray(1)': array<integer, 1>
            183..184 '1': integer
        "#]],
    );
}
