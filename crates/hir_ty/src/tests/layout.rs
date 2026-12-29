use std::fmt::{Display, Write as _};

use base_db::EditionedFileId;
use expect_test::{Expect, expect};
use hir_def::{db::ModuleDefinitionId, item_scope::ItemScope, signature::StructSignature};
use test_fixture::WithFixture as _;
use wgsl_types::syntax::AddressSpace;

use crate::{
    infer::StructInference,
    layout::StructLayout,
    test_db::TestDatabase,
    tests::text_range_start,
    ty::pretty::{TypeVerbosity, pretty_type_with_verbosity},
};

#[expect(clippy::needless_pass_by_value, reason = "Matches expect! macro")]
fn check_layout(
    wa_fixture: &str,
    expect: Expect,
) {
    let (db, file_id) = TestDatabase::with_single_file(wa_fixture);
    let mut buffer = String::new();
    LayoutPrinter::new(&db, EditionedFileId::from_file(&db, file_id.file_id(&db)))
        .infer_layout(&mut buffer);
    buffer.truncate(buffer.trim_end().len());
    buffer.push('\n');
    expect.assert_eq(&buffer);
}

struct LayoutPrinter<'db> {
    db: &'db TestDatabase,
    file_id: EditionedFileId,
}

impl<'db> LayoutPrinter<'db> {
    fn new(
        db: &'db TestDatabase,
        file_id: EditionedFileId,
    ) -> Self {
        Self { db, file_id }
    }

    fn infer_layout(
        &self,
        buffer: &mut String,
    ) {
        let module_info = ItemScope::of(self.db, self.file_id);
        let mut definitions = module_info.definitions.clone();
        definitions.sort_by_key(|definition| text_range_start(*definition, self.db));
        for definition in definitions {
            match definition {
                ModuleDefinitionId::Function(_)
                | ModuleDefinitionId::GlobalVariable(_)
                | ModuleDefinitionId::GlobalConstant(_)
                | ModuleDefinitionId::GlobalAssertStatement(_)
                | ModuleDefinitionId::Override(_)
                | ModuleDefinitionId::TypeAlias(_) => (),
                ModuleDefinitionId::Struct(id) => {
                    let signature = StructSignature::of(self.db, id);
                    let inference = StructInference::of(self.db, id);
                    assert_eq!(inference.inference.diagnostics(), []);
                    let Some(layout) = StructLayout::of(self.db, id, AddressSpace::Storage) else {
                        panic!("unable to calculate layout for struct {id:?}");
                    };
                    let name = signature.name.as_str();
                    let mut line = ColumnString(format!("struct {name} {{"));
                    line.write_at(47, "//");
                    line.write_at(62, &format!("align({})", layout.align));
                    line.write_at(72, &format!("size({})", layout.size));
                    writeln!(buffer, "{line}").unwrap();
                    for (field_id, field_layout) in layout.fields.iter() {
                        let name = signature.fields[field_id].name.as_str();
                        let r#type = pretty_type_with_verbosity(
                            self.db,
                            inference.fields[field_id],
                            TypeVerbosity::Full,
                        );
                        let mut line = ColumnString(format!("    {name}: {type},"));
                        line.write_at(47, &format!("// offset({})", field_layout.offset));
                        line.write_at(62, &format!("align({})", field_layout.align));
                        line.write_at(72, &format!("size({})", field_layout.size));
                        writeln!(buffer, "{line}").unwrap();
                    }
                    writeln!(buffer, "}}").unwrap();
                },
            }
        }
    }
}

struct ColumnString(String);
impl ColumnString {
    fn write_at(
        &mut self,
        column: usize,
        text: &str,
    ) {
        let end = column + text.len();
        if self.0.len() < end {
            self.0.push_str(&" ".repeat(end - self.0.len()));
        }
        self.0.replace_range(column..end, text);
    }
}
impl Display for ColumnString {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[test]
fn simple_alignment() {
    // Test taken from <https://webgpufundamentals.org/webgpu/lessons/webgpu-memory-layout.html>
    check_layout(
        "
            struct Ex2 {
                scale: f32,
                offset: vec3f,
                projection: mat4x4f,
            }
            ",
        expect![[r#"
            struct Ex2 {                                   //             align(16) size(96)
                scale: f32,                                // offset(0)   align(4)  size(4)
                offset: vec3<f32>,                         // offset(16)  align(16) size(12)
                projection: mat4x4<f32>,                   // offset(32)  align(16) size(64)
            }
        "#]],
    );
}

#[test]
fn array_and_mat_alignment() {
    // Test taken from <https://webgpufundamentals.org/webgpu/lessons/webgpu-memory-layout.html>
    check_layout(
        "
            struct Ex3 {
                transform: mat3x3f,
                directions: array<vec3f, 4>,
            }
            ",
        expect![[r#"
            struct Ex3 {                                   //             align(16) size(112)
                transform: mat3x3<f32>,                    // offset(0)   align(16) size(36)
                directions: array<vec3<f32>, 4>,           // offset(48)  align(16) size(64)
            }
        "#]],
    );
}

#[test]
fn nested_struct_alignment() {
    // Test taken from <https://webgpufundamentals.org/webgpu/lessons/webgpu-memory-layout.html>
    check_layout(
        "
            struct Ex4a {
                velocity: vec3f,
            }
            struct Ex4 {
                orientation: vec3f,
                size: f32,
                direction: array<vec3f, 1>,
                scale: f32,
                info: Ex4a,
                friction: f32,
            }
            ",
        expect![[r#"
            struct Ex4a {                                  //             align(16) size(16)
                velocity: vec3<f32>,                       // offset(0)   align(16) size(12)
            }
            struct Ex4 {                                   //             align(16) size(80)
                orientation: vec3<f32>,                    // offset(0)   align(16) size(12)
                size: f32,                                 // offset(12)  align(4)  size(4)
                direction: array<vec3<f32>, 1>,            // offset(16)  align(16) size(16)
                scale: f32,                                // offset(32)  align(4)  size(4)
                info: Ex4a,                                // offset(48)  align(16) size(16)
                friction: f32,                             // offset(64)  align(4)  size(4)
            }
        "#]],
    );
}

#[test]
fn example_layout_of_structures_using_implicit_member_sizes_and_alignments() {
    check_layout(
        "
            struct A {                                     //             align(8)  size(24)
                u: f32,                                    // offset(0)   align(4)  size(4)
                v: f32,                                    // offset(4)   align(4)  size(4)
                w: vec2<f32>,                              // offset(8)   align(8)  size(8)
                x: f32                                     // offset(16)  align(4)  size(4)
                // -- implicit struct size padding --      // offset(20)            size(4)
            }

            struct B {                                     //             align(16) size(160)
                a: vec2<f32>,                              // offset(0)   align(8)  size(8)
                // -- implicit member alignment padding -- // offset(8)             size(8)
                b: vec3<f32>,                              // offset(16)  align(16) size(12)
                c: f32,                                    // offset(28)  align(4)  size(4)
                d: f32,                                    // offset(32)  align(4)  size(4)
                // -- implicit member alignment padding -- // offset(36)            size(4)
                e: A,                                      // offset(40)  align(8)  size(24)
                f: vec3<f32>,                              // offset(64)  align(16) size(12)
                // -- implicit member alignment padding -- // offset(76)            size(4)
                g: array<A, 3>,    // element stride 24       offset(80)  align(8)  size(72)
                h: i32                                     // offset(152) align(4)  size(4)
                // -- implicit struct size padding --      // offset(156)           size(4)
            }
            ",
        expect![[r#"
            struct A {                                     //             align(8)  size(24)
                u: f32,                                    // offset(0)   align(4)  size(4)
                v: f32,                                    // offset(4)   align(4)  size(4)
                w: vec2<f32>,                              // offset(8)   align(8)  size(8)
                x: f32,                                    // offset(16)  align(4)  size(4)
            }
            struct B {                                     //             align(16) size(160)
                a: vec2<f32>,                              // offset(0)   align(8)  size(8)
                b: vec3<f32>,                              // offset(16)  align(16) size(12)
                c: f32,                                    // offset(28)  align(4)  size(4)
                d: f32,                                    // offset(32)  align(4)  size(4)
                e: A,                                      // offset(40)  align(8)  size(24)
                f: vec3<f32>,                              // offset(64)  align(16) size(12)
                g: array<A, 3>,                            // offset(80)  align(8)  size(72)
                h: i32,                                    // offset(152) align(4)  size(4)
            }
        "#]],
    );
}
