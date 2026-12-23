use syntax::{AstNode as _, SyntaxKind, ast};

use crate::{
    FormattingOptions,
    ast_parse::{DiscardBlankspace, NoTrivia, parse_end, parse_node_with, syntax_iter},
    generators::node::gen_node_with_trivia,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

pub(crate) fn gen_continuing_statement(
    options: &FormattingOptions,
    statement: &ast::ContinuingStatement,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(statement.syntax());
    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::Continuing)?;
    let item_body = parse_node_with(&mut syntax, DiscardBlankspace)
        .expect_kind(SyntaxKind::CompoundStatement)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.push_sc(sc!("continuing"));
    formatted.request(Request::expect(RequestItem::Space));
    formatted.extend(gen_node_with_trivia(options, &item_body)?);
    formatted.request(Request::expect(RequestItem::LineBreak));

    Ok(formatted)
}
