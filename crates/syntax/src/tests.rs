#![expect(clippy::wildcard_enum_match_arm, reason = "brevity in test data")]

use std::string;

use expect_test::{Expect, expect};
use parser::Edition;

use crate::{
    AstNode, HasAttributes as _, HasName as _, Parse,
    ast::{
        self, Attribute, CaseToken, Directive, EnableDirective, EnableExtensionName, Expression,
        FunctionCall, Item, LiteralToken, Statement, SwitchBodyCase, SwitchCaseSelector,
        operators::{ArithmeticOperation, BinaryOperation, UnaryOperator},
    },
    parse,
};

#[expect(clippy::needless_pass_by_value, reason = "matches expect! macro")]
fn check_errors(
    wa_fixture: &str,
    expect: Expect,
) -> Parse {
    let parse = parse(wa_fixture, Edition::LATEST);
    let errors = parse.errors();
    let actual = errors
        .iter()
        .map(string::ToString::to_string)
        .collect::<Vec<String>>()
        .join("\n");
    expect.assert_eq(&actual);
    parse
}

#[test]
fn smoke_test() {
    let parsed = check_errors(
        "
        fn foo(a: u32) -> f32 { let b = 1 + a; }
        ",
        expect![""],
    );

    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let mut function_parameters = function_declaration.parameter_list().unwrap().parameters();
    let a_parameter = function_parameters.next().unwrap();
    assert_eq!(a_parameter.name().unwrap().text().as_str(), "a");
    let body = function_declaration.body().unwrap();
    let Statement::LetDeclaration(let_statement) = body.statements().next().unwrap() else {
        panic!()
    };
    assert_eq!(let_statement.name().unwrap().text().as_str(), "b");
    let Expression::InfixExpression(addition) = let_statement.init().unwrap() else {
        panic!();
    };
    assert_eq!(
        addition.operator_kind(),
        Some(BinaryOperation::Arithmetic(ArithmeticOperation::Addition))
    );
}

#[test]
fn discard_statement() {
    let parsed = check_errors(
        "
        fn main() { discard; }
        ",
        expect![""],
    );

    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let body = function_declaration.body().unwrap();
    let Statement::DiscardStatement(_) = body.statements().next().unwrap() else {
        panic!()
    };
}

#[test]
fn function_call_statement() {
    let parsed = check_errors(
        "
        fn main() { foo(1,2,3); }
        ",
        expect![""],
    );

    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let body = function_declaration.body().unwrap();
    let Statement::FunctionCallStatement(function_call) = body.statements().next().unwrap() else {
        panic!()
    };
    let Expression::FunctionCall(expression) = function_call.expression().unwrap() else {
        panic!()
    };
    let path = expression.ident_expression().unwrap().path().unwrap();
    assert_eq!(path.segments().count(), 1);
    assert_eq!(path.segments().next().unwrap().text(), "foo");
}

#[test]
fn switch_with_case_default() {
    let parsed = check_errors(
        "
        fn main() {
            switch foo {
                case 1,2: {}
                case default, 2, default: {}
                default: {}
            }
        }
        ",
        expect![""],
    );
    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let body = function_declaration.body().unwrap();
    let Statement::SwitchStatement(switch_statement) = body.statements().next().unwrap() else {
        panic!()
    };
    let cases = switch_statement
        .block()
        .unwrap()
        .cases()
        .collect::<Vec<_>>();
    assert_eq!(cases[0].selectors().unwrap().exprs().count(), 2);
    assert_eq!(cases[1].selectors().unwrap().exprs().count(), 3);
    assert!(matches!(
        cases[1].selectors().unwrap().exprs().next(),
        Some(SwitchCaseSelector::SwitchDefaultSelector(_))
    ));
    assert!(cases[2].selectors().is_none());
    assert!(matches!(
        cases[2].case_token().unwrap(),
        CaseToken::Default(_)
    ));
}

#[test]
fn loop_with_block() {
    let parsed = check_errors(
        "
        fn main() {
            loop { let a = 3; }
        }
        ",
        expect![""],
    );
    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let body = function_declaration.body().unwrap();
    let Statement::LoopStatement(loop_statement) = body.statements().next().unwrap() else {
        panic!()
    };
    assert!(loop_statement.block().is_some());
}

#[test]
fn function_attribute() {
    let parsed = check_errors(
        "
        @diagnostic(off, bla)
        fn main() {}
        ",
        expect![""],
    );
    let Item::FunctionDeclaration(func) = parsed.tree().items().next().unwrap() else {
        panic!("expected function");
    };
    let diagnostic_attribute = func.attributes().unwrap().attributes().next().unwrap();
    assert_eq!(
        diagnostic_attribute
            .arguments()
            .unwrap()
            .arguments()
            .count(),
        2
    );
}

#[test]
fn other_attribute() {
    let parsed = check_errors(
        "
        @nonexistent(wacky * 2)
        fn foo() {}
        ",
        expect![""],
    );
    let Item::FunctionDeclaration(func) = parsed.tree().items().next().unwrap() else {
        panic!("expected function");
    };
    let other_attribute = func.attributes().unwrap().attributes().next().unwrap();
    assert_eq!(other_attribute.name().unwrap().text(), "nonexistent");
    match other_attribute
        .arguments()
        .unwrap()
        .arguments()
        .next()
        .unwrap()
    {
        Expression::InfixExpression(infix_expression) => {
            match infix_expression.left_side().unwrap() {
                Expression::IdentExpression(ident_expression) => {
                    assert_eq!(
                        ident_expression
                            .path()
                            .unwrap()
                            .segments()
                            .next()
                            .unwrap()
                            .text(),
                        "wacky"
                    );
                },
                _ => panic!("wrong expression"),
            }
            match infix_expression.right_side().unwrap() {
                Expression::Literal(literal) => match literal.kind() {
                    LiteralToken::IntLiteral(syntax_token) => {
                        assert_eq!(syntax_token.text(), "2");
                    },
                    _ => panic!("wrong literal"),
                },
                _ => panic!("wrong expression"),
            }
            assert_eq!(infix_expression.operator_kind().unwrap().symbol(), "*");
            assert_eq!(infix_expression.operator().unwrap().text(), "*");
        },
        _ => panic!("wrong argument"),
    }
}

#[test]
fn struct_translate_attribute() {
    let parsed = check_errors(
        "
        @if(true)
        struct Foo { bar: bool }
        ",
        expect![""],
    );
    let Item::StructDeclaration(r#struct) = parsed.tree().items().next().unwrap() else {
        panic!("expected struct")
    };
    let if_attribute = r#struct.attributes().unwrap().attributes().next().unwrap();
    assert_eq!(if_attribute.name().unwrap().text(), "if");
}

#[test]
fn assert_translate_attribute() {
    let parsed = check_errors(
        "
        @if(true)
        const_assert 2 > 1;
        ",
        expect![""],
    );
    let Item::AssertStatement(assert) = parsed.tree().items().next().unwrap() else {
        panic!("expected assert statement")
    };
    let if_attribute = assert.attributes().unwrap().attributes().next().unwrap();
    assert_eq!(if_attribute.name().unwrap().text(), "if");
}

#[test]
fn diagnostic_translate_attribute() {
    let parsed = check_errors(
        "
        @if(true)
        diagnostic(off, bla);
        ",
        expect![""],
    );
    let Directive::DiagnosticDirective(diagnostic) = parsed.tree().directives().next().unwrap()
    else {
        panic!("expected diagnostic directive")
    };
    let if_attribute = diagnostic
        .attributes()
        .unwrap()
        .attributes()
        .next()
        .unwrap();
    assert_eq!(if_attribute.name().unwrap().text(), "if");
}

#[test]
fn type_translate_attribute() {
    let parsed = check_errors(
        "
        @if(true)
        alias Foo = bool;
        ",
        expect![""],
    );
    let Item::TypeAliasDeclaration(enable) = parsed.tree().items().next().unwrap() else {
        panic!("expected type alias declaration")
    };
    let if_attribute = enable.attributes().unwrap().attributes().next().unwrap();
    assert_eq!(if_attribute.name().unwrap().text(), "if");
}

#[test]
fn no_attributes() {
    let parsed = check_errors(
        "
        struct Foo { bar: bool }
        fn foo() {}
        ",
        expect![""],
    );
    let Some(Item::FunctionDeclaration(func)) = parsed.tree().items().nth(1) else {
        panic!("expected function");
    };
    assert!(func.attributes().is_none());
}

#[test]
fn enable_extension_names() {
    let parsed = check_errors(
        "
        enable f16, clip_distances, dual_source_blending, subgroups, primitive_index, subgroup_size_control;
        enable wgpu_mesh_shader, wgpu_ray_query, wgpu_ray_query_vertex_return, wgpu_ray_tracing_pipeline, wgpu_int16, wgpu_cooperative_matrix, per_vertex, draw_index, wgpu_binding_array;
        enable unknown_nonsense;
        ",
        expect!["error at 312..328: unknown extension: `unknown_nonsense`"],
    );
    assert!(parsed.extensions().f16);
    assert!(parsed.extensions().clip_distances);
    assert!(parsed.extensions().dual_source_blending);
    assert!(parsed.extensions().subgroups);
    assert!(parsed.extensions().primitive_index);
    assert!(parsed.extensions().subgroup_size_control);
    assert!(parsed.extensions().wgpu_mesh_shader);
    assert!(parsed.extensions().wgpu_ray_query);
    assert!(parsed.extensions().wgpu_ray_query_vertex_return);
    assert!(parsed.extensions().wgpu_ray_tracing_pipeline);
    assert!(parsed.extensions().wgpu_int16);
    assert!(parsed.extensions().wgpu_cooperative_matrix);
    assert!(parsed.extensions().per_vertex);
    assert!(parsed.extensions().draw_index);
    assert!(parsed.extensions().wgpu_binding_array);
}

#[test]
fn language_extension_names() {
    let parsed = check_errors(
        "
        requires readonly_and_readwrite_storage_textures, packed_4x8_integer_dot_product, unrestricted_pointer_parameters, pointer_composite_access, uniform_buffer_standard_layout, subgroup_id, subgroup_uniformity, texture_and_sampler_let, texture_formats_tier1, linear_indexing, immediate_address_space, buffer_view, swizzle_assignment, the_extension_does_not_exist;
        ",
        expect!["error at 339..367: unknown extension: `the_extension_does_not_exist`"],
    );
    assert!(parsed.extensions().readonly_and_readwrite_storage_textures);
    assert!(parsed.extensions().packed_4x8_integer_dot_product);
    assert!(parsed.extensions().unrestricted_pointer_parameters);
    assert!(parsed.extensions().pointer_composite_access);
    assert!(parsed.extensions().uniform_buffer_standard_layout);
    assert!(parsed.extensions().subgroup_id);
    assert!(parsed.extensions().subgroup_uniformity);
    assert!(parsed.extensions().texture_and_sampler_let);
    assert!(parsed.extensions().texture_formats_tier1);
    assert!(parsed.extensions().linear_indexing);
    assert!(parsed.extensions().immediate_address_space);
    assert!(parsed.extensions().buffer_view);
    assert!(parsed.extensions().swizzle_assignment);
}

#[test]
fn operator_fun() {
    let parsed = check_errors(
        "
        fn foo() {
            var x = 1;
            let y = &x;
            let z = x * *y;
        }
        ",
        expect![""],
    );

    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let compound_statement = function_declaration.body().unwrap();
    let mut statements = compound_statement.statements();
    let Statement::VariableDeclaration(variable_declaration) = statements.next().unwrap() else {
        panic!()
    };
    let Statement::LetDeclaration(let_declaration) = statements.next().unwrap() else {
        panic!()
    };
    match let_declaration.init().unwrap() {
        Expression::PrefixExpression(prefix_expression) => {
            assert_eq!(
                prefix_expression.operator_kind().unwrap(),
                UnaryOperator::AddressOf
            );
        },
        _ => panic!(),
    }
    let Statement::LetDeclaration(let_declaration) = statements.next().unwrap() else {
        panic!()
    };
    match let_declaration.init().unwrap() {
        Expression::InfixExpression(infix_expression) => {
            assert_eq!(
                infix_expression.operator_kind().unwrap(),
                BinaryOperation::Arithmetic(ArithmeticOperation::Multiplication)
            );
            match infix_expression.right_side().unwrap() {
                Expression::PrefixExpression(prefix_expression) => {
                    assert_eq!(
                        prefix_expression.operator_kind().unwrap(),
                        UnaryOperator::Indirection
                    );
                },
                _ => panic!(),
            }
        },
        _ => panic!(),
    }
}

#[test]
fn increment_decrement_statements() {
    let parsed = check_errors(
        "
        fn foo() {
            var x = 1;
            x++;
            x--;
        }
        ",
        expect![""],
    );
    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let mut statements = function_declaration.body().unwrap().statements();
    let Statement::VariableDeclaration(_var_declaration) = statements.next().unwrap() else {
        panic!()
    };
    let Statement::IncrementDecrementStatement(increment_statement) = statements.next().unwrap()
    else {
        panic!()
    };
    assert_eq!(
        increment_statement.increment_decrement(),
        Some(ast::operators::IncrementDecrement::Increment)
    );
    let Statement::IncrementDecrementStatement(decrement_statement) = statements.next().unwrap()
    else {
        panic!()
    };
    assert_eq!(
        decrement_statement.increment_decrement(),
        Some(ast::operators::IncrementDecrement::Decrement)
    );
}

#[test]
fn switch_case_selector() {
    let parsed = check_errors(
        "
        fn foo() {
            switch (bar) {
                case 1, 2 {}
                case default {}
            }
        }
        ",
        expect![""],
    );

    let Item::FunctionDeclaration(function_declaration) = parsed.tree().items().next().unwrap()
    else {
        panic!()
    };
    let compound_statement = function_declaration.body().unwrap();
    let mut statements = compound_statement.statements();
    let Statement::SwitchStatement(switch_statement) = statements.next().unwrap() else {
        panic!()
    };
    let mut switch_cases = switch_statement.block().unwrap().cases();
    let simple_case = switch_cases.next().unwrap();
    assert_eq!(simple_case.selectors().unwrap().exprs().count(), 2);
    let default_case = switch_cases.next().unwrap();
    let default_selector = default_case.selectors().unwrap().exprs().next().unwrap();
    let SwitchCaseSelector::SwitchDefaultSelector(_) = default_selector else {
        panic!()
    };
}
