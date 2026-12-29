use expect_test::expect;

use crate::tests::check_infer;

#[test]
fn arrayLength() {
    check_infer(
        "
struct S {
    data: array<vec4<f32>>,
};

@group(0) @binding(0)
var<storage, read> storage_read: S;

@group(0) @binding(1)
var<storage, read_write> storage_rw: S;

fn f() {
    let runtime_readonly = arrayLength(&storage_read.data);
    let runtime_readwrite = arrayLength(&storage_rw.data);

    // let uniform_view = bufferView<S>(0);
    // let from_buffer_view = arrayLength(&uniform_view.data);

    // let workgroup_view = bufferArrayView<S>(0);
    // let from_buffer_array_view = arrayLength(&workgroup_view.data);
}
",
        expect![[r#"
            65..100 'storage_read': ref<storage, S, read>
            50..51 '0': integer
            62..63 '0': integer
            124..163 'storage_rw': ref<storage, S, read_write>
            109..110 '0': integer
            121..122 '1': integer
            182..198 'runtim...adonly': u32
            201..232 'arrayL....data)': u32
            213..231 '&stora...d.data': ptr<storage, array<vec4<f32>>, read>
            214..226 'storage_read': ref<storage, S, read>
            214..231 'storag...d.data': ref<storage, array<vec4<f32>>, read>
            242..259 'runtim...dwrite': u32
            262..291 'arrayL....data)': u32
            274..290 '&stora...w.data': ptr<storage, array<vec4<f32>>, read_write>
            275..285 'storage_rw': ref<storage, S, read_write>
            275..290 'storage_rw.data': ref<storage, array<vec4<f32>>, read_write>
        "#]],
    );
}
