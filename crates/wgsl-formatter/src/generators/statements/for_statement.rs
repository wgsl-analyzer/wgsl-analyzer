use syntax::{
    AstNode as _, SyntaxKind, SyntaxNode,
    ast::{self, CompoundStatement, Expression, Statement},
};

use crate::{
    FormattingOptions,
    ast_parse::{
        DiscardBlankspace, NoTrivia, StopAtNewline, Succeeding, parse_end, parse_node_with,
        syntax_iter,
    },
    generators::node::gen_node_with_trivia,
    multiline_group::MultilineGroup,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

pub(crate) fn gen_for_statement(
    options: &FormattingOptions,
    statement: &ast::ForStatement,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(statement.syntax());
    let item_for = parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::For)?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::ParenthesisLeft)?;
    let item_initializer = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ForInitializer, &mut syntax);
    let item_semicolon_1 = parse_node_with(&mut syntax, Succeeding(StopAtNewline))
        .expect_kind(SyntaxKind::Semicolon)?;
    let item_condition = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ForCondition, &mut syntax);
    let item_semicolon_2 = parse_node_with(&mut syntax, Succeeding(StopAtNewline))
        .expect_kind(SyntaxKind::Semicolon)?;
    let item_continuing = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ForContinuingPart, &mut syntax);

    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::ParenthesisRight)?;
    let item_body =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_ast_node::<CompoundStatement>()?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.extend(gen_node_with_trivia(options, &item_for)?);
    formatted.push_sc(sc!("("));
    formatted.request(Request::discourage(RequestItem::EmptyLine));
    formatted.request(Request::discourage(RequestItem::Space));

    let mut multiline_group = MultilineGroup::new_before_requests(&mut formatted);
    multiline_group.start_indent_before_requests();

    multiline_group.grouped_newline_or_space();

    if let Some(item_initializer) = item_initializer {
        multiline_group.extend(gen_node_with_trivia(options, &item_initializer)?);
    } else {
        multiline_group.request(Request::discourage(RequestItem::Space));
    }
    multiline_group.request(Request::discourage(RequestItem::Space));
    multiline_group.extend(gen_node_with_trivia(options, &item_semicolon_1)?);

    multiline_group.grouped_newline_or_space();
    if let Some(item_condition) = item_condition {
        multiline_group.extend(gen_node_with_trivia(options, &item_condition)?);
    } else {
        multiline_group.request(Request::discourage(RequestItem::Space));
    }
    multiline_group.request(Request::discourage(RequestItem::Space));
    multiline_group.extend(gen_node_with_trivia(options, &item_semicolon_2)?);

    multiline_group.grouped_newline_or_space();
    if let Some(item_continuing) = item_continuing {
        multiline_group.extend(gen_node_with_trivia(options, &item_continuing)?);
    } else {
        multiline_group.request(Request::discourage(RequestItem::Space));
    }
    multiline_group.request(Request::discourage(RequestItem::Space));

    multiline_group.grouped_newline_or_space();

    multiline_group.finish_indent_before_requests();
    multiline_group.request(Request::discourage(RequestItem::Space));

    multiline_group.push_sc(sc!(")"));

    multiline_group.end_before_requests();

    formatted.request(Request::expect(RequestItem::Space));
    formatted.extend(gen_node_with_trivia(options, &item_body)?);
    Ok(formatted)
}

pub(crate) fn gen_for_statement_initializer(
    options: &FormattingOptions,
    node: &ast::SyntaxNode,
) -> FormatDocumentResult<PrintItemBuffer> {
    // === Parse ===
    let mut syntax = syntax_iter(node.syntax());
    let item_statement =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_ast_node::<Statement>()?;
    parse_end(&mut syntax)?;

    // === Format ===
    gen_node_with_trivia(options, &item_statement)
}

pub(crate) fn gen_for_statement_condition(
    options: &FormattingOptions,
    node: &ast::SyntaxNode,
) -> FormatDocumentResult<PrintItemBuffer> {
    // === Parse ===
    let mut sub_syntax = syntax_iter(node.syntax());
    let item_condition =
        parse_node_with(&mut sub_syntax, DiscardBlankspace).expect_ast_node::<Expression>()?;
    parse_end(&mut sub_syntax)?;

    // === Format ===
    gen_node_with_trivia(options, &item_condition)
}

pub(crate) fn gen_for_statement_continuing_part(
    options: &FormattingOptions,
    node: &ast::SyntaxNode,
) -> FormatDocumentResult<PrintItemBuffer> {
    let mut syntax = syntax_iter(node.syntax());

    // item_continuing is either a ast::Statement or a ast::FunctionCall
    let item_continuing = parse_node_with(&mut syntax, DiscardBlankspace);
    parse_end(&mut syntax)?;

    gen_node_with_trivia(options, &item_continuing)
}

#[must_use]
pub(crate) fn skip_semicolons_rule(node: &SyntaxNode) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    matches!(
        parent.kind(),
        SyntaxKind::ForInitializer | SyntaxKind::ForCondition | SyntaxKind::ForContinuingPart
    )
}
