use expect_test::expect;

use crate::tests::check;

#[test]
fn parse_early_depth_test() {
    check(
        "
        @fragment
        @early_depth_test(force)
        fn fragment(in: FragmentInput) -> @location(0) vec4<f32> { }
        ",
        expect![[r#"
            SourceFile@0..129
              Blankspace@0..9 "\n        "
              AttributeList@9..51
                Attribute@9..18
                  AttributeOperator@9..10 "@"
                  Identifier@10..18 "fragment"
                Blankspace@18..27 "\n        "
                Attribute@27..51
                  AttributeOperator@27..28 "@"
                  Identifier@28..44 "early_depth_test"
                  AttributeArguments@44..51
                    ParenthesisLeft@44..45 "("
                    IdentExpression@45..50
                      Path@45..50
                        Identifier@45..50 "force"
                    ParenthesisRight@50..51 ")"
              Blankspace@51..60 "\n        "
              FunctionDeclaration@60..120
                Fn@60..62 "fn"
                Blankspace@62..63 " "
                Name@63..71
                  Identifier@63..71 "fragment"
                FunctionParameters@71..90
                  ParenthesisLeft@71..72 "("
                  Parameter@72..89
                    Name@72..74
                      Identifier@72..74 "in"
                    Colon@74..75 ":"
                    Blankspace@75..76 " "
                    TypeSpecifier@76..89
                      Path@76..89
                        Identifier@76..89 "FragmentInput"
                  ParenthesisRight@89..90 ")"
                Blankspace@90..91 " "
                ReturnType@91..116
                  Arrow@91..93 "->"
                  Blankspace@93..94 " "
                  AttributeList@94..106
                    Attribute@94..106
                      AttributeOperator@94..95 "@"
                      Identifier@95..103 "location"
                      AttributeArguments@103..106
                        ParenthesisLeft@103..104 "("
                        Literal@104..105
                          IntLiteral@104..105 "0"
                        ParenthesisRight@105..106 ")"
                  Blankspace@106..107 " "
                  TypeSpecifier@107..116
                    Path@107..111
                      Identifier@107..111 "vec4"
                    TemplateList@111..116
                      TemplateStart@111..112 "<"
                      IdentExpression@112..115
                        Path@112..115
                          Identifier@112..115 "f32"
                      TemplateEnd@115..116 ">"
                Blankspace@116..117 " "
                CompoundStatement@117..120
                  BraceLeft@117..118 "{"
                  Blankspace@118..119 " "
                  BraceRight@119..120 "}"
              Blankspace@120..129 "\n        ""#]],
    );
}

#[test]
fn parse_words() {
    check(
        "
        var early_depth_test: i32 = 0;
        var less_equal: i32 = 0;
        var greater_equal: i32 = 0;
        var force: i32 = 0;
        var unchanged: i32 = 0;
        ",
        expect![[r#"
            SourceFile@0..177
              Blankspace@0..9 "\n        "
              VariableDeclaration@9..39
                Var@9..12 "var"
                Blankspace@12..13 " "
                Name@13..29
                  Identifier@13..29 "early_depth_test"
                Colon@29..30 ":"
                Blankspace@30..31 " "
                TypeSpecifier@31..34
                  Path@31..34
                    Identifier@31..34 "i32"
                Blankspace@34..35 " "
                Equal@35..36 "="
                Blankspace@36..37 " "
                Literal@37..38
                  IntLiteral@37..38 "0"
                Semicolon@38..39 ";"
              Blankspace@39..48 "\n        "
              VariableDeclaration@48..72
                Var@48..51 "var"
                Blankspace@51..52 " "
                Name@52..62
                  Identifier@52..62 "less_equal"
                Colon@62..63 ":"
                Blankspace@63..64 " "
                TypeSpecifier@64..67
                  Path@64..67
                    Identifier@64..67 "i32"
                Blankspace@67..68 " "
                Equal@68..69 "="
                Blankspace@69..70 " "
                Literal@70..71
                  IntLiteral@70..71 "0"
                Semicolon@71..72 ";"
              Blankspace@72..81 "\n        "
              VariableDeclaration@81..108
                Var@81..84 "var"
                Blankspace@84..85 " "
                Name@85..98
                  Identifier@85..98 "greater_equal"
                Colon@98..99 ":"
                Blankspace@99..100 " "
                TypeSpecifier@100..103
                  Path@100..103
                    Identifier@100..103 "i32"
                Blankspace@103..104 " "
                Equal@104..105 "="
                Blankspace@105..106 " "
                Literal@106..107
                  IntLiteral@106..107 "0"
                Semicolon@107..108 ";"
              Blankspace@108..117 "\n        "
              VariableDeclaration@117..136
                Var@117..120 "var"
                Blankspace@120..121 " "
                Name@121..126
                  Identifier@121..126 "force"
                Colon@126..127 ":"
                Blankspace@127..128 " "
                TypeSpecifier@128..131
                  Path@128..131
                    Identifier@128..131 "i32"
                Blankspace@131..132 " "
                Equal@132..133 "="
                Blankspace@133..134 " "
                Literal@134..135
                  IntLiteral@134..135 "0"
                Semicolon@135..136 ";"
              Blankspace@136..145 "\n        "
              VariableDeclaration@145..168
                Var@145..148 "var"
                Blankspace@148..149 " "
                Name@149..158
                  Identifier@149..158 "unchanged"
                Colon@158..159 ":"
                Blankspace@159..160 " "
                TypeSpecifier@160..163
                  Path@160..163
                    Identifier@160..163 "i32"
                Blankspace@163..164 " "
                Equal@164..165 "="
                Blankspace@165..166 " "
                Literal@166..167
                  IntLiteral@166..167 "0"
                Semicolon@167..168 ";"
              Blankspace@168..177 "\n        ""#]],
    );
}
