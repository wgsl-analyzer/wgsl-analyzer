use syntax::{AstNode as _, SyntaxKind, ast};

use crate::{
    FormattingOptions,
    ast_parse::{DiscardBlankspace, NoTrivia, parse_end, parse_node_with, syntax_iter},
    context_policies::statement_needs_semicolon_policy,
    generators::node::gen_node_with_trivia,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

pub(crate) fn gen_continue_statement(
    options: &FormattingOptions,
    node: &ast::ContinueStatement,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    // We still parse through the discard syntax even though there is no information for
    // the formatter to get out of it. This exists to ensure we don't accidentally delete
    // user's code should future changes to wgsl allow more complex continue statements.
    let mut syntax = syntax_iter(node.syntax());
    let item_continue =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Continue)?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind_optional(SyntaxKind::Semicolon)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.extend(gen_node_with_trivia(options, &item_continue)?);
    if statement_needs_semicolon_policy(node.syntax()) {
        formatted.push_sc(sc!(";"));
    }
    formatted.request(Request::expect(RequestItem::LineBreak));
    Ok(formatted)
}
