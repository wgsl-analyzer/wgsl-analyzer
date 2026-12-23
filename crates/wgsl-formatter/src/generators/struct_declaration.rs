use syntax::{AstNode as _, SyntaxKind, ast};

use crate::{
    FormattingOptions,
    ast_parse::{
        DiscardBlankspace, DiscardBraces, DiscardComma, NoTrivia, StopAtNewline, Succeeding,
        parse_end, parse_many_nodes_with, parse_node_with, syntax_iter,
    },
    generators::node::{
        gen_node_content, gen_node_preceding_trivia, gen_node_succeeding_trivia,
        gen_node_with_trivia,
    },
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem, RequestItemSet},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

pub(crate) fn gen_struct_declaration(
    options: &FormattingOptions,
    node: &ast::StructDeclaration,
) -> FormatDocumentResult<PrintItemBuffer> {
    // === Parse ===
    let mut syntax = syntax_iter(node.syntax());

    let item_visibility =
        parse_node_with(&mut syntax, NoTrivia).only_if_kind(SyntaxKind::Visibility, &mut syntax);
    let item_struct =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Struct)?;
    let item_name =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Name)?;
    let item_body =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::StructBody)?;
    parse_end(&mut syntax)?;

    // === Format ===
    let mut formatted = PrintItemBuffer::default();

    // Visibility
    if let Some(item_visibility) = item_visibility {
        formatted.extend(gen_node_with_trivia(options, &item_visibility)?);
        formatted.request(Request::expect(RequestItem::Space));
    }
    // Struct
    formatted.extend(gen_node_with_trivia(options, &item_struct)?);
    formatted.request(Request::expect(RequestItem::Space));
    formatted.request(Request::expect(RequestItem::Space));
    formatted.extend(gen_node_with_trivia(options, &item_name)?);
    // Body
    formatted.request(Request::expect(RequestItem::Space));
    formatted.extend(gen_node_with_trivia(options, &item_body)?);

    Ok(formatted)
}

pub(crate) fn gen_struct_body(
    options: &FormattingOptions,
    body: &ast::StructBody,
) -> FormatDocumentResult<PrintItemBuffer> {
    // === Parse ===
    let mut syntax = syntax_iter(body.syntax());

    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::BraceLeft)?;

    let item_members = parse_many_nodes_with(
        &mut syntax,
        (Succeeding(StopAtNewline), DiscardComma, DiscardBraces),
    )
    .filter(|node| !node.is_whitespace())
    .map(|node| node.expect_kind_optional(SyntaxKind::StructMember))
    .collect::<Result<Vec<_>, _>>()?;

    parse_end(&mut syntax)?;

    // === Format ===
    let is_empty = item_members.is_empty();
    let mut formatted = PrintItemBuffer::default();

    formatted.push_sc(sc!("{"));
    formatted.start_indent_before_requests();
    formatted.request(Request::discourage(RequestItem::EmptyLine));

    if !is_empty {
        for member in item_members {
            if member.has_content() {
                formatted.request(Request::expect(RequestItem::LineBreak));
            }

            formatted.extend(gen_node_preceding_trivia(options, &member)?);
            formatted.extend(gen_node_content(options, &member)?);
            if member.has_content() {
                formatted.push_sc(sc!(","));
            }
            formatted.extend(gen_node_succeeding_trivia(options, &member)?);
        }
    }

    formatted.request(Request::Unconditional {
        discouraged: RequestItemSet::from(RequestItem::EmptyLine),
        expected: RequestItemSet::from(RequestItem::LineBreak),
        forced: RequestItemSet::empty(),
        suggest_linebreak: false,
    });

    formatted.finish_indent_before_requests();
    formatted.push_sc(sc!("}"));

    if !is_empty {
        formatted.request(Request::expect(RequestItem::LineBreak));
    }

    Ok(formatted)
}

pub(crate) fn gen_struct_member(
    options: &FormattingOptions,
    member: &ast::StructMember,
) -> FormatDocumentResult<PrintItemBuffer> {
    // === Parse ===
    let mut syntax = syntax_iter(member.syntax());

    let item_name =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Name)?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::Colon)?;
    let item_type_specifier =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::TypeSpecifier)?;
    parse_end(&mut syntax)?;

    // === Format ===
    let mut formatted = PrintItemBuffer::default();

    formatted.extend(gen_node_with_trivia(options, &item_name)?);
    formatted.push_sc(sc!(":"));
    formatted.request(Request::expect(RequestItem::Space));
    //The colon should immediately follow the name, we intentionally move the comment
    formatted.extend(gen_node_with_trivia(options, &item_type_specifier)?);

    Ok(formatted)
}
