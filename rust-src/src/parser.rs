// GucciLang Parser

use crate::ast::*;
use crate::token::{Token, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        // Filter out comment tokens
        let tokens: Vec<Token> = tokens
            .into_iter()
            .filter(|t| t.token_type != TokenType::Comment)
            .collect();
        Parser { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut body: Vec<Statement> = Vec::new();

        while !self.is_at_end() {
            self.skip_newlines();
            if self.is_at_end() {
                break;
            }

            if let Some(stmt) = self.parse_statement()? {
                body.push(stmt);
            }
        }

        Ok(Program { body })
    }

    fn parse_statement(&mut self) -> Result<Option<Statement>, String> {
        // Skip empty lines
        if self.check(TokenType::Newline) {
            self.advance();
            return Ok(None);
        }

        // Handle dedent
        if self.check(TokenType::Dedent) {
            self.advance();
            return Ok(None);
        }

        let token = self.peek();

        // Control flow
        if self.check(TokenType::If) {
            return Ok(Some(Statement::IfStatement(self.parse_if_statement()?)));
        }
        if self.check(TokenType::For) {
            return Ok(Some(Statement::ForStatement(self.parse_for_statement()?)));
        }
        if self.check(TokenType::While) {
            return Ok(Some(Statement::WhileStatement(
                self.parse_while_statement()?,
            )));
        }
        if self.check(TokenType::Do) {
            return Ok(Some(Statement::DoWhileStatement(
                self.parse_do_while_statement()?,
            )));
        }
        if self.check(TokenType::Loop) {
            return Ok(Some(Statement::LoopStatement(self.parse_loop_statement()?)));
        }
        if self.check(TokenType::Switch) {
            return Ok(Some(Statement::SwitchStatement(
                self.parse_switch_statement()?,
            )));
        }
        if self.check(TokenType::Try) {
            return Ok(Some(Statement::TryStatement(self.parse_try_statement()?)));
        }
        if self.check(TokenType::Throw) {
            return Ok(Some(Statement::ThrowStatement(
                self.parse_throw_statement()?,
            )));
        }
        if self.check(TokenType::Match) {
            return Ok(Some(Statement::MatchStatement(
                self.parse_match_statement()?,
            )));
        }
        if self.check(TokenType::Return) {
            return Ok(Some(Statement::ReturnStatement(
                self.parse_return_statement()?,
            )));
        }
        if self.check(TokenType::Break) {
            return Ok(Some(Statement::BreakStatement(
                self.parse_break_statement()?,
            )));
        }
        if self.check(TokenType::Continue) {
            return Ok(Some(Statement::ContinueStatement(
                self.parse_continue_statement()?,
            )));
        }
        if self.check(TokenType::Class) {
            return Ok(Some(Statement::ClassDeclaration(
                self.parse_class_declaration()?,
            )));
        }
        if self.check(TokenType::Enum) {
            return Ok(Some(Statement::EnumDeclaration(
                self.parse_enum_declaration()?,
            )));
        }

        // Imports
        if self.check(TokenType::Import) {
            return Ok(Some(Statement::ImportStatement(
                self.parse_import_statement()?,
            )));
        }
        if self.check(TokenType::Pkg) {
            return Ok(Some(Statement::PackageStatement(
                self.parse_package_statement()?,
            )));
        }
        if self.check(TokenType::Fuse) {
            return Ok(Some(Statement::FuseStatement(self.parse_fuse_statement()?)));
        }

        // Check for struct declaration, method declaration, or function declaration
        if self.check(TokenType::Identifier) {
            let next = self.peek_next();
            let next_next = self.peek_n(2);

            // Struct declaration: User { name String age Int }
            if let Some(ref next_tok) = next {
                if next_tok.token_type == TokenType::LBrace && self.is_capitalized(&token.value) {
                    return Ok(Some(Statement::StructDeclaration(
                        self.parse_struct_declaration()?,
                    )));
                }
            }

            // Method declaration: User.greet(self) = ...
            if let Some(ref next_tok) = next {
                if next_tok.token_type == TokenType::Dot && self.is_capitalized(&token.value) {
                    return Ok(Some(Statement::MethodDeclaration(
                        self.parse_method_declaration()?,
                    )));
                }
            }

            // Function declaration: name(params) = body
            if let Some(ref next_tok) = next {
                if next_tok.token_type == TokenType::LParen && self.is_function_declaration() {
                    return Ok(Some(Statement::FunctionDeclaration(
                        self.parse_function_declaration()?,
                    )));
                }
            }

            // Variable declaration: name = value or name Type = value
            if let Some(ref next_tok) = next {
                if next_tok.token_type == TokenType::Assign {
                    return Ok(Some(Statement::VariableDeclaration(
                        self.parse_variable_declaration()?,
                    )));
                }
                if next_tok.token_type == TokenType::Identifier {
                    if let Some(ref next_next_tok) = next_next {
                        if next_next_tok.token_type == TokenType::Assign {
                            return Ok(Some(Statement::VariableDeclaration(
                                self.parse_variable_declaration()?,
                            )));
                        }
                    }
                }
            }
        }

        // Expression statement
        Ok(Some(Statement::ExpressionStatement(
            self.parse_expression_statement()?,
        )))
    }

    fn parse_if_statement(&mut self) -> Result<IfStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::If, "Expected 'if'")?;

        let condition = self.parse_expression()?;
        self.skip_newlines();

        let consequent = self.parse_block()?;

        let mut alternate: Option<Box<Alternate>> = None;

        self.skip_newlines();
        if self.check(TokenType::Else) {
            self.advance();
            if self.check(TokenType::If) {
                alternate = Some(Box::new(Alternate::IfStatement(self.parse_if_statement()?)));
            } else {
                self.skip_newlines();
                alternate = Some(Box::new(Alternate::Block(self.parse_block()?)));
            }
        }

        Ok(IfStatement {
            condition,
            consequent,
            alternate,
            line,
        })
    }

    fn parse_for_statement(&mut self) -> Result<ForStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::For, "Expected 'for'")?;

        let var_token = self.consume(TokenType::Identifier, "Expected variable name")?;

        // Optional 'in' keyword
        if self.check(TokenType::In) {
            self.advance();
        }

        let iterable = self.parse_expression()?;
        self.skip_newlines();

        let body = self.parse_block()?;

        Ok(ForStatement {
            variable: var_token.value,
            iterable,
            body,
            line,
        })
    }

    fn parse_loop_statement(&mut self) -> Result<LoopStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Loop, "Expected 'loop'")?;
        self.skip_newlines();

        let body = self.parse_block()?;

        Ok(LoopStatement { body, line })
    }

    fn parse_while_statement(&mut self) -> Result<WhileStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::While, "Expected 'while'")?;

        let condition = self.parse_expression()?;
        self.skip_newlines();

        let body = self.parse_block()?;

        Ok(WhileStatement {
            condition,
            body,
            line,
        })
    }

    fn parse_do_while_statement(&mut self) -> Result<DoWhileStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Do, "Expected 'do'")?;
        self.skip_newlines();

        let body = self.parse_block()?;

        self.skip_newlines();
        self.consume(TokenType::While, "Expected 'while'")?;
        let condition = self.parse_expression()?;

        Ok(DoWhileStatement {
            body,
            condition,
            line,
        })
    }

    fn parse_switch_statement(&mut self) -> Result<SwitchStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Switch, "Expected 'switch'")?;

        let value = self.parse_expression()?;
        self.skip_newlines();

        let mut cases: Vec<SwitchCase> = Vec::new();
        let mut default: Option<Vec<Statement>> = None;

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) {
                    break;
                }

                if self.check(TokenType::Case) {
                    self.advance();
                    let case_value = self.parse_expression()?;
                    self.skip_newlines();
                    let case_body = self.parse_block()?;
                    cases.push(SwitchCase {
                        value: case_value,
                        body: case_body,
                    });
                } else if self.check(TokenType::Default) {
                    self.advance();
                    self.skip_newlines();
                    default = Some(self.parse_block()?);
                } else {
                    break;
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(SwitchStatement {
            value,
            cases,
            default,
            line,
        })
    }

    fn parse_try_statement(&mut self) -> Result<TryStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Try, "Expected 'try'")?;
        self.skip_newlines();

        let try_block = self.parse_block()?;

        let mut catch_param: Option<String> = None;
        let mut catch_block: Option<Vec<Statement>> = None;
        let mut finally_block: Option<Vec<Statement>> = None;

        self.skip_newlines();
        if self.check(TokenType::Catch) {
            self.advance();
            if self.check(TokenType::Identifier) {
                catch_param = Some(self.advance().value);
            }
            self.skip_newlines();
            catch_block = Some(self.parse_block()?);
        }

        self.skip_newlines();
        if self.check(TokenType::Finally) {
            self.advance();
            self.skip_newlines();
            finally_block = Some(self.parse_block()?);
        }

        Ok(TryStatement {
            try_block,
            catch_param,
            catch_block,
            finally_block,
            line,
        })
    }

    fn parse_throw_statement(&mut self) -> Result<ThrowStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Throw, "Expected 'throw'")?;
        let value = self.parse_expression()?;
        Ok(ThrowStatement { value, line })
    }

    fn parse_class_declaration(&mut self) -> Result<ClassDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Class, "Expected 'class'")?;

        let name = self
            .consume(TokenType::Identifier, "Expected class name")?
            .value;

        let parent = if self.check(TokenType::Extends) {
            self.advance();
            Some(
                self.consume(TokenType::Identifier, "Expected parent class name")?
                    .value,
            )
        } else {
            None
        };

        self.skip_newlines();

        let mut fields: Vec<ClassField> = Vec::new();
        let mut methods: Vec<ClassMethod> = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) {
                    break;
                }

                // Check if it's a method (has parentheses) or a field
                let member_name = self
                    .consume(TokenType::Identifier, "Expected field or method name")?
                    .value;

                if self.check(TokenType::LParen) {
                    // It's a method
                    self.advance();
                    let params = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    self.consume(TokenType::Assign, "Expected '='")?;
                    let body = self.parse_function_body()?;
                    methods.push(ClassMethod {
                        name: member_name,
                        params,
                        body,
                    });
                } else {
                    // It's a field
                    let field_type = self
                        .consume(TokenType::Identifier, "Expected field type")?
                        .value;
                    fields.push(ClassField {
                        name: member_name,
                        field_type,
                    });
                }

                self.skip_newlines();
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(ClassDeclaration {
            name,
            parent,
            fields,
            methods,
            line,
        })
    }

    fn parse_enum_declaration(&mut self) -> Result<EnumDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Enum, "Expected 'enum'")?;

        let name = self
            .consume(TokenType::Identifier, "Expected enum name")?
            .value;

        self.skip_newlines();

        let mut variants: Vec<EnumVariant> = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) {
                    break;
                }

                let variant_name = self
                    .consume(TokenType::Identifier, "Expected variant name")?
                    .value;

                let mut variant_fields: Vec<String> = Vec::new();
                if self.check(TokenType::LParen) {
                    self.advance();
                    while !self.check(TokenType::RParen) && !self.is_at_end() {
                        let field_name = self
                            .consume(TokenType::Identifier, "Expected field name")?
                            .value;
                        variant_fields.push(field_name);
                        if self.check(TokenType::Comma) {
                            self.advance();
                        }
                    }
                    self.consume(TokenType::RParen, "Expected ')'")?;
                }

                variants.push(EnumVariant {
                    name: variant_name,
                    fields: variant_fields,
                });

                self.skip_newlines();
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(EnumDeclaration {
            name,
            variants,
            line,
        })
    }

    fn parse_match_statement(&mut self) -> Result<MatchStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Match, "Expected 'match'")?;

        let value = self.parse_expression()?;
        self.skip_newlines();

        let mut cases: Vec<MatchCase> = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) {
                    break;
                }

                let pattern = self.parse_expression()?;
                self.consume(TokenType::Arrow, "Expected '->' in match case")?;
                let body_expr = self.parse_expression()?;

                cases.push(MatchCase {
                    pattern,
                    body: MatchCaseBody::Expression(body_expr),
                });
                self.skip_newlines();
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(MatchStatement { value, cases, line })
    }

    fn parse_return_statement(&mut self) -> Result<ReturnStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Return, "Expected 'return'")?;

        let value = if !self.check(TokenType::Newline) && !self.check(TokenType::Eof) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(ReturnStatement { value, line })
    }

    fn parse_break_statement(&mut self) -> Result<BreakStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Break, "Expected 'break'")?;
        Ok(BreakStatement { line })
    }

    fn parse_continue_statement(&mut self) -> Result<ContinueStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Continue, "Expected 'continue'")?;
        Ok(ContinueStatement { line })
    }

    fn parse_import_statement(&mut self) -> Result<ImportStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Import, "Expected 'import'")?;

        let module = self
            .consume(TokenType::String, "Expected module name")?
            .value;

        let alias = if self.check(TokenType::As) {
            self.advance();
            Some(self.consume(TokenType::Identifier, "Expected alias")?.value)
        } else {
            None
        };

        Ok(ImportStatement {
            module,
            alias,
            line,
        })
    }

    fn parse_package_statement(&mut self) -> Result<PackageStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Pkg, "Expected 'pkg'")?;
        self.consume(TokenType::From, "Expected 'from'")?;

        let ecosystem = self
            .consume(TokenType::Identifier, "Expected ecosystem name")?
            .value;
        let package_name = self
            .consume(TokenType::String, "Expected package name")?
            .value;
        self.consume(TokenType::As, "Expected 'as'")?;
        let alias = self.consume(TokenType::Identifier, "Expected alias")?.value;

        Ok(PackageStatement {
            ecosystem,
            package_name,
            alias,
            line,
        })
    }

    fn parse_fuse_statement(&mut self) -> Result<FuseStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Fuse, "Expected 'fuse'")?;

        let language = self
            .consume(TokenType::Identifier, "Expected language name")?
            .value;
        self.consume(TokenType::LBrace, "Expected '{'")?;

        let mut code = String::new();
        let mut brace_count = 1;

        while !self.is_at_end() && brace_count > 0 {
            let token = self.advance();
            if token.token_type == TokenType::LBrace {
                brace_count += 1;
                code.push('{');
            } else if token.token_type == TokenType::RBrace {
                brace_count -= 1;
                if brace_count > 0 {
                    code.push('}');
                }
            } else {
                code.push_str(&token.value);
                if token.token_type == TokenType::Newline {
                    code.push('\n');
                } else {
                    code.push(' ');
                }
            }
        }

        Ok(FuseStatement {
            language,
            code: code.trim().to_string(),
            line,
        })
    }

    fn parse_struct_declaration(&mut self) -> Result<StructDeclaration, String> {
        let line = self.peek().line;
        let name = self
            .consume(TokenType::Identifier, "Expected struct name")?
            .value;
        self.consume(TokenType::LBrace, "Expected '{'")?;

        let mut fields: Vec<StructField> = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let field_name = self
                .consume(TokenType::Identifier, "Expected field name")?
                .value;
            let field_type = self
                .consume(TokenType::Identifier, "Expected field type")?
                .value;
            fields.push(StructField {
                name: field_name,
                field_type,
            });
        }

        self.consume(TokenType::RBrace, "Expected '}'")?;

        Ok(StructDeclaration { name, fields, line })
    }

    fn parse_method_declaration(&mut self) -> Result<MethodDeclaration, String> {
        let line = self.peek().line;
        let struct_name = self
            .consume(TokenType::Identifier, "Expected struct name")?
            .value;
        self.consume(TokenType::Dot, "Expected '.'")?;
        let method_name = self
            .consume(TokenType::Identifier, "Expected method name")?
            .value;

        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        self.consume(TokenType::Assign, "Expected '='")?;

        let body = self.parse_function_body()?;

        Ok(MethodDeclaration {
            struct_name,
            method_name,
            params,
            body,
            line,
        })
    }

    fn parse_function_declaration(&mut self) -> Result<FunctionDeclaration, String> {
        let line = self.peek().line;
        let name = self
            .consume(TokenType::Identifier, "Expected function name")?
            .value;

        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        self.consume(TokenType::Assign, "Expected '='")?;

        let body = self.parse_function_body()?;

        Ok(FunctionDeclaration {
            name,
            params,
            return_type: None,
            body,
            line,
        })
    }

    fn parse_parameter_list(&mut self) -> Result<Vec<Parameter>, String> {
        let mut params: Vec<Parameter> = Vec::new();

        while !self.check(TokenType::RParen) && !self.is_at_end() {
            let name = self
                .consume(TokenType::Identifier, "Expected parameter name")?
                .value;
            params.push(Parameter {
                name,
                type_annotation: None,
            });

            // Optional comma between parameters
            if self.check(TokenType::Comma) {
                self.advance();
            }
        }

        Ok(params)
    }

    fn parse_function_body(&mut self) -> Result<FunctionBody, String> {
        self.skip_newlines();

        if self.check(TokenType::Indent) {
            Ok(FunctionBody::Block(self.parse_block()?))
        } else {
            Ok(FunctionBody::Expression(self.parse_expression()?))
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<VariableDeclaration, String> {
        let line = self.peek().line;
        let name = self
            .consume(TokenType::Identifier, "Expected variable name")?
            .value;

        let type_annotation = if self.check(TokenType::Identifier) {
            Some(self.advance().value)
        } else {
            None
        };

        self.consume(TokenType::Assign, "Expected '='")?;
        let value = self.parse_expression()?;

        Ok(VariableDeclaration {
            name,
            type_annotation,
            value,
            line,
        })
    }

    fn parse_expression_statement(&mut self) -> Result<ExpressionStatement, String> {
        let line = self.peek().line;
        let expression = self.parse_expression()?;
        Ok(ExpressionStatement { expression, line })
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements: Vec<Statement> = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) {
                    break;
                }

                if let Some(stmt) = self.parse_statement()? {
                    statements.push(stmt);
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(statements)
    }

    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_ternary()
    }

    fn parse_ternary(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_null_coalescing()?;

        if self.check(TokenType::Question) {
            let line = self.peek().line;
            self.advance();
            let consequent = self.parse_expression()?;
            self.consume(TokenType::Colon, "Expected ':' in ternary expression")?;
            let alternate = self.parse_expression()?;

            expr = Expression::TernaryExpression(Box::new(TernaryExpression {
                condition: expr,
                consequent,
                alternate,
                line,
            }));
        }

        Ok(expr)
    }

    fn parse_null_coalescing(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_or()?;

        while self.check(TokenType::DoubleQuestion) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_or()?;
            left = Expression::NullCoalescing(Box::new(NullCoalescing { left, right, line }));
        }

        Ok(left)
    }

    fn parse_or(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_and()?;

        while self.check(TokenType::Or) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_and()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "or".to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_equality()?;

        while self.check(TokenType::And) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_equality()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "and".to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_comparison()?;

        while self.check(TokenType::Equals) || self.check(TokenType::NotEquals) {
            let line = self.peek().line;
            let op = if self.check(TokenType::Equals) {
                "=="
            } else {
                "!="
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: op.to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_or()?;

        while self.check(TokenType::Less)
            || self.check(TokenType::LessEquals)
            || self.check(TokenType::Greater)
            || self.check(TokenType::GreaterEquals)
        {
            let line = self.peek().line;
            let op = match self.peek().token_type {
                TokenType::Less => "<",
                TokenType::LessEquals => "<=",
                TokenType::Greater => ">",
                TokenType::GreaterEquals => ">=",
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_range()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: op.to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_bitwise_or(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_xor()?;

        while self.check(TokenType::BitwiseOr) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_bitwise_xor()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "|".to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_bitwise_xor(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_and()?;

        while self.check(TokenType::BitwiseXor) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_bitwise_and()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "^".to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_bitwise_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_shift()?;

        while self.check(TokenType::BitwiseAnd) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_shift()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "&".to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_range()?;

        while self.check(TokenType::LeftShift) || self.check(TokenType::RightShift) {
            let line = self.peek().line;
            let op = if self.check(TokenType::LeftShift) {
                "<<"
            } else {
                ">>"
            };
            self.advance();
            let right = self.parse_range()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: op.to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_range(&mut self) -> Result<Expression, String> {
        let left = self.parse_term()?;

        if self.check(TokenType::Range) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_term()?;
            return Ok(Expression::RangeExpression(Box::new(RangeExpression {
                start: left,
                end: right,
                line,
            })));
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_factor()?;

        while self.check(TokenType::Plus) || self.check(TokenType::Minus) {
            let line = self.peek().line;
            let op = if self.check(TokenType::Plus) {
                "+"
            } else {
                "-"
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: op.to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_power()?;

        while self.check(TokenType::Star)
            || self.check(TokenType::Slash)
            || self.check(TokenType::Modulo)
        {
            let line = self.peek().line;
            let op = match self.peek().token_type {
                TokenType::Star => "*",
                TokenType::Slash => "/",
                TokenType::Modulo => "%",
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_power()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: op.to_string(),
                left,
                right,
                line,
            }));
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expression, String> {
        let left = self.parse_unary()?;

        if self.check(TokenType::Power) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_power()?; // Right associative
            return Ok(Expression::BinaryExpression(Box::new(BinaryExpression {
                operator: "**".to_string(),
                left,
                right,
                line,
            })));
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, String> {
        if self.check(TokenType::Minus)
            || self.check(TokenType::Not)
            || self.check(TokenType::BitwiseNot)
        {
            let line = self.peek().line;
            let op = if self.check(TokenType::Minus) {
                "-"
            } else if self.check(TokenType::BitwiseNot) {
                "~"
            } else {
                "not"
            };
            self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expression::UnaryExpression(Box::new(UnaryExpression {
                operator: op.to_string(),
                operand,
                line,
            })));
        }

        // Handle typeof
        if self.check(TokenType::Typeof) {
            let line = self.peek().line;
            self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expression::TypeofExpression(Box::new(TypeofExpression {
                operand,
                line,
            })));
        }

        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.check(TokenType::LParen) {
                let line = self.peek().line;
                self.advance();
                let args = self.parse_argument_list()?;
                self.consume(TokenType::RParen, "Expected ')'")?;
                expr = Expression::CallExpression(Box::new(CallExpression {
                    callee: expr,
                    arguments: args,
                    line,
                }));
            } else if self.check(TokenType::Dot) {
                let line = self.peek().line;
                self.advance();
                let property = self
                    .consume(TokenType::Identifier, "Expected property name")?
                    .value;

                // Check for method call
                if self.check(TokenType::LParen) {
                    self.advance();
                    let args = self.parse_argument_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    expr = Expression::CallExpression(Box::new(CallExpression {
                        callee: Expression::MemberExpression(Box::new(MemberExpression {
                            object: expr,
                            property,
                            line,
                        })),
                        arguments: args,
                        line,
                    }));
                } else {
                    expr = Expression::MemberExpression(Box::new(MemberExpression {
                        object: expr,
                        property,
                        line,
                    }));
                }
            } else if self.check(TokenType::LBracket) {
                let line = self.peek().line;
                self.advance();
                let index = self.parse_expression()?;
                self.consume(TokenType::RBracket, "Expected ']'")?;
                expr = Expression::IndexExpression(Box::new(IndexExpression {
                    object: expr,
                    index,
                    line,
                }));
            } else if self.check(TokenType::Instanceof) {
                let line = self.peek().line;
                self.advance();
                let type_name = self
                    .consume(TokenType::Identifier, "Expected type name")?
                    .value;
                expr = Expression::InstanceofExpression(Box::new(InstanceofExpression {
                    left: expr,
                    right: type_name,
                    line,
                }));
            } else if matches!(&expr, Expression::Identifier(_)) && self.can_be_argument() {
                // Handle space-separated function calls: print "Hello"
                let line = match &expr {
                    Expression::Identifier(id) => id.line,
                    _ => 0,
                };
                let arg = self.parse_space_call_argument()?;
                expr = Expression::CallExpression(Box::new(CallExpression {
                    callee: expr,
                    arguments: vec![arg],
                    line,
                }));
                break;
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        let token = self.peek().clone();

        match token.token_type {
            TokenType::Number => {
                self.advance();
                let value: f64 = token.value.parse().map_err(|_| "Invalid number")?;
                Ok(Expression::NumberLiteral(NumberLiteral {
                    value,
                    line: token.line,
                }))
            }
            TokenType::String => {
                self.advance();
                Ok(Expression::StringLiteral(StringLiteral {
                    value: token.value,
                    line: token.line,
                }))
            }
            TokenType::Boolean => {
                self.advance();
                Ok(Expression::BooleanLiteral(BooleanLiteral {
                    value: token.value == "true",
                    line: token.line,
                }))
            }
            TokenType::Null => {
                self.advance();
                Ok(Expression::NullLiteral(NullLiteral { line: token.line }))
            }
            TokenType::Identifier => {
                self.advance();

                // Check for wildcard
                if token.value == "_" {
                    return Ok(Expression::Wildcard(Wildcard { line: token.line }));
                }

                // Check for struct instantiation: StructName { ... }
                if self.check(TokenType::LBrace) && self.is_capitalized(&token.value) {
                    return self.parse_struct_instantiation(&token.value, token.line);
                }

                Ok(Expression::Identifier(Identifier {
                    name: token.value,
                    line: token.line,
                }))
            }
            TokenType::LBracket => {
                self.advance();
                let mut elements: Vec<Expression> = Vec::new();

                while !self.check(TokenType::RBracket) && !self.is_at_end() {
                    elements.push(self.parse_expression()?);
                    if self.check(TokenType::Comma) {
                        self.advance();
                    }
                }

                self.consume(TokenType::RBracket, "Expected ']'")?;
                Ok(Expression::ArrayLiteral(ArrayLiteral {
                    elements,
                    line: token.line,
                }))
            }
            TokenType::LParen => {
                self.advance();

                // Check for lambda: (params) body
                if self.check(TokenType::Identifier) || self.check(TokenType::RParen) {
                    if let Some(lambda) = self.try_parse_lambda(token.line)? {
                        return Ok(lambda);
                    }
                }

                // Regular grouped expression
                let expr = self.parse_expression()?;
                self.consume(TokenType::RParen, "Expected ')'")?;
                Ok(expr)
            }
            _ => Err(format!(
                "Unexpected token: {:?} at line {}",
                token.token_type, token.line
            )),
        }
    }

    fn try_parse_lambda(&mut self, line: usize) -> Result<Option<Expression>, String> {
        let start = self.current;

        // Try to parse parameters
        let mut params: Vec<Parameter> = Vec::new();
        while self.check(TokenType::Identifier) {
            let name = self.advance().value;
            params.push(Parameter {
                name,
                type_annotation: None,
            });
            if self.check(TokenType::Comma) {
                self.advance();
            }
        }

        if self.check(TokenType::RParen) {
            self.advance();

            // Now we should have the body expression
            if !self.check(TokenType::Newline)
                && !self.check(TokenType::Eof)
                && !self.check(TokenType::Comma)
                && !self.check(TokenType::RParen)
            {
                let body = self.parse_expression()?;
                return Ok(Some(Expression::LambdaExpression(Box::new(
                    LambdaExpression { params, body, line },
                ))));
            }
        }

        // Backtrack if lambda parsing failed
        self.current = start;
        Ok(None)
    }

    fn parse_struct_instantiation(
        &mut self,
        struct_name: &str,
        line: usize,
    ) -> Result<Expression, String> {
        self.consume(TokenType::LBrace, "Expected '{'")?;

        let mut fields: Vec<StructFieldValue> = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let field_name = self
                .consume(TokenType::Identifier, "Expected field name")?
                .value;
            let field_value = self.parse_expression()?;
            fields.push(StructFieldValue {
                name: field_name,
                value: field_value,
            });
        }

        self.consume(TokenType::RBrace, "Expected '}'")?;

        Ok(Expression::StructInstantiation(StructInstantiation {
            struct_name: struct_name.to_string(),
            fields,
            line,
        }))
    }

    fn parse_argument_list(&mut self) -> Result<Vec<Expression>, String> {
        let mut args: Vec<Expression> = Vec::new();

        while !self.check(TokenType::RParen) && !self.is_at_end() {
            args.push(self.parse_expression()?);
            if self.check(TokenType::Comma) {
                self.advance();
            }
        }

        Ok(args)
    }

    // Helper methods
    fn peek(&self) -> Token {
        self.tokens.get(self.current).cloned().unwrap_or(Token::new(
            TokenType::Eof,
            String::new(),
            0,
            0,
        ))
    }

    fn peek_next(&self) -> Option<Token> {
        self.tokens.get(self.current + 1).cloned()
    }

    fn peek_n(&self, n: usize) -> Option<Token> {
        self.tokens.get(self.current + n).cloned()
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.tokens
            .get(self.current - 1)
            .cloned()
            .unwrap_or(Token::new(TokenType::Eof, String::new(), 0, 0))
    }

    fn check(&self, token_type: TokenType) -> bool {
        self.peek().token_type == token_type
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<Token, String> {
        if self.check(token_type) {
            Ok(self.advance())
        } else {
            Err(format!(
                "{} at line {}, found {:?}",
                message,
                self.peek().line,
                self.peek().token_type
            ))
        }
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn skip_newlines(&mut self) {
        while self.check(TokenType::Newline) {
            self.advance();
        }
    }

    fn is_capitalized(&self, s: &str) -> bool {
        s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
    }

    fn is_function_declaration(&self) -> bool {
        // Look ahead to find ')' and check if followed by '='
        // Current points to identifier, current+1 is '('
        let mut paren_depth = 1; // We start inside the first paren
        let mut i = self.current + 2; // Start after identifier and opening paren

        while i < self.tokens.len() {
            let token = &self.tokens[i];
            match token.token_type {
                TokenType::LParen => paren_depth += 1,
                TokenType::RParen => {
                    paren_depth -= 1;
                    if paren_depth == 0 {
                        // Check if next non-newline token is '='
                        let mut j = i + 1;
                        while j < self.tokens.len()
                            && self.tokens[j].token_type == TokenType::Newline
                        {
                            j += 1;
                        }
                        return j < self.tokens.len()
                            && self.tokens[j].token_type == TokenType::Assign;
                    }
                }
                _ => {}
            }
            i += 1;
        }

        false
    }

    fn can_be_argument(&self) -> bool {
        // Check if the next token can be an argument to a function call
        // Used for space-separated function calls: print "Hello"
        let t = &self.peek().token_type;
        matches!(
            t,
            TokenType::String
                | TokenType::Number
                | TokenType::Boolean
                | TokenType::Identifier
                | TokenType::LBracket
                | TokenType::LParen
        )
    }

    fn parse_space_call_argument(&mut self) -> Result<Expression, String> {
        // For space-separated function calls, parse a complete expression
        // respecting operator precedence, up to newline
        self.parse_ternary()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    #[test]
    fn test_parse_variable_declaration() {
        let mut lexer = Lexer::new("x = 42\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        assert_eq!(ast.body.len(), 1);
        match &ast.body[0] {
            Statement::VariableDeclaration(decl) => {
                assert_eq!(decl.name, "x");
            }
            _ => panic!("Expected VariableDeclaration"),
        }
    }

    #[test]
    fn test_parse_function_declaration() {
        let mut lexer = Lexer::new("add(a b) = a + b\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        assert_eq!(ast.body.len(), 1);
        match &ast.body[0] {
            Statement::FunctionDeclaration(decl) => {
                assert_eq!(decl.name, "add");
                assert_eq!(decl.params.len(), 2);
            }
            _ => panic!("Expected FunctionDeclaration"),
        }
    }

    #[test]
    fn test_parse_if_statement() {
        let mut lexer = Lexer::new("if x > 0\n  print \"positive\"\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        assert_eq!(ast.body.len(), 1);
        match &ast.body[0] {
            Statement::IfStatement(_) => {}
            _ => panic!("Expected IfStatement"),
        }
    }
}
