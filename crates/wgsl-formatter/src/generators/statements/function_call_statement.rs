use dprint_core::formatting::PrintItems;
use itertools::Itertools as _;
use syntax::{
    AstNode as _, SyntaxKind, SyntaxNode,
    ast::{self, FunctionCall},
};

use crate::{
    FormattingOptions,
    ast_parse::{
        DiscardBlankspace, DiscardComma, DiscardParenthesis, NoTrivia, StopAtNewline, Succeeding,
        SyntaxIter, parse_end, parse_many_nodes_with, parse_node_with, syntax_iter,
    },
    context_policies::statement_needs_semicolon_policy,
    generators::node::{
        gen_node_content, gen_node_preceding_trivia, gen_node_succeeding_trivia,
        gen_node_with_trivia,
    },
    multiline_group::MultilineGroup,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::{FormatDocumentError, FormatDocumentResult},
    trivia::NodeWithTrivia,
};

pub(crate) fn gen_function_call(
    options: &FormattingOptions,
    function_call: &ast::FunctionCall,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(function_call.syntax());
    let item_identifier =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::IdentExpression)?;
    let item_arguments =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Arguments)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.start_new_line_group_after_requests();
    formatted.extend(gen_node_with_trivia(options, &item_identifier)?);
    formatted.finish_new_line_group_before_requests();
    formatted.extend(gen_node_with_trivia(options, &item_arguments)?);
    Ok(formatted)
}

pub(crate) fn determine_function_call_argument_style(
    function_call: Option<SyntaxNode>
) -> FunctionCallArgumentStyle {
    let Some(path) = function_call
        .and_then(FunctionCall::cast)
        .and_then(|node| node.ident_expression())
        .and_then(|node| node.path())
    else {
        return FunctionCallArgumentStyle::Standard;
    };
    let mut segments = path.segments();
    let only_segment = segments.next();

    if let Some(segment) = only_segment
        && segments.next().is_none()
    {
        match segment.text() {
            "mat2x2" | "mat2x2h" | "mat2x2f" => FunctionCallArgumentStyle::Tabular {
                columns: 2,
                rows: 2,
            },
            "mat2x3" | "mat2x3h" | "mat2x3f" => FunctionCallArgumentStyle::Tabular {
                columns: 2,
                rows: 3,
            },
            "mat2x4" | "mat2x4h" | "mat2x4f" => FunctionCallArgumentStyle::Tabular {
                columns: 2,
                rows: 4,
            },
            "mat3x2" | "mat3x2h" | "mat3x2f" => FunctionCallArgumentStyle::Tabular {
                columns: 3,
                rows: 2,
            },
            "mat3x3" | "mat3x3h" | "mat3x3f" => FunctionCallArgumentStyle::Tabular {
                columns: 3,
                rows: 3,
            },
            "mat3x4" | "mat3x4h" | "mat3x4f" => FunctionCallArgumentStyle::Tabular {
                columns: 3,
                rows: 4,
            },
            "mat4x2" | "mat4x2h" | "mat4x2f" => FunctionCallArgumentStyle::Tabular {
                columns: 4,
                rows: 2,
            },
            "mat4x3" | "mat4x3h" | "mat4x3f" => FunctionCallArgumentStyle::Tabular {
                columns: 4,
                rows: 3,
            },
            "mat4x4" | "mat4x4h" | "mat4x4f" => FunctionCallArgumentStyle::Tabular {
                columns: 4,
                rows: 4,
            },
            _ => FunctionCallArgumentStyle::Standard,
        }
    } else {
        FunctionCallArgumentStyle::Standard
    }
}

pub(crate) enum FunctionCallArgumentStyle {
    Standard,
    Tabular { columns: usize, rows: usize },
}

pub(crate) fn parse_function_call_arguments(
    syntax: &mut SyntaxIter
) -> FormatDocumentResult<Vec<NodeWithTrivia>> {
    parse_node_with(syntax, NoTrivia).expect_kind(SyntaxKind::ParenthesisLeft)?;

    let item_arguments = parse_many_nodes_with(
        syntax,
        (
            Succeeding(StopAtNewline),
            DiscardBlankspace,
            DiscardComma,
            DiscardParenthesis,
        ),
    )
    .filter(|item| !item.is_whitespace())
    .map(|item| item.expect_ast_node_optional::<ast::Expression>())
    .try_collect()?;

    Ok(item_arguments)
}

pub(crate) fn gen_function_call_arguments(
    options: &FormattingOptions,
    arguments: &ast::Arguments,
) -> FormatDocumentResult<PrintItemBuffer> {
    let style = determine_function_call_argument_style(arguments.syntax().parent());
    match style {
        FunctionCallArgumentStyle::Standard => {
            gen_function_call_arguments_standard(options, arguments)
        },
        FunctionCallArgumentStyle::Tabular { columns, rows } => {
            gen_function_call_arguments_tabular(options, arguments, columns, rows)
        },
    }
}

pub(crate) fn gen_function_call_arguments_standard(
    options: &FormattingOptions,
    arguments: &ast::Arguments,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(arguments.syntax());
    let item_arguments = parse_function_call_arguments(&mut syntax)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    let mut multiline_group = MultilineGroup::new_before_requests(&mut formatted);

    multiline_group.push_sc(sc!("("));
    multiline_group.request(Request::discourage(RequestItem::Space));

    // If its blank we do not give the formatter the option to break within the ()
    if !item_arguments.is_empty() {
        multiline_group.start_indent_before_requests();

        // Really discourage a newline here - but break into newlines if we are multiline anyways.
        // This keeps single-argument functions as one line. We could simply not offer a newline,
        // but then a long chain of one-arg functions would overflow

        multiline_group.start_new_line_group_before_requests();
        multiline_group.grouped_newline_or_space();
        multiline_group.finish_new_line_group_after_requests();

        for (position, item) in item_arguments.into_iter().with_position() {
            if !position.is_first && !position.is_exactly_one() {
                multiline_group.grouped_newline_or_space();
            }
            multiline_group.extend(gen_node_preceding_trivia(options, &item)?);
            if item.has_content() {
                multiline_group.start_new_line_group_after_requests();
                multiline_group.extend(gen_node_content(options, &item)?);
                multiline_group.finish_new_line_group_before_requests();
                multiline_group.request(Request::discourage(RequestItem::Space));
                if position.is_last || position.is_exactly_one() {
                    multiline_group.extend_if_multi_line({
                        let mut pi = PrintItems::default();
                        pi.push_sc(sc!(","));
                        pi
                    });
                } else {
                    multiline_group.push_sc(sc!(","));
                }
            }
            multiline_group.extend(gen_node_succeeding_trivia(options, &item)?);
        }

        // Do not offer a newline here - but break into newlines if we are multiline anyways.
        // This keeps single-argument functions as one line.
        multiline_group.grouped_request(Request::expect(RequestItem::LineBreak), Request::empty());

        multiline_group.finish_indent_before_requests();
    }

    multiline_group.request(Request::discourage(RequestItem::Space));
    multiline_group.push_sc(sc!(")"));

    multiline_group.end_before_requests();

    Ok(formatted)
}

pub(crate) fn gen_function_call_arguments_tabular(
    options: &FormattingOptions,
    arguments: &ast::Arguments,
    table_columns: usize,
    table_rows: usize,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(arguments.syntax());
    let item_arguments = parse_function_call_arguments(&mut syntax)?;
    parse_end(&mut syntax)?;

    let item_count = item_arguments.len();

    let (table_columns, _table_rows) = if item_count == table_columns * table_rows {
        (table_columns, table_rows)
    } else if item_count == table_rows {
        (1, table_rows)
    } else {
        return gen_function_call_arguments_standard(options, arguments);
    };

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    formatted.push_sc(sc!("("));
    formatted.start_indent_before_requests();

    // If its blank we do not give the formatter the option to break within the ()
    if !item_arguments.is_empty() {
        formatted.request(Request::expect(RequestItem::LineBreak));
        for row in &item_arguments.into_iter().chunks(table_columns) {
            formatted.apply_end_request();
            formatted.request(Request::discourage(RequestItem::Space));
            let mut multiline_group = MultilineGroup::new_before_requests(&mut formatted);
            for column in row {
                multiline_group.extend(gen_node_preceding_trivia(options, &column)?);
                multiline_group.extend(gen_node_content(options, &column)?);
                multiline_group.request(Request::discourage(RequestItem::Space));
                // We know that there is always a separator - even on the final item
                multiline_group.push_sc(sc!(","));
                multiline_group.extend(gen_node_succeeding_trivia(options, &column)?);

                multiline_group.grouped_newline_or_space();
            }
            multiline_group.end_before_requests();

            // A row always ends on a new line
            formatted.request(Request::expect(RequestItem::LineBreak));
        }
        formatted.request(Request::expect(RequestItem::LineBreak));
    }

    formatted.finish_indent_before_requests();
    formatted.push_sc(sc!(")"));

    Ok(formatted)
}

pub(crate) fn gen_function_call_statement(
    options: &FormattingOptions,
    function_call_statement: &ast::FunctionCallStatement,
) -> Result<PrintItemBuffer, FormatDocumentError> {
    // ==== Parse ====
    let mut syntax = syntax_iter(function_call_statement.syntax());
    let function_call =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_ast_node::<FunctionCall>()?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind_optional(SyntaxKind::Semicolon)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.extend(gen_node_with_trivia(options, &function_call)?);
    if statement_needs_semicolon_policy(function_call_statement.syntax()) {
        formatted.push_sc(sc!(";"));
    }
    Ok(formatted)
}
