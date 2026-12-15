#![expect(clippy::too_many_lines, reason = "snapshot test data")]

use expect_test::expect;

use crate::tests::check_infer;

#[test]
fn bitcast_16() {
    check_infer(
        "
enable f16;
fn foo() {
    let f16_f16 = bitcast<f16>(f16());
}
",
        expect![[r#"
            31..38 'f16_f16': f16
            41..60 'bitcas...f16())': f16
            54..59 'f16()': f16
        "#]],
    );
}

#[test]
fn bitcast_32() {
    check_infer(
        "
enable f16;
fn foo() {
    let i32_i32 = bitcast<i32>(i32());
    let u32_u32 = bitcast<u32>(u32());
    let f32_f32 = bitcast<f32>(f32());
    let i32_u32 = bitcast<i32>(u32());
    let i32_f32 = bitcast<i32>(f32());
    let u32_i32 = bitcast<u32>(i32());
    let u32_f32 = bitcast<u32>(f32());
    let f32_i32 = bitcast<f32>(i32());
    let f32_u32 = bitcast<f32>(u32());

    let i32_vec2h = bitcast<i32>(vec2h());
    let u32_vec2h = bitcast<u32>(vec2h());
    let f32_vec2h = bitcast<f32>(vec2h());

    let vec2h_i32 = bitcast<vec2h>(i32());
    let vec2h_u32 = bitcast<vec2h>(u32());
    let vec2h_f32 = bitcast<vec2h>(f32());
}
",
        expect![[r#"
            31..38 'i32_i32': i32
            41..60 'bitcas...i32())': i32
            54..59 'i32()': i32
            70..77 'u32_u32': u32
            80..99 'bitcas...u32())': u32
            93..98 'u32()': u32
            109..116 'f32_f32': f32
            119..138 'bitcas...f32())': f32
            132..137 'f32()': f32
            148..155 'i32_u32': i32
            158..177 'bitcas...u32())': i32
            171..176 'u32()': u32
            187..194 'i32_f32': i32
            197..216 'bitcas...f32())': i32
            210..215 'f32()': f32
            226..233 'u32_i32': u32
            236..255 'bitcas...i32())': u32
            249..254 'i32()': i32
            265..272 'u32_f32': u32
            275..294 'bitcas...f32())': u32
            288..293 'f32()': f32
            304..311 'f32_i32': f32
            314..333 'bitcas...i32())': f32
            327..332 'i32()': i32
            343..350 'f32_u32': f32
            353..372 'bitcas...u32())': f32
            366..371 'u32()': u32
            383..392 'i32_vec2h': i32
            395..416 'bitcas...c2h())': i32
            408..415 'vec2h()': vec2<f16>
            426..435 'u32_vec2h': u32
            438..459 'bitcas...c2h())': u32
            451..458 'vec2h()': vec2<f16>
            469..478 'f32_vec2h': f32
            481..502 'bitcas...c2h())': f32
            494..501 'vec2h()': vec2<f16>
            513..522 'vec2h_i32': vec2<f16>
            525..546 'bitcas...i32())': vec2<f16>
            540..545 'i32()': i32
            556..565 'vec2h_u32': vec2<f16>
            568..589 'bitcas...u32())': vec2<f16>
            583..588 'u32()': u32
            599..608 'vec2h_f32': vec2<f16>
            611..632 'bitcas...f32())': vec2<f16>
            626..631 'f32()': f32
        "#]],
    );
}

#[test]
fn bitcast_N() {
    check_infer(
        "
enable f16, wgpu_int64;
fn foo() {
    let vec2i_vec2i = bitcast<vec2i>(vec2i());
    let vec3i_vec3i = bitcast<vec3i>(vec3i());
    let vec4i_vec4i = bitcast<vec4i>(vec4i());
    let vec2u_vec2u = bitcast<vec2u>(vec2u());
    let vec3u_vec3u = bitcast<vec3u>(vec3u());
    let vec4u_vec4u = bitcast<vec4u>(vec4u());
    let vec2f_vec2f = bitcast<vec2f>(vec2f());
    let vec3f_vec3f = bitcast<vec3f>(vec3f());
    let vec4f_vec4f = bitcast<vec4f>(vec4f());
    let vec2h_vec2h = bitcast<vec2h>(vec2h());
    let vec3h_vec3h = bitcast<vec3h>(vec3h());
    let vec4h_vec4h = bitcast<vec4h>(vec4h());
    let vec2u64_vec2u64 = bitcast<vec2<u64>>(vec2<u64>());
    let vec3u64_vec3u64 = bitcast<vec3<u64>>(vec3<u64>());
    let vec4u64_vec4u64 = bitcast<vec4<u64>>(vec4<u64>());
    let vec2i64_vec2i64 = bitcast<vec2<i64>>(vec2<i64>());
    let vec3i64_vec3i64 = bitcast<vec3<i64>>(vec3<i64>());
    let vec4i64_vec4i64 = bitcast<vec4<i64>>(vec4<i64>());
    let vec2i_vec2u = bitcast<vec2i>(vec2u());
    let vec3i_vec3u = bitcast<vec3i>(vec3u());
    let vec4i_vec4u = bitcast<vec4i>(vec4u());
    let vec2i_vec2f = bitcast<vec2i>(vec2f());
    let vec3i_vec3f = bitcast<vec3i>(vec3f());
    let vec4i_vec4f = bitcast<vec4i>(vec4f());
    let vec2u_vec2i = bitcast<vec2u>(vec2i());
    let vec3u_vec3i = bitcast<vec3u>(vec3i());
    let vec4u_vec4i = bitcast<vec4u>(vec4i());
    let vec2u_vec2f = bitcast<vec2u>(vec2f());
    let vec3u_vec3f = bitcast<vec3u>(vec3f());
    let vec4u_vec4f = bitcast<vec4u>(vec4f());
    let vec2f_vec2i = bitcast<vec2f>(vec2i());
    let vec3f_vec3i = bitcast<vec3f>(vec3i());
    let vec4f_vec4i = bitcast<vec4f>(vec4i());
    let vec2f_vec2u = bitcast<vec2f>(vec2u());
    let vec3f_vec3u = bitcast<vec3f>(vec3u());
    let vec4f_vec4u = bitcast<vec4f>(vec4u());
    let vec2i64_vec2u64 = bitcast<vec2<i64>>(vec2<u64>());
    let vec3i64_vec3u64 = bitcast<vec3<i64>>(vec3<u64>());
    let vec4i64_vec4u64 = bitcast<vec4<i64>>(vec4<u64>());
    let vec2u64_vec2i64 = bitcast<vec2<u64>>(vec2<i64>());
    let vec3u64_vec3i64 = bitcast<vec3<u64>>(vec3<i64>());
    let vec4u64_vec4i64 = bitcast<vec4<u64>>(vec4<i64>());
}
",
        expect![[r#"
            43..54 'vec2i_vec2i': vec2<i32>
            57..80 'bitcas...c2i())': vec2<i32>
            72..79 'vec2i()': vec2<i32>
            90..101 'vec3i_vec3i': vec3<i32>
            104..127 'bitcas...c3i())': vec3<i32>
            119..126 'vec3i()': vec3<i32>
            137..148 'vec4i_vec4i': vec4<i32>
            151..174 'bitcas...c4i())': vec4<i32>
            166..173 'vec4i()': vec4<i32>
            184..195 'vec2u_vec2u': vec2<u32>
            198..221 'bitcas...c2u())': vec2<u32>
            213..220 'vec2u()': vec2<u32>
            231..242 'vec3u_vec3u': vec3<u32>
            245..268 'bitcas...c3u())': vec3<u32>
            260..267 'vec3u()': vec3<u32>
            278..289 'vec4u_vec4u': vec4<u32>
            292..315 'bitcas...c4u())': vec4<u32>
            307..314 'vec4u()': vec4<u32>
            325..336 'vec2f_vec2f': vec2<f32>
            339..362 'bitcas...c2f())': vec2<f32>
            354..361 'vec2f()': vec2<f32>
            372..383 'vec3f_vec3f': vec3<f32>
            386..409 'bitcas...c3f())': vec3<f32>
            401..408 'vec3f()': vec3<f32>
            419..430 'vec4f_vec4f': vec4<f32>
            433..456 'bitcas...c4f())': vec4<f32>
            448..455 'vec4f()': vec4<f32>
            466..477 'vec2h_vec2h': vec2<f16>
            480..503 'bitcas...c2h())': vec2<f16>
            495..502 'vec2h()': vec2<f16>
            513..524 'vec3h_vec3h': vec3<f16>
            527..550 'bitcas...c3h())': vec3<f16>
            542..549 'vec3h()': vec3<f16>
            560..571 'vec4h_vec4h': vec4<f16>
            574..597 'bitcas...c4h())': vec4<f16>
            589..596 'vec4h()': vec4<f16>
            607..622 'vec2u64_vec2u64': vec2<u64>
            625..656 'bitcas...64>())': vec2<u64>
            644..655 'vec2<u64>()': vec2<u64>
            666..681 'vec3u64_vec3u64': vec3<u64>
            684..715 'bitcas...64>())': vec3<u64>
            703..714 'vec3<u64>()': vec3<u64>
            725..740 'vec4u64_vec4u64': vec4<u64>
            743..774 'bitcas...64>())': vec4<u64>
            762..773 'vec4<u64>()': vec4<u64>
            784..799 'vec2i64_vec2i64': vec2<i64>
            802..833 'bitcas...64>())': vec2<i64>
            821..832 'vec2<i64>()': vec2<i64>
            843..858 'vec3i64_vec3i64': vec3<i64>
            861..892 'bitcas...64>())': vec3<i64>
            880..891 'vec3<i64>()': vec3<i64>
            902..917 'vec4i64_vec4i64': vec4<i64>
            920..951 'bitcas...64>())': vec4<i64>
            939..950 'vec4<i64>()': vec4<i64>
            961..972 'vec2i_vec2u': vec2<i32>
            975..998 'bitcas...c2u())': vec2<i32>
            990..997 'vec2u()': vec2<u32>
            1008..1019 'vec3i_vec3u': vec3<i32>
            1022..1045 'bitcas...c3u())': vec3<i32>
            1037..1044 'vec3u()': vec3<u32>
            1055..1066 'vec4i_vec4u': vec4<i32>
            1069..1092 'bitcas...c4u())': vec4<i32>
            1084..1091 'vec4u()': vec4<u32>
            1102..1113 'vec2i_vec2f': vec2<i32>
            1116..1139 'bitcas...c2f())': vec2<i32>
            1131..1138 'vec2f()': vec2<f32>
            1149..1160 'vec3i_vec3f': vec3<i32>
            1163..1186 'bitcas...c3f())': vec3<i32>
            1178..1185 'vec3f()': vec3<f32>
            1196..1207 'vec4i_vec4f': vec4<i32>
            1210..1233 'bitcas...c4f())': vec4<i32>
            1225..1232 'vec4f()': vec4<f32>
            1243..1254 'vec2u_vec2i': vec2<u32>
            1257..1280 'bitcas...c2i())': vec2<u32>
            1272..1279 'vec2i()': vec2<i32>
            1290..1301 'vec3u_vec3i': vec3<u32>
            1304..1327 'bitcas...c3i())': vec3<u32>
            1319..1326 'vec3i()': vec3<i32>
            1337..1348 'vec4u_vec4i': vec4<u32>
            1351..1374 'bitcas...c4i())': vec4<u32>
            1366..1373 'vec4i()': vec4<i32>
            1384..1395 'vec2u_vec2f': vec2<u32>
            1398..1421 'bitcas...c2f())': vec2<u32>
            1413..1420 'vec2f()': vec2<f32>
            1431..1442 'vec3u_vec3f': vec3<u32>
            1445..1468 'bitcas...c3f())': vec3<u32>
            1460..1467 'vec3f()': vec3<f32>
            1478..1489 'vec4u_vec4f': vec4<u32>
            1492..1515 'bitcas...c4f())': vec4<u32>
            1507..1514 'vec4f()': vec4<f32>
            1525..1536 'vec2f_vec2i': vec2<f32>
            1539..1562 'bitcas...c2i())': vec2<f32>
            1554..1561 'vec2i()': vec2<i32>
            1572..1583 'vec3f_vec3i': vec3<f32>
            1586..1609 'bitcas...c3i())': vec3<f32>
            1601..1608 'vec3i()': vec3<i32>
            1619..1630 'vec4f_vec4i': vec4<f32>
            1633..1656 'bitcas...c4i())': vec4<f32>
            1648..1655 'vec4i()': vec4<i32>
            1666..1677 'vec2f_vec2u': vec2<f32>
            1680..1703 'bitcas...c2u())': vec2<f32>
            1695..1702 'vec2u()': vec2<u32>
            1713..1724 'vec3f_vec3u': vec3<f32>
            1727..1750 'bitcas...c3u())': vec3<f32>
            1742..1749 'vec3u()': vec3<u32>
            1760..1771 'vec4f_vec4u': vec4<f32>
            1774..1797 'bitcas...c4u())': vec4<f32>
            1789..1796 'vec4u()': vec4<u32>
            1807..1822 'vec2i64_vec2u64': vec2<i64>
            1825..1856 'bitcas...64>())': vec2<i64>
            1844..1855 'vec2<u64>()': vec2<u64>
            1866..1881 'vec3i64_vec3u64': vec3<i64>
            1884..1915 'bitcas...64>())': vec3<i64>
            1903..1914 'vec3<u64>()': vec3<u64>
            1925..1940 'vec4i64_vec4u64': vec4<i64>
            1943..1974 'bitcas...64>())': vec4<i64>
            1962..1973 'vec4<u64>()': vec4<u64>
            1984..1999 'vec2u64_vec2i64': vec2<u64>
            2002..2033 'bitcas...64>())': vec2<u64>
            2021..2032 'vec2<i64>()': vec2<i64>
            2043..2058 'vec3u64_vec3i64': vec3<u64>
            2061..2092 'bitcas...64>())': vec3<u64>
            2080..2091 'vec3<i64>()': vec3<i64>
            2102..2117 'vec4u64_vec4i64': vec4<u64>
            2120..2151 'bitcas...64>())': vec4<u64>
            2139..2150 'vec4<i64>()': vec4<i64>
        "#]],
    );
}

#[test]
fn bitcast_64() {
    check_infer(
        "
enable f16, wgpu_int64;
fn foo() {
    let u64_u64 = bitcast<u64>(u64());
    let i64_i64 = bitcast<i64>(i64());
    let i64_u64 = bitcast<i64>(u64());
    let u64_i64 = bitcast<u64>(i64());

    let vec2i_i64 = bitcast<vec2i>(i64());
    let vec2u_i64 = bitcast<vec2u>(i64());
    let vec2f_i64 = bitcast<vec2f>(i64());
    let vec2i_u64 = bitcast<vec2i>(u64());
    let vec2u_u64 = bitcast<vec2u>(u64());
    let vec2f_u64 = bitcast<vec2f>(u64());

    let i64_vec2i = bitcast<i64>(vec2i());
    let i64_vec2u = bitcast<i64>(vec2u());
    let i64_vec2f = bitcast<i64>(vec2f());
    let i64_vec4h = bitcast<i64>(vec4h());
    let u64_vec2i = bitcast<u64>(vec2i());
    let u64_vec2u = bitcast<u64>(vec2u());
    let u64_vec2f = bitcast<u64>(vec2f());
    let u64_vec4h = bitcast<u64>(vec4h());

    let vec2i_vec4h = bitcast<vec2i>(vec4h());
    let vec2u_vec4h = bitcast<vec2u>(vec4h());
    let vec2f_vec4h = bitcast<vec2f>(vec4h());
    let vec4h_vec2i = bitcast<vec4h>(vec2i());
    let vec4h_vec2u = bitcast<vec4h>(vec2u());
    let vec4h_vec2f = bitcast<vec4h>(vec2f());

    let vec4h_i64 = bitcast<vec4h>(i64());
    let vec4h_u64 = bitcast<vec4h>(u64());
}
",
        expect![[r#"
            43..50 'u64_u64': u64
            53..72 'bitcas...u64())': u64
            66..71 'u64()': u64
            82..89 'i64_i64': i64
            92..111 'bitcas...i64())': i64
            105..110 'i64()': i64
            121..128 'i64_u64': i64
            131..150 'bitcas...u64())': i64
            144..149 'u64()': u64
            160..167 'u64_i64': u64
            170..189 'bitcas...i64())': u64
            183..188 'i64()': i64
            200..209 'vec2i_i64': vec2<i32>
            212..233 'bitcas...i64())': vec2<i32>
            227..232 'i64()': i64
            243..252 'vec2u_i64': vec2<u32>
            255..276 'bitcas...i64())': vec2<u32>
            270..275 'i64()': i64
            286..295 'vec2f_i64': vec2<f32>
            298..319 'bitcas...i64())': vec2<f32>
            313..318 'i64()': i64
            329..338 'vec2i_u64': vec2<i32>
            341..362 'bitcas...u64())': vec2<i32>
            356..361 'u64()': u64
            372..381 'vec2u_u64': vec2<u32>
            384..405 'bitcas...u64())': vec2<u32>
            399..404 'u64()': u64
            415..424 'vec2f_u64': vec2<f32>
            427..448 'bitcas...u64())': vec2<f32>
            442..447 'u64()': u64
            459..468 'i64_vec2i': i64
            471..492 'bitcas...c2i())': i64
            484..491 'vec2i()': vec2<i32>
            502..511 'i64_vec2u': i64
            514..535 'bitcas...c2u())': i64
            527..534 'vec2u()': vec2<u32>
            545..554 'i64_vec2f': i64
            557..578 'bitcas...c2f())': i64
            570..577 'vec2f()': vec2<f32>
            588..597 'i64_vec4h': i64
            600..621 'bitcas...c4h())': i64
            613..620 'vec4h()': vec4<f16>
            631..640 'u64_vec2i': u64
            643..664 'bitcas...c2i())': u64
            656..663 'vec2i()': vec2<i32>
            674..683 'u64_vec2u': u64
            686..707 'bitcas...c2u())': u64
            699..706 'vec2u()': vec2<u32>
            717..726 'u64_vec2f': u64
            729..750 'bitcas...c2f())': u64
            742..749 'vec2f()': vec2<f32>
            760..769 'u64_vec4h': u64
            772..793 'bitcas...c4h())': u64
            785..792 'vec4h()': vec4<f16>
            804..815 'vec2i_vec4h': vec2<i32>
            818..841 'bitcas...c4h())': vec2<i32>
            833..840 'vec4h()': vec4<f16>
            851..862 'vec2u_vec4h': vec2<u32>
            865..888 'bitcas...c4h())': vec2<u32>
            880..887 'vec4h()': vec4<f16>
            898..909 'vec2f_vec4h': vec2<f32>
            912..935 'bitcas...c4h())': vec2<f32>
            927..934 'vec4h()': vec4<f16>
            945..956 'vec4h_vec2i': vec4<f16>
            959..982 'bitcas...c2i())': vec4<f16>
            974..981 'vec2i()': vec2<i32>
            992..1003 'vec4h_vec2u': vec4<f16>
            1006..1029 'bitcas...c2u())': vec4<f16>
            1021..1028 'vec2u()': vec2<u32>
            1039..1050 'vec4h_vec2f': vec4<f16>
            1053..1076 'bitcas...c2f())': vec4<f16>
            1068..1075 'vec2f()': vec2<f32>
            1087..1096 'vec4h_i64': vec4<f16>
            1099..1120 'bitcas...i64())': vec4<f16>
            1114..1119 'i64()': i64
            1130..1139 'vec4h_u64': vec4<f16>
            1142..1163 'bitcas...u64())': vec4<f16>
            1157..1162 'u64()': u64
        "#]],
    );
}

#[test]
fn bitcast_concretization() {
    check_infer(
        "
enable wgpu_int64;
fn foo() {
    let u32_abstract_int = bitcast<u32>(1);
    let vec2u_vec2_abstract_int = bitcast<vec2u>(vec2(1));
    let vec3u_vec3_abstract_int = bitcast<vec3u>(vec3(1));
    let vec4u_vec4_abstract_int = bitcast<vec4u>(vec4(1));

    // let u64_abstract_int = bitcast<u64>(1);
    // let vec2u64_vec2_abstract_int = bitcast<vec2<u64>>(vec2(1));
    // let vec3u64_vec3_abstract_int = bitcast<vec3<u64>>(vec3(1));
    // let vec4u64_vec4_abstract_int = bitcast<vec4<u64>>(vec4(1));
}
",
        expect![[r#"
            38..54 'u32_ab...ct_int': u32
            57..72 'bitcast<u32>(1)': u32
            70..71 '1': integer
            82..105 'vec2u_...ct_int': vec2<u32>
            108..131 'bitcas...c2(1))': vec2<u32>
            123..130 'vec2(1)': vec2<integer>
            128..129 '1': integer
            141..164 'vec3u_...ct_int': vec3<u32>
            167..190 'bitcas...c3(1))': vec3<u32>
            182..189 'vec3(1)': vec3<integer>
            187..188 '1': integer
            200..223 'vec4u_...ct_int': vec4<u32>
            226..249 'bitcas...c4(1))': vec4<u32>
            241..248 'vec4(1)': vec4<integer>
            246..247 '1': integer
        "#]],
    );
}

#[test]
fn bitcast_128() {
    check_infer(
        "
enable wgpu_int64;
fn foo() {
    let vec2i64_vec4i = bitcast<vec2<i64>>(vec4i());
    let vec2i64_vec4u = bitcast<vec2<i64>>(vec4u());
    let vec2i64_vec4f = bitcast<vec2<i64>>(vec4f());
    let vec2u64_vec4i = bitcast<vec2<u64>>(vec4i());
    let vec2u64_vec4u = bitcast<vec2<u64>>(vec4u());
    let vec2u64_vec4f = bitcast<vec2<u64>>(vec4f());

    let vec4i_vec2i64 = bitcast<vec4i>(vec2<i64>());
    let vec4u_vec2i64 = bitcast<vec4u>(vec2<i64>());
    let vec4f_vec2i64 = bitcast<vec4f>(vec2<i64>());
    let vec4i_vec2u64 = bitcast<vec4i>(vec2<u64>());
    let vec4u_vec2u64 = bitcast<vec4u>(vec2<u64>());
    let vec4f_vec2u64 = bitcast<vec4f>(vec2<u64>());
}
",
        expect![[r#"
            38..51 'vec2i64_vec4i': vec2<i64>
            54..81 'bitcas...c4i())': vec2<i64>
            73..80 'vec4i()': vec4<i32>
            91..104 'vec2i64_vec4u': vec2<i64>
            107..134 'bitcas...c4u())': vec2<i64>
            126..133 'vec4u()': vec4<u32>
            144..157 'vec2i64_vec4f': vec2<i64>
            160..187 'bitcas...c4f())': vec2<i64>
            179..186 'vec4f()': vec4<f32>
            197..210 'vec2u64_vec4i': vec2<u64>
            213..240 'bitcas...c4i())': vec2<u64>
            232..239 'vec4i()': vec4<i32>
            250..263 'vec2u64_vec4u': vec2<u64>
            266..293 'bitcas...c4u())': vec2<u64>
            285..292 'vec4u()': vec4<u32>
            303..316 'vec2u64_vec4f': vec2<u64>
            319..346 'bitcas...c4f())': vec2<u64>
            338..345 'vec4f()': vec4<f32>
            357..370 'vec4i_vec2i64': vec4<i32>
            373..400 'bitcas...64>())': vec4<i32>
            388..399 'vec2<i64>()': vec2<i64>
            410..423 'vec4u_vec2i64': vec4<u32>
            426..453 'bitcas...64>())': vec4<u32>
            441..452 'vec2<i64>()': vec2<i64>
            463..476 'vec4f_vec2i64': vec4<f32>
            479..506 'bitcas...64>())': vec4<f32>
            494..505 'vec2<i64>()': vec2<i64>
            516..529 'vec4i_vec2u64': vec4<i32>
            532..559 'bitcas...64>())': vec4<i32>
            547..558 'vec2<u64>()': vec2<u64>
            569..582 'vec4u_vec2u64': vec4<u32>
            585..612 'bitcas...64>())': vec4<u32>
            600..611 'vec2<u64>()': vec2<u64>
            622..635 'vec4f_vec2u64': vec4<f32>
            638..665 'bitcas...64>())': vec4<f32>
            653..664 'vec2<u64>()': vec2<u64>
        "#]],
    );
}
