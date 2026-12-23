//! Formatting the trivia of a [`NodeWithTrivia`] and dispatching to the correct generator for its content.
//!
//! The entry point to formatting [`NodeWithTrivia`]s is [`gen_node_with_trivia`].
use rowan::NodeOrToken;
use syntax::{AstNode as _, SyntaxKind, SyntaxNode, SyntaxToken, ast};

use crate::{
    FormattingOptions,
    blankspace::{gen_blankspace, read_blankspace},
    generators::{
        attributes::{gen_attribute, gen_attribute_arguments, gen_attribute_list},
        comments::{gen_comment, read_comment},
        diagnostic_directive::{
            gen_diagnostic_control, gen_diagnostic_rule_name, gen_severity_control_name,
        },
        directives::{
            gen_diagnostic_directive, gen_enable_directive, gen_enable_extension_name,
            gen_language_extension_name, gen_requires_directive,
        },
        expressions::{
            field_expression::gen_field_expression, ident_expression::gen_ident_expression,
            index_expression::gen_index_expression, infix_expression::gen_infix_expression,
            literal_expression::gen_literal_expression,
            parenthesis_expression::gen_parenthesis_expression,
            prefix_expression::gen_prefix_expression,
        },
        function_declaration::{
            gen_fn_parameter, gen_fn_parameters, gen_fn_return_type, gen_function_declaration,
        },
        global_compound_declaration::gen_global_compound_declaration,
        name::gen_name,
        path::gen_path,
        source_file::gen_source_file,
        statements::{
            assignment_statement::{
                gen_assignment_statement, gen_compound_assignment_statement,
                gen_phony_assignment_statement,
            },
            break_if_statement::gen_break_if_statement,
            break_statement::gen_break_statement,
            compound_statement::gen_compound_statement,
            const_assert_statement::gen_const_assert_statement,
            continue_statement::gen_continue_statement,
            continuing_statement::gen_continuing_statement,
            discard_statement::gen_discard_statement,
            for_statement::{
                gen_for_statement, gen_for_statement_condition, gen_for_statement_continuing_part,
                gen_for_statement_initializer,
            },
            function_call_statement::{
                gen_function_call, gen_function_call_arguments, gen_function_call_statement,
            },
            if_statement::{
                gen_if_statement, gen_if_statement_else_clause, gen_if_statement_else_if_clause,
                gen_if_statement_if_clause,
            },
            import_statement::{
                gen_import_collection, gen_import_item, gen_import_package_relative,
                gen_import_path, gen_import_statement, gen_import_super_relative,
            },
            increment_decrement_statement::gen_increment_decrement_statement,
            loop_statement::gen_loop_statement,
            return_statement::gen_return_statement,
            switch_statement::{
                gen_switch_body, gen_switch_body_case, gen_switch_case_default_selector,
                gen_switch_case_selectors, gen_switch_statement,
            },
            var_let_const_override_statement::{
                gen_const_declaration_statement, gen_let_declaration_statement,
                gen_override_declaration_statement, gen_var_declaration_statement,
            },
            while_statement::gen_while_statement,
        },
        struct_declaration::{gen_struct_body, gen_struct_declaration, gen_struct_member},
        type_alias_declaration::gen_type_alias_declaration,
        types::{gen_template_list, gen_type_specifier},
        verbatim::gen_node_syntax_verbatim,
        visibility::gen_visibility,
    },
    ignore::gen_ignore_pragma,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::{FormatDocumentError, FormatDocumentResult},
    trivia::{NodeTriviaItem, NodeWithTrivia, NodeWithTriviaContent},
};

macro_rules! with_sc {
    ($text:expr) => {{
        let mut buffer = PrintItemBuffer::default();
        buffer.push_sc(sc!($text));
        Ok(buffer)
    }};
}

macro_rules! with_cast {
    ($generator:ident, $options:expr, $ast_type:ty, $node:ident) => {
        $generator(
            $options,
            &$node
                .clone()
                .into_node()
                .and_then(<$ast_type>::cast)
                .expect("We just matched on the SyntaxKind"),
        )
    };
}

macro_rules! with_node {
    ($generator:ident, $options:expr, $node:ident) => {
        $generator(
            $options,
            &($node
                .as_node()
                .expect("We just matched on the SyntaxKind")
                .clone()),
        )
    };
}

#[expect(
    clippy::too_many_lines,
    reason = "It does not make sense to split this up"
)]
#[rustfmt::skip]
fn gen_node(
    options: &FormattingOptions,
    with_trivia: &NodeWithTrivia,
    node: &NodeOrToken<SyntaxNode, SyntaxToken>
) -> FormatDocumentResult<PrintItemBuffer> {
    match node.kind() {
        SyntaxKind::SourceFile => with_cast!(gen_source_file, options, ast::SourceFile, node),
        SyntaxKind::FunctionDeclaration => with_cast!(gen_function_declaration, options, ast::FunctionDeclaration, node),
        SyntaxKind::TemplateList => with_cast!(gen_template_list, options, ast::TemplateList, node),
        SyntaxKind::FunctionParameters => with_cast!(gen_fn_parameters, options, ast::FunctionParameters, node),
        SyntaxKind::Parameter => with_cast!(gen_fn_parameter, options, ast::Parameter, node),
        SyntaxKind::ReturnType => with_cast!(gen_fn_return_type, options, ast::ReturnType, node),
        SyntaxKind::AssertStatement => with_cast!(gen_const_assert_statement, options, ast::AssertStatement, node),
        SyntaxKind::CompoundStatement => gen_compound_statement(options,
            with_trivia,
            &node.clone().into_node().and_then(<ast::CompoundStatement>::cast).expect("We just matched on the SyntaxKind"),
        ),
        SyntaxKind::GlobalCompoundDeclaration => gen_global_compound_declaration(options,
            with_trivia,
            &node.clone().into_node().and_then(<ast::GlobalCompoundDeclaration>::cast).expect("We just matched on the SyntaxKind"),
        ),
        SyntaxKind::AssignmentStatement => with_cast!(gen_assignment_statement, options, ast::AssignmentStatement, node),
        SyntaxKind::PhonyAssignmentStatement => with_cast!(gen_phony_assignment_statement, options, ast::PhonyAssignmentStatement, node),
        SyntaxKind::CompoundAssignmentStatement => with_cast!(gen_compound_assignment_statement, options, ast::CompoundAssignmentStatement, node),
        SyntaxKind::FunctionCallStatement => with_cast!(gen_function_call_statement, options, ast::FunctionCallStatement, node),
        SyntaxKind::BreakIfStatement => with_cast!(gen_break_if_statement, options, ast::BreakIfStatement, node),
        SyntaxKind::LoopStatement => with_cast!(gen_loop_statement, options, ast::LoopStatement, node),
        SyntaxKind::WhileStatement => with_cast!(gen_while_statement, options, ast::WhileStatement, node),
        SyntaxKind::IfStatement => with_cast!(gen_if_statement, options, ast::IfStatement, node),
        SyntaxKind::SwitchStatement => with_cast!(gen_switch_statement, options, ast::SwitchStatement, node),
        SyntaxKind::SwitchBody => with_cast!(gen_switch_body, options, ast::SwitchBody, node),
        SyntaxKind::SwitchBodyCase => with_cast!(gen_switch_body_case, options, ast::SwitchBodyCase, node),
        SyntaxKind::SwitchCaseSelectors => with_cast!(gen_switch_case_selectors, options, ast::SwitchCaseSelectors, node),
        SyntaxKind::SwitchDefaultSelector => with_cast!(gen_switch_case_default_selector, options, ast::SwitchDefaultSelector, node),
        SyntaxKind::IncrementDecrementStatement => with_cast!(gen_increment_decrement_statement, options, ast::IncrementDecrementStatement, node),
        SyntaxKind::IfClause => with_cast!(gen_if_statement_if_clause, options, ast::IfClause, node),
        SyntaxKind::ElseIfClause => with_cast!(gen_if_statement_else_if_clause, options, ast::ElseIfClause, node),
        SyntaxKind::ElseClause => with_cast!(gen_if_statement_else_clause, options, ast::ElseClause, node),
        SyntaxKind::ForStatement => with_cast!(gen_for_statement, options, ast::ForStatement, node),
        SyntaxKind::FieldExpression => with_cast!(gen_field_expression, options, ast::FieldExpression, node),
        SyntaxKind::FunctionCall => with_cast!(gen_function_call, options, ast::FunctionCall, node),
        SyntaxKind::Arguments => with_cast!(gen_function_call_arguments, options, ast::Arguments, node),
        SyntaxKind::IdentExpression => with_cast!(gen_ident_expression, options, ast::IdentExpression, node),
        SyntaxKind::Path => with_cast!(gen_path, options, ast::Path, node),
        SyntaxKind::IndexExpression => with_cast!(gen_index_expression, options, ast::IndexExpression, node),
        SyntaxKind::ReturnStatement => with_cast!(gen_return_statement, options, ast::ReturnStatement, node),
        SyntaxKind::InfixExpression => with_cast!(gen_infix_expression, options, ast::InfixExpression, node),
        SyntaxKind::PrefixExpression => with_cast!(gen_prefix_expression, options, ast::PrefixExpression, node),
        SyntaxKind::Literal => with_cast!(gen_literal_expression, options, ast::Literal, node),
        SyntaxKind::ParenthesisExpression => with_cast!(gen_parenthesis_expression, options, ast::ParenthesisExpression, node),
        SyntaxKind::TypeSpecifier => with_cast!(gen_type_specifier, options, ast::TypeSpecifier, node),
        SyntaxKind::Attribute => with_cast!(gen_attribute, options, ast::Attribute, node),
        SyntaxKind::AttributeArguments => with_cast!(gen_attribute_arguments, options, ast::AttributeArguments, node),
        SyntaxKind::StructDeclaration => with_cast!(gen_struct_declaration, options, ast::StructDeclaration, node),
        SyntaxKind::StructBody => with_cast!(gen_struct_body, options, ast::StructBody, node),
        SyntaxKind::StructMember => with_cast!(gen_struct_member, options, ast::StructMember, node),
        SyntaxKind::ConstantDeclaration => with_cast!(gen_const_declaration_statement, options, ast::ConstantDeclaration, node),
        SyntaxKind::VariableDeclaration => with_cast!(gen_var_declaration_statement, options, ast::VariableDeclaration, node),
        SyntaxKind::LetDeclaration => with_cast!(gen_let_declaration_statement, options, ast::LetDeclaration, node),
        SyntaxKind::OverrideDeclaration => with_cast!(gen_override_declaration_statement, options, ast::OverrideDeclaration, node),
        SyntaxKind::ContinuingStatement => with_cast!(gen_continuing_statement, options, ast::ContinuingStatement, node),
        SyntaxKind::TypeAliasDeclaration => with_cast!(gen_type_alias_declaration, options, ast::TypeAliasDeclaration, node),
        SyntaxKind::EnableDirective => with_cast!(gen_enable_directive, options, ast::EnableDirective, node),
        SyntaxKind::EnableExtensionName => with_cast!(gen_enable_extension_name, options, ast::EnableExtensionName, node),
        SyntaxKind::RequiresDirective => with_cast!(gen_requires_directive, options, ast::RequiresDirective, node),
        SyntaxKind::LanguageExtensionName => with_cast!(gen_language_extension_name, options, ast::LanguageExtensionName, node),
        SyntaxKind::ImportStatement => with_cast!(gen_import_statement, options, ast::ImportStatement, node),
        SyntaxKind::DiagnosticControl => with_cast!(gen_diagnostic_control, options, ast::DiagnosticControl, node),
        SyntaxKind::DiagnosticDirective => with_cast!(gen_diagnostic_directive, options, ast::DiagnosticDirective, node),
        SyntaxKind::DiagnosticRuleName => with_cast!(gen_diagnostic_rule_name, options, ast::DiagnosticRuleName, node),
        SyntaxKind::SeverityControlName => with_cast!(gen_severity_control_name, options, ast::SeverityControlName, node),
        SyntaxKind::ImportPackageRelative => with_cast!(gen_import_package_relative, options, ast::ImportPackageRelative, node),
        SyntaxKind::ImportSuperRelative => with_cast!(gen_import_super_relative, options, ast::ImportSuperRelative, node),
        SyntaxKind::ImportItem => with_cast!(gen_import_item, options, ast::ImportItem, node),
        SyntaxKind::ImportPath => with_cast!(gen_import_path, options, ast::ImportPath, node),
        SyntaxKind::ImportCollection => with_cast!(gen_import_collection, options, ast::ImportCollection, node),
        SyntaxKind::Visibility => with_cast!(gen_visibility, options, ast::Visibility, node),
        SyntaxKind::Name => with_cast!(gen_name, options, ast::Name, node),
        SyntaxKind::AttributeList => with_cast!(gen_attribute_list, options, ast::AttributeList, node),
        SyntaxKind::BreakStatement => with_cast!(gen_break_statement, options, ast::BreakStatement, node),
        SyntaxKind::ContinueStatement => with_cast!(gen_continue_statement, options, ast::ContinueStatement, node),
        SyntaxKind::DiscardStatement => with_cast!(gen_discard_statement, options, ast::DiscardStatement, node),
        SyntaxKind::ForInitializer => with_node!(gen_for_statement_initializer, options, node),
        SyntaxKind::ForCondition => with_node!(gen_for_statement_condition, options, node),
        SyntaxKind::ForContinuingPart => with_node!(gen_for_statement_continuing_part, options, node),

        SyntaxKind::EmptyStatement => {
            // We remove lonely semicolons
            Ok(PrintItemBuffer::default())
        },

        SyntaxKind::Alias => with_sc!("alias"),
        SyntaxKind::Break => with_sc!("break"),
        SyntaxKind::Case => with_sc!("case"),
        SyntaxKind::Const => with_sc!("const"),
        SyntaxKind::ConstantAssert => with_sc!("assert"),
        SyntaxKind::Continue => with_sc!("continue"),
        SyntaxKind::Continuing => with_sc!("continuing"),
        SyntaxKind::Default => with_sc!("default"),
        SyntaxKind::Diagnostic => with_sc!("diagnostic"),
        SyntaxKind::Discard => with_sc!("discard"),
        SyntaxKind::Else => with_sc!("else"),
        SyntaxKind::Enable => with_sc!("enable"),
        SyntaxKind::False => with_sc!("false"),
        SyntaxKind::Fn => with_sc!("fn"),
        SyntaxKind::For => with_sc!("for"),
        SyntaxKind::If => with_sc!("if"),
        SyntaxKind::Let => with_sc!("let"),
        SyntaxKind::Loop => with_sc!("loop"),
        SyntaxKind::Override => with_sc!("override"),
        SyntaxKind::Requires => with_sc!("requires"),
        SyntaxKind::Return => with_sc!("return"),
        SyntaxKind::Struct => with_sc!("struct"),
        SyntaxKind::Switch => with_sc!("switch"),
        SyntaxKind::True => with_sc!("true"),
        SyntaxKind::Var => with_sc!("var"),
        SyntaxKind::While => with_sc!("while"),
        SyntaxKind::And => with_sc!("&"),
        SyntaxKind::AndAnd => with_sc!("&&"),
        SyntaxKind::Arrow => with_sc!("=>"),
        SyntaxKind::AttributeOperator => with_sc!("@"),
        SyntaxKind::ForwardSlash => with_sc!("/"),
        SyntaxKind::Bang => with_sc!("!"),
        SyntaxKind::BracketLeft => with_sc!("["),
        SyntaxKind::BracketRight => with_sc!("]"),
        SyntaxKind::BraceLeft => with_sc!("{"),
        SyntaxKind::BraceRight => with_sc!("}"),
        SyntaxKind::Colon => with_sc!(":"),
        SyntaxKind::ColonColon => with_sc!("::"),
        SyntaxKind::Comma => with_sc!(","),
        SyntaxKind::Equal => with_sc!("="),
        SyntaxKind::EqualEqual => with_sc!("=="),
        SyntaxKind::NotEqual => with_sc!("!="),
        SyntaxKind::GreaterThan |
        SyntaxKind::TemplateEnd => with_sc!(">"),
        SyntaxKind::GreaterThanEqual => with_sc!(">="),
        SyntaxKind::LessThanEqual => with_sc!("<="),
        SyntaxKind::LessThan |
        SyntaxKind::TemplateStart => with_sc!("<"),
        SyntaxKind::Modulo => with_sc!("%"),
        SyntaxKind::Minus => with_sc!("-"),
        SyntaxKind::MinusMinus => with_sc!("--"),
        SyntaxKind::Period => with_sc!("."),
        SyntaxKind::Plus => with_sc!("+"),
        SyntaxKind::PlusPlus => with_sc!("++"),
        SyntaxKind::Or => with_sc!("|"),
        SyntaxKind::OrOr => with_sc!("||"),
        SyntaxKind::ParenthesisLeft => with_sc!("("),
        SyntaxKind::ParenthesisRight => with_sc!(")"),
        SyntaxKind::Semicolon => with_sc!(";"),
        SyntaxKind::Star => with_sc!("*"),
        SyntaxKind::Tilde => with_sc!("~"),
        SyntaxKind::Underscore => with_sc!("_"),
        SyntaxKind::Xor => with_sc!("^"),
        SyntaxKind::Import => with_sc!("import"),
        SyntaxKind::Package => with_sc!("package"),
        SyntaxKind::Super => with_sc!("super"),
        SyntaxKind::As => with_sc!("as"),
        SyntaxKind::Public => with_sc!("public"),
        SyntaxKind::Private => with_sc!("private"),
        SyntaxKind::PlusEqual => with_sc!("+="),
        SyntaxKind::MinusEqual => with_sc!("-="),
        SyntaxKind::TimesEqual => with_sc!("*="),
        SyntaxKind::DivisionEqual => with_sc!("/="),
        SyntaxKind::ModuloEqual => with_sc!("%="),
        SyntaxKind::AndEqual => with_sc!("&="),
        SyntaxKind::OrEqual => with_sc!("|="),
        SyntaxKind::XorEqual => with_sc!("^="),
        SyntaxKind::ShiftRightEqual => with_sc!(">>="),
        SyntaxKind::ShiftLeftEqual => with_sc!("<<="),
        SyntaxKind::ShiftLeft => with_sc!("<<"),
        SyntaxKind::ShiftRight => with_sc!(">>"),

        SyntaxKind::LineEndingComment |
        SyntaxKind::BlockComment => {
            let comment = read_comment(node).expect("We just matched on the SyntaxKind");
            Ok(gen_comment(options, &comment))
        },
        SyntaxKind::Blankspace => {
            let blankspace = read_blankspace(node).expect("We just matched on the SyntaxKind");
            gen_blankspace(options, &blankspace)
        },
        SyntaxKind::Identifier
        | SyntaxKind::FloatLiteral
        | SyntaxKind::HexFloatLiteral
        | SyntaxKind::IntLiteral
        | SyntaxKind::HexIntLiteral
        | SyntaxKind::StringLiteral => {
            let mut formatted = PrintItemBuffer::default();
            formatted.push_string(
                node
                    .as_token()
                    .ok_or_else(|| FormatDocumentError::UnexpectedNodeOrToken { received: Some(node.clone()) })?
                    .text()
                    .to_owned()
            );
            Ok(formatted)
        },


        SyntaxKind::Error |
        SyntaxKind::Reserved => {
            // We don't won't format a source that contains errors, or reserved keywords
            Err(FormatDocumentError::UnsupportedNodeOrToken  { received: node.clone() })
        },

        _ => {
            Err(FormatDocumentError::UnsupportedNodeOrToken  { received: node.clone() })
        },
    }
}

/// Generate only the preceding trivia of a [`NodeWithTrivia`].
#[inline]
pub(crate) fn gen_node_preceding_trivia(
    options: &FormattingOptions,
    node: &NodeWithTrivia,
) -> FormatDocumentResult<PrintItemBuffer> {
    gen_node_trivia(options, &node.preceding_trivia)
}

/// Generate only the succeeding trivia of a [`NodeWithTrivia`].
#[inline]
pub(crate) fn gen_node_succeeding_trivia(
    options: &FormattingOptions,
    node: &NodeWithTrivia,
) -> FormatDocumentResult<PrintItemBuffer> {
    gen_node_trivia(options, &node.succeeding_trivia)
}

/// Generate only the content of a [`NodeWithTrivia`].
#[inline]
pub(crate) fn gen_node_content(
    options: &FormattingOptions,
    node: &NodeWithTrivia,
) -> FormatDocumentResult<PrintItemBuffer> {
    let mut formatted = PrintItemBuffer::default();

    match &node.content {
        NodeWithTriviaContent::NoContent | NodeWithTriviaContent::End => {},
        NodeWithTriviaContent::Content(content) => {
            formatted.extend(gen_node(options, node, content)?);
        },
        NodeWithTriviaContent::IgnoredContent {
            ignore_pragma,
            ignored_preceding_trivia,
            ignored_content,
        } => {
            if let Some(ignore_pragma) = ignore_pragma {
                formatted.extend(gen_ignore_pragma(options, ignore_pragma));
            }
            for content in ignored_preceding_trivia {
                formatted.extend(gen_node_syntax_verbatim(options, &content.syntax())?);
            }
            if let Some(content) = ignored_content.as_content() {
                formatted.extend(gen_node_syntax_verbatim(options, content)?);
            }
        },
    }

    Ok(formatted)
}

/// Format [`NodeTriviaItem`]s.
#[inline]
pub(crate) fn gen_node_trivia(
    options: &FormattingOptions,
    trivia: &[NodeTriviaItem],
) -> FormatDocumentResult<PrintItemBuffer> {
    let mut formatted = PrintItemBuffer::default();
    for trivia in trivia {
        match trivia {
            NodeTriviaItem::LineSpacing(content) => {
                formatted.extend(gen_blankspace(options, content)?);
            },
            NodeTriviaItem::Comment(content) => {
                formatted.extend(gen_comment(options, content));
            },
            NodeTriviaItem::NewlinedComment(content) => {
                formatted.extend(gen_comment(options, content));
                formatted.request(Request::expect(RequestItem::LineBreak));
            },
            NodeTriviaItem::AttributeList(content) => {
                formatted.extend(gen_attribute_list(options, content)?);
            },
            NodeTriviaItem::Discarded(_) => {},
        }
    }

    Ok(formatted)
}

/// Generate a whole [`NodeWithTrivia`] including all trivia and content.
///
/// This respects ignore-pragmas by using [`NodeWithTrivia::format`], and will
/// output the node with all of its trivia verbatim, if the node is not supposed
/// to be formatted.
///
/// Depending on the `SyntaxKind` of the content, this delegates the actual formatting to
/// one of the many [`generators`](crate::generators).
pub(crate) fn gen_node_with_trivia(
    options: &FormattingOptions,
    node: &NodeWithTrivia,
) -> FormatDocumentResult<PrintItemBuffer> {
    let mut formatted = PrintItemBuffer::default();

    formatted.extend(gen_node_preceding_trivia(options, node)?);
    formatted.extend(gen_node_content(options, node)?);
    formatted.extend(gen_node_succeeding_trivia(options, node)?);

    Ok(formatted)
}

/// Like [`gen_node_with_trivia`] but strips surrounding newlines.
pub(crate) fn gen_node_with_trivia_no_newlines(
    options: &FormattingOptions,
    trivia: &NodeWithTrivia,
) -> FormatDocumentResult<PrintItemBuffer> {
    let mut formatted = PrintItemBuffer::default();
    formatted.request(Request::discourage(RequestItem::EmptyLine));
    formatted.extend(gen_node_with_trivia(options, trivia)?);
    formatted.request(Request::discourage(RequestItem::LineBreak));
    Ok(formatted)
}
