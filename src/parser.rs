// GucciLang Parser

use crate::ast::*;
use crate::token::{Token, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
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
            if self.is_at_end() { break; }
            if let Some(stmt) = self.parse_statement()? {
                body.push(stmt);
            }
        }
        Ok(Program { body })
    }

    fn parse_statement(&mut self) -> Result<Option<Statement>, String> {
        if self.check(TokenType::Newline) { self.advance(); return Ok(None); }
        if self.check(TokenType::Dedent) { self.advance(); return Ok(None); }

        // Decorator
        if self.check(TokenType::At) {
            return Ok(Some(self.parse_decorator_statement()?));
        }

        // Control flow
        if self.check(TokenType::If) { return Ok(Some(Statement::IfStatement(self.parse_if_statement()?))); }
        if self.check(TokenType::For) { return Ok(Some(Statement::ForStatement(self.parse_for_statement()?))); }
        if self.check(TokenType::While) { return Ok(Some(Statement::WhileStatement(self.parse_while_statement()?))); }
        if self.check(TokenType::Do) { return Ok(Some(Statement::DoWhileStatement(self.parse_do_while_statement()?))); }
        if self.check(TokenType::Loop) { return Ok(Some(Statement::LoopStatement(self.parse_loop_statement()?))); }
        if self.check(TokenType::Switch) { return Ok(Some(Statement::SwitchStatement(self.parse_switch_statement()?))); }
        if self.check(TokenType::Try) { return Ok(Some(Statement::TryStatement(self.parse_try_statement()?))); }
        if self.check(TokenType::Throw) { return Ok(Some(Statement::ThrowStatement(self.parse_throw_statement()?))); }
        if self.check(TokenType::Match) { return Ok(Some(Statement::MatchStatement(self.parse_match_statement()?))); }
        if self.check(TokenType::Return) { return Ok(Some(Statement::ReturnStatement(self.parse_return_statement()?))); }
        if self.check(TokenType::Break) { return Ok(Some(Statement::BreakStatement(self.parse_break_statement()?))); }
        if self.check(TokenType::Continue) { return Ok(Some(Statement::ContinueStatement(self.parse_continue_statement()?))); }

        // OOP declarations
        if self.check(TokenType::Class) { return Ok(Some(Statement::ClassDeclaration(self.parse_class_declaration()?))); }
        if self.check(TokenType::Abstract) { return Ok(Some(Statement::AbstractClassDeclaration(self.parse_abstract_class_declaration()?))); }
        if self.check(TokenType::Interface) { return Ok(Some(Statement::InterfaceDeclaration(self.parse_interface_declaration()?))); }
        if self.check(TokenType::Trait) { return Ok(Some(Statement::TraitDeclaration(self.parse_trait_declaration()?))); }
        if self.check(TokenType::Mixin) { return Ok(Some(Statement::MixinDeclaration(self.parse_mixin_declaration()?))); }
        if self.check(TokenType::Enum) { return Ok(Some(Statement::EnumDeclaration(self.parse_enum_declaration()?))); }

        // Async function
        if self.check(TokenType::Async) { return self.parse_async_declaration(); }

        // fn / lambda declarations
        if self.check(TokenType::Fn) { return self.parse_fn_declaration(); }

        // Concurrency
        if self.check(TokenType::Spawn) { return Ok(Some(Statement::SpawnStatement(self.parse_spawn_statement()?))); }
        if self.check(TokenType::Defer) { return Ok(Some(Statement::DeferStatement(self.parse_defer_statement()?))); }
        if self.check(TokenType::Channel) { return Ok(Some(Statement::ChannelDeclaration(self.parse_channel_declaration()?))); }
        if self.check(TokenType::Select) { return Ok(Some(Statement::SelectStatement(self.parse_select_statement()?))); }
        if self.check(TokenType::Yield) { return Ok(Some(Statement::YieldStatement(self.parse_yield_statement()?))); }

        // Macro
        if self.check(TokenType::Macro) { return Ok(Some(Statement::MacroDeclaration(self.parse_macro_declaration()?))); }

        // Imports
        if self.check(TokenType::Import) { return Ok(Some(Statement::ImportStatement(self.parse_import_statement()?))); }
        if self.check(TokenType::Pkg) { return Ok(Some(Statement::PackageStatement(self.parse_package_statement()?))); }
        if self.check(TokenType::Fuse) { return Ok(Some(Statement::FuseStatement(self.parse_fuse_statement()?))); }

        // const/let declarations
        if self.check(TokenType::Const) || self.check(TokenType::Let) {
            return self.parse_const_let_declaration();
        }

        // Destructuring: [a, b] = ... or {a, b} = ...
        if self.check(TokenType::LBracket) || self.check(TokenType::LBrace) {
            if self.is_destructuring() {
                return Ok(Some(Statement::DestructuringDeclaration(self.parse_destructuring_declaration(DeclType::Inferred)?)));
            }
        }

        // Identifier-led statements
        if self.check(TokenType::Identifier) {
            return self.parse_identifier_led_statement();
        }

        // Expression statement
        Ok(Some(Statement::ExpressionStatement(self.parse_expression_statement()?)))
    }

    // ============================================================
    // Helper methods
    // ============================================================

    fn peek(&self) -> Token {
        self.tokens.get(self.current).cloned().unwrap_or(Token::new(TokenType::Eof, String::new(), 0, 0))
    }

    fn peek_next(&self) -> Option<Token> {
        self.tokens.get(self.current + 1).cloned()
    }

    fn peek_n(&self, n: usize) -> Option<Token> {
        self.tokens.get(self.current + n).cloned()
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() { self.current += 1; }
        self.tokens.get(self.current - 1).cloned().unwrap_or(Token::new(TokenType::Eof, String::new(), 0, 0))
    }

    fn check(&self, token_type: TokenType) -> bool {
        self.peek().token_type == token_type
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<Token, String> {
        if self.check(token_type) { Ok(self.advance()) }
        else { Err(format!("{} at line {}, found {:?}", message, self.peek().line, self.peek().token_type)) }
    }

    fn is_at_end(&self) -> bool { self.peek().token_type == TokenType::Eof }

    fn skip_newlines(&mut self) { while self.check(TokenType::Newline) { self.advance(); } }

    fn is_capitalized(&self, s: &str) -> bool {
        s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
    }

    fn is_function_declaration(&self) -> bool {
        let mut paren_depth = 1;
        let mut i = self.current + 2;
        while i < self.tokens.len() {
            match self.tokens[i].token_type {
                TokenType::LParen => paren_depth += 1,
                TokenType::RParen => {
                    paren_depth -= 1;
                    if paren_depth == 0 {
                        let mut j = i + 1;
                        while j < self.tokens.len() && self.tokens[j].token_type == TokenType::Newline { j += 1; }
                        return j < self.tokens.len() && self.tokens[j].token_type == TokenType::Assign;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        false
    }

    fn is_destructuring(&self) -> bool {
        let open = self.peek().token_type.clone();
        let close = if open == TokenType::LBracket { TokenType::RBracket } else { TokenType::RBrace };
        let mut depth = 1;
        let mut i = self.current + 1;
        while i < self.tokens.len() && depth > 0 {
            let tt = &self.tokens[i].token_type;
            if *tt == open { depth += 1; }
            else if *tt == close {
                depth -= 1;
                if depth == 0 {
                    let mut j = i + 1;
                    while j < self.tokens.len() && self.tokens[j].token_type == TokenType::Newline { j += 1; }
                    return j < self.tokens.len() && self.tokens[j].token_type == TokenType::Assign;
                }
            }
            i += 1;
        }
        false
    }

    fn can_be_argument(&self) -> bool {
        matches!(self.peek().token_type,
            TokenType::String | TokenType::Number | TokenType::Boolean
            | TokenType::Identifier | TokenType::LBracket | TokenType::LParen
        )
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements: Vec<Statement> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                if let Some(stmt) = self.parse_statement()? { statements.push(stmt); }
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(statements)
    }

    fn parse_parameter_list(&mut self) -> Result<Vec<Parameter>, String> {
        let mut params: Vec<Parameter> = Vec::new();
        while !self.check(TokenType::RParen) && !self.is_at_end() {
            let is_spread = if self.check(TokenType::Spread) { self.advance(); true } else { false };
            let name = self.consume(TokenType::Identifier, "Expected parameter name")?.value;
            let type_annotation = if self.check(TokenType::Colon) {
                self.advance();
                Some(self.consume(TokenType::Identifier, "Expected type")?.value)
            } else { None };
            let default_value = if self.check(TokenType::Assign) {
                self.advance();
                Some(self.parse_expression()?)
            } else { None };
            params.push(Parameter { name, type_annotation, default_value, is_spread });
            if self.check(TokenType::Comma) { self.advance(); }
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

    fn parse_argument_list(&mut self) -> Result<Vec<Expression>, String> {
        let mut args: Vec<Expression> = Vec::new();
        while !self.check(TokenType::RParen) && !self.is_at_end() {
            args.push(self.parse_expression()?);
            if self.check(TokenType::Comma) { self.advance(); }
        }
        Ok(args)
    }

    fn parse_generic_params(&mut self) -> Result<Vec<String>, String> {
        let mut params = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            while !self.check(TokenType::Greater) && !self.is_at_end() {
                params.push(self.consume(TokenType::Identifier, "Expected generic param")?.value);
                if self.check(TokenType::Comma) { self.advance(); }
            }
            self.consume(TokenType::Greater, "Expected '>'")?;
        }
        Ok(params)
    }

    fn parse_visibility(&mut self) -> Visibility {
        if self.check(TokenType::Private) { self.advance(); Visibility::Private }
        else if self.check(TokenType::Protected) { self.advance(); Visibility::Protected }
        else if self.check(TokenType::Public) { self.advance(); Visibility::Public }
        else { Visibility::Public }
    }

    // ============================================================
    // Statement parsers - control flow
    // ============================================================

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
        Ok(IfStatement { condition, consequent, alternate, line })
    }

    fn parse_for_statement(&mut self) -> Result<ForStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::For, "Expected 'for'")?;
        let var_token = self.consume(TokenType::Identifier, "Expected variable name")?;
        if self.check(TokenType::In) { self.advance(); }
        let iterable = self.parse_expression()?;
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(ForStatement { variable: var_token.value, iterable, body, line })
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
        Ok(WhileStatement { condition, body, line })
    }

    fn parse_do_while_statement(&mut self) -> Result<DoWhileStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Do, "Expected 'do'")?;
        self.skip_newlines();
        let body = self.parse_block()?;
        self.skip_newlines();
        self.consume(TokenType::While, "Expected 'while'")?;
        let condition = self.parse_expression()?;
        Ok(DoWhileStatement { body, condition, line })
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
                if self.check(TokenType::Dedent) { break; }
                if self.check(TokenType::Case) {
                    self.advance();
                    let case_value = self.parse_expression()?;
                    self.skip_newlines();
                    let case_body = self.parse_block()?;
                    cases.push(SwitchCase { value: case_value, body: case_body });
                } else if self.check(TokenType::Default) {
                    self.advance();
                    self.skip_newlines();
                    default = Some(self.parse_block()?);
                } else { break; }
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(SwitchStatement { value, cases, default, line })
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
            if self.check(TokenType::Identifier) { catch_param = Some(self.advance().value); }
            self.skip_newlines();
            catch_block = Some(self.parse_block()?);
        }
        self.skip_newlines();
        if self.check(TokenType::Finally) {
            self.advance();
            self.skip_newlines();
            finally_block = Some(self.parse_block()?);
        }
        Ok(TryStatement { try_block, catch_param, catch_block, finally_block, line })
    }

    fn parse_throw_statement(&mut self) -> Result<ThrowStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Throw, "Expected 'throw'")?;
        let value = self.parse_expression()?;
        Ok(ThrowStatement { value, line })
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
                if self.check(TokenType::Dedent) { break; }
                let pattern = if self.check(TokenType::Identifier) && self.peek().value == "_" {
                    self.advance();
                    MatchPattern::Wildcard
                } else {
                    MatchPattern::Expression(self.parse_expression()?)
                };
                let guard = if self.check(TokenType::Where) {
                    self.advance();
                    Some(self.parse_expression()?)
                } else { None };
                self.consume(TokenType::Arrow, "Expected '->' in match case")?;
                self.skip_newlines();
                let body = if self.check(TokenType::Indent) {
                    MatchCaseBody::Block(self.parse_block()?)
                } else {
                    MatchCaseBody::Expression(self.parse_expression()?)
                };
                cases.push(MatchCase { pattern, guard, body });
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(MatchStatement { value, cases, line })
    }

    fn parse_return_statement(&mut self) -> Result<ReturnStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Return, "Expected 'return'")?;
        let value = if !self.check(TokenType::Newline) && !self.check(TokenType::Eof) && !self.check(TokenType::Dedent) {
            Some(self.parse_expression()?)
        } else { None };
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

    // ============================================================
    // Statement parsers - declarations
    // ============================================================

    fn parse_class_declaration(&mut self) -> Result<ClassDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Class, "Expected 'class'")?;
        let name = self.consume(TokenType::Identifier, "Expected class name")?.value;
        let parent = if self.check(TokenType::Extends) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected parent class")?.value) } else { None };
        let mut implements = Vec::new();
        if self.check(TokenType::Implements) {
            self.advance();
            implements.push(self.consume(TokenType::Identifier, "Expected interface name")?.value);
            while self.check(TokenType::Comma) { self.advance(); implements.push(self.consume(TokenType::Identifier, "Expected interface name")?.value); }
        }
        let mut mixins = Vec::new();
        if self.check(TokenType::With) {
            self.advance();
            mixins.push(self.consume(TokenType::Identifier, "Expected mixin name")?.value);
            while self.check(TokenType::Comma) { self.advance(); mixins.push(self.consume(TokenType::Identifier, "Expected mixin name")?.value); }
        }
        self.skip_newlines();
        let mut fields: Vec<ClassField> = Vec::new();
        let mut methods: Vec<ClassMethod> = Vec::new();
        let mut static_methods: Vec<ClassMethod> = Vec::new();
        let mut static_fields: Vec<ClassField> = Vec::new();
        let mut constructor: Option<ClassMethod> = None;
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let visibility = self.parse_visibility();
                let is_static = if self.check(TokenType::Static) { self.advance(); true } else { false };
                let is_async = if self.check(TokenType::Async) { self.advance(); true } else { false };
                let member_name = self.consume(TokenType::Identifier, "Expected member name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let params = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    self.consume(TokenType::Assign, "Expected '='")?;
                    let body = self.parse_function_body()?;
                    let method = ClassMethod { name: member_name.clone(), params, body, visibility, is_static, is_async };
                    if member_name == "init" || member_name == "constructor" {
                        constructor = Some(method);
                    } else if is_static {
                        static_methods.push(method);
                    } else {
                        methods.push(method);
                    }
                } else {
                    let field_type = self.consume(TokenType::Identifier, "Expected field type")?.value;
                    let default_value = if self.check(TokenType::Assign) { self.advance(); Some(self.parse_expression()?) } else { None };
                    let field = ClassField { name: member_name, field_type, visibility, default_value };
                    if is_static { static_fields.push(field); } else { fields.push(field); }
                }
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(ClassDeclaration { name, parent, implements, mixins, fields, methods, static_methods, static_fields, constructor, line })
    }

    fn parse_abstract_class_declaration(&mut self) -> Result<AbstractClassDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Abstract, "Expected 'abstract'")?;
        self.consume(TokenType::Class, "Expected 'class'")?;
        let name = self.consume(TokenType::Identifier, "Expected class name")?.value;
        let parent = if self.check(TokenType::Extends) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected parent")?.value) } else { None };
        self.skip_newlines();
        let mut fields: Vec<ClassField> = Vec::new();
        let mut methods: Vec<ClassMethod> = Vec::new();
        let mut abstract_methods: Vec<InterfaceMethod> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let is_abstract = if self.check(TokenType::Abstract) { self.advance(); true } else { false };
                let member_name = self.consume(TokenType::Identifier, "Expected member name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let params = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    let return_type = if self.check(TokenType::Arrow) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected return type")?.value) } else { None };
                    if is_abstract {
                        abstract_methods.push(InterfaceMethod { name: member_name, params, return_type });
                    } else {
                        self.consume(TokenType::Assign, "Expected '='")?;
                        let body = self.parse_function_body()?;
                        methods.push(ClassMethod { name: member_name, params, body, visibility: Visibility::Public, is_static: false, is_async: false });
                    }
                } else {
                    let field_type = self.consume(TokenType::Identifier, "Expected field type")?.value;
                    fields.push(ClassField { name: member_name, field_type, visibility: Visibility::Public, default_value: None });
                }
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(AbstractClassDeclaration { name, parent, fields, methods, abstract_methods, line })
    }

    fn parse_interface_declaration(&mut self) -> Result<InterfaceDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Interface, "Expected 'interface'")?;
        let name = self.consume(TokenType::Identifier, "Expected interface name")?.value;
        let generic_params = self.parse_generic_params()?;
        let mut extends = Vec::new();
        if self.check(TokenType::Extends) {
            self.advance();
            extends.push(self.consume(TokenType::Identifier, "Expected interface name")?.value);
            while self.check(TokenType::Comma) { self.advance(); extends.push(self.consume(TokenType::Identifier, "Expected interface name")?.value); }
        }
        self.skip_newlines();
        let mut methods: Vec<InterfaceMethod> = Vec::new();
        let mut properties: Vec<InterfaceProperty> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let member_name = self.consume(TokenType::Identifier, "Expected member name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let params = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    let return_type = if self.check(TokenType::Arrow) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected return type")?.value) } else { None };
                    methods.push(InterfaceMethod { name: member_name, params, return_type });
                } else {
                    let prop_type = self.consume(TokenType::Identifier, "Expected property type")?.value;
                    properties.push(InterfaceProperty { name: member_name, prop_type });
                }
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(InterfaceDeclaration { name, generic_params, extends, methods, properties, line })
    }

    fn parse_trait_declaration(&mut self) -> Result<TraitDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Trait, "Expected 'trait'")?;
        let name = self.consume(TokenType::Identifier, "Expected trait name")?.value;
        let generic_params = self.parse_generic_params()?;
        self.skip_newlines();
        let mut methods: Vec<TraitMethod> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let method_name = self.consume(TokenType::Identifier, "Expected method name")?.value;
                self.consume(TokenType::LParen, "Expected '('")?;
                let params = self.parse_parameter_list()?;
                self.consume(TokenType::RParen, "Expected ')'")?;
                let return_type = if self.check(TokenType::Arrow) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected return type")?.value) } else { None };
                let default_body = if self.check(TokenType::Assign) { self.advance(); Some(self.parse_function_body()?) } else { None };
                methods.push(TraitMethod { name: method_name, params, return_type, default_body });
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(TraitDeclaration { name, generic_params, methods, line })
    }

    fn parse_mixin_declaration(&mut self) -> Result<MixinDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Mixin, "Expected 'mixin'")?;
        let name = self.consume(TokenType::Identifier, "Expected mixin name")?.value;
        self.skip_newlines();
        let mut methods: Vec<ClassMethod> = Vec::new();
        let mut fields: Vec<ClassField> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let member_name = self.consume(TokenType::Identifier, "Expected member name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let params = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    self.consume(TokenType::Assign, "Expected '='")?;
                    let body = self.parse_function_body()?;
                    methods.push(ClassMethod { name: member_name, params, body, visibility: Visibility::Public, is_static: false, is_async: false });
                } else {
                    let field_type = self.consume(TokenType::Identifier, "Expected field type")?.value;
                    fields.push(ClassField { name: member_name, field_type, visibility: Visibility::Public, default_value: None });
                }
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(MixinDeclaration { name, methods, fields, line })
    }

    fn parse_enum_declaration(&mut self) -> Result<EnumDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Enum, "Expected 'enum'")?;
        let name = self.consume(TokenType::Identifier, "Expected enum name")?.value;
        self.skip_newlines();
        let mut variants: Vec<EnumVariant> = Vec::new();
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                let variant_name = self.consume(TokenType::Identifier, "Expected variant name")?.value;
                let mut variant_fields: Vec<String> = Vec::new();
                if self.check(TokenType::LParen) {
                    self.advance();
                    while !self.check(TokenType::RParen) && !self.is_at_end() {
                        variant_fields.push(self.consume(TokenType::Identifier, "Expected field")?.value);
                        if self.check(TokenType::Comma) { self.advance(); }
                    }
                    self.consume(TokenType::RParen, "Expected ')'")?;
                }
                variants.push(EnumVariant { name: variant_name, fields: variant_fields });
                self.skip_newlines();
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(EnumDeclaration { name, variants, line })
    }

    // ============================================================
    // Statement parsers - async, fn, concurrency, etc.
    // ============================================================

    fn parse_async_declaration(&mut self) -> Result<Option<Statement>, String> {
        let line = self.peek().line;
        self.consume(TokenType::Async, "Expected 'async'")?;
        if self.check(TokenType::Fn) {
            self.advance();
        }
        let name = self.consume(TokenType::Identifier, "Expected function name")?.value;
        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        let generic_params = self.parse_generic_params()?;
        self.consume(TokenType::Assign, "Expected '='")?;
        let body = self.parse_function_body()?;
        Ok(Some(Statement::FunctionDeclaration(FunctionDeclaration {
            name, params, return_type: None, body, is_async: true, generic_params, line,
        })))
    }

    fn parse_fn_declaration(&mut self) -> Result<Option<Statement>, String> {
        let line = self.peek().line;
        self.consume(TokenType::Fn, "Expected 'fn'")?;
        let name = self.consume(TokenType::Identifier, "Expected function name")?.value;
        let generic_params = self.parse_generic_params()?;
        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        let return_type = if self.check(TokenType::Arrow) {
            self.advance();
            Some(self.consume(TokenType::Identifier, "Expected return type")?.value)
        } else { None };
        self.consume(TokenType::Assign, "Expected '='")?;
        let body = self.parse_function_body()?;
        Ok(Some(Statement::FunctionDeclaration(FunctionDeclaration {
            name, params, return_type, body, is_async: false, generic_params, line,
        })))
    }

    fn parse_spawn_statement(&mut self) -> Result<SpawnStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Spawn, "Expected 'spawn'")?;
        let expression = self.parse_expression()?;
        Ok(SpawnStatement { expression, line })
    }

    fn parse_defer_statement(&mut self) -> Result<DeferStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Defer, "Expected 'defer'")?;
        let stmt = self.parse_statement()?;
        let body = stmt.unwrap_or(Statement::ExpressionStatement(ExpressionStatement {
            expression: Expression::NullLiteral(NullLiteral { line }), line,
        }));
        Ok(DeferStatement { body: Box::new(body), line })
    }

    fn parse_channel_declaration(&mut self) -> Result<ChannelDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Channel, "Expected 'channel'")?;
        let name = self.consume(TokenType::Identifier, "Expected channel name")?.value;
        let channel_type = if self.check(TokenType::Less) {
            self.advance();
            let t = self.consume(TokenType::Identifier, "Expected type")?.value;
            self.consume(TokenType::Greater, "Expected '>'")?;
            Some(t)
        } else { None };
        let buffer_size = if self.check(TokenType::LParen) {
            self.advance();
            let size = self.parse_expression()?;
            self.consume(TokenType::RParen, "Expected ')'")?;
            Some(size)
        } else { None };
        Ok(ChannelDeclaration { name, channel_type, buffer_size, line })
    }

    fn parse_select_statement(&mut self) -> Result<SelectStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Select, "Expected 'select'")?;
        self.skip_newlines();
        let mut cases: Vec<SelectCase> = Vec::new();
        let mut default: Option<Vec<Statement>> = None;
        if self.check(TokenType::Indent) {
            self.advance();
            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();
                if self.check(TokenType::Dedent) { break; }
                if self.check(TokenType::Default) {
                    self.advance();
                    self.skip_newlines();
                    default = Some(self.parse_block()?);
                } else {
                    let channel = self.consume(TokenType::Identifier, "Expected channel name")?.value;
                    let (variable, is_send, send_value) = if self.check(TokenType::Arrow) {
                        self.advance();
                        let var = self.consume(TokenType::Identifier, "Expected variable")?.value;
                        (Some(var), false, None)
                    } else if self.check(TokenType::Less) {
                        self.advance();
                        self.consume(TokenType::Minus, "Expected '-'")?;
                        let val = self.parse_expression()?;
                        (None, true, Some(val))
                    } else {
                        (None, false, None)
                    };
                    self.skip_newlines();
                    let body = self.parse_block()?;
                    cases.push(SelectCase { channel, variable, is_send, send_value, body });
                }
            }
            if self.check(TokenType::Dedent) { self.advance(); }
        }
        Ok(SelectStatement { cases, default, line })
    }

    fn parse_yield_statement(&mut self) -> Result<YieldStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Yield, "Expected 'yield'")?;
        let value = if !self.check(TokenType::Newline) && !self.check(TokenType::Eof) {
            Some(self.parse_expression()?)
        } else { None };
        Ok(YieldStatement { value, line })
    }

    fn parse_macro_declaration(&mut self) -> Result<MacroDeclaration, String> {
        let line = self.peek().line;
        self.consume(TokenType::Macro, "Expected 'macro'")?;
        let name = self.consume(TokenType::Identifier, "Expected macro name")?.value;
        self.consume(TokenType::LParen, "Expected '('")?;
        let mut params = Vec::new();
        while !self.check(TokenType::RParen) && !self.is_at_end() {
            params.push(self.consume(TokenType::Identifier, "Expected param")?.value);
            if self.check(TokenType::Comma) { self.advance(); }
        }
        self.consume(TokenType::RParen, "Expected ')'")?;
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(MacroDeclaration { name, params, body, line })
    }

    fn parse_decorator_statement(&mut self) -> Result<Statement, String> {
        let line = self.peek().line;
        self.consume(TokenType::At, "Expected '@'")?;
        let name = self.consume(TokenType::Identifier, "Expected decorator name")?.value;
        let arguments = if self.check(TokenType::LParen) {
            self.advance();
            let args = self.parse_argument_list()?;
            self.consume(TokenType::RParen, "Expected ')'")?;
            args
        } else { Vec::new() };
        self.skip_newlines();
        let target = self.parse_statement()?.unwrap_or(Statement::ExpressionStatement(
            ExpressionStatement { expression: Expression::NullLiteral(NullLiteral { line }), line }
        ));
        Ok(Statement::DecoratorStatement(DecoratorStatement { name, arguments, target: Box::new(target), line }))
    }

    // ============================================================
    // Statement parsers - imports, variables, identifier-led
    // ============================================================

    fn parse_import_statement(&mut self) -> Result<ImportStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Import, "Expected 'import'")?;
        let module = self.consume(TokenType::String, "Expected module name")?.value;
        let alias = if self.check(TokenType::As) { self.advance(); Some(self.consume(TokenType::Identifier, "Expected alias")?.value) } else { None };
        Ok(ImportStatement { module, alias, line })
    }

    fn parse_package_statement(&mut self) -> Result<PackageStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Pkg, "Expected 'pkg'")?;
        self.consume(TokenType::From, "Expected 'from'")?;
        let ecosystem = self.consume(TokenType::Identifier, "Expected ecosystem")?.value;
        let package_name = self.consume(TokenType::String, "Expected package name")?.value;
        self.consume(TokenType::As, "Expected 'as'")?;
        let alias = self.consume(TokenType::Identifier, "Expected alias")?.value;
        Ok(PackageStatement { ecosystem, package_name, alias, line })
    }

    fn parse_fuse_statement(&mut self) -> Result<FuseStatement, String> {
        let line = self.peek().line;
        self.consume(TokenType::Fuse, "Expected 'fuse'")?;
        let language = self.consume(TokenType::Identifier, "Expected language")?.value;
        self.consume(TokenType::LBrace, "Expected '{'")?;
        let mut code = String::new();
        let mut brace_count = 1;
        while !self.is_at_end() && brace_count > 0 {
            let token = self.advance();
            if token.token_type == TokenType::LBrace { brace_count += 1; code.push('{'); }
            else if token.token_type == TokenType::RBrace {
                brace_count -= 1;
                if brace_count > 0 { code.push('}'); }
            } else {
                code.push_str(&token.value);
                if token.token_type == TokenType::Newline { code.push('\n'); } else { code.push(' '); }
            }
        }
        Ok(FuseStatement { language, code: code.trim().to_string(), line })
    }

    fn parse_const_let_declaration(&mut self) -> Result<Option<Statement>, String> {
        let line = self.peek().line;
        let decl_type = if self.check(TokenType::Const) { self.advance(); DeclType::Const }
        else { self.advance(); DeclType::Let };
        let mutable = if self.check(TokenType::Mut) { self.advance(); true } else { false };

        // Check for destructuring: const [a, b] = ... or let {x, y} = ...
        if self.check(TokenType::LBracket) || self.check(TokenType::LBrace) {
            return Ok(Some(Statement::DestructuringDeclaration(self.parse_destructuring_declaration(decl_type)?)));
        }

        let name = self.consume(TokenType::Identifier, "Expected variable name")?.value;
        let type_annotation = if self.check(TokenType::Colon) {
            self.advance();
            Some(self.consume(TokenType::Identifier, "Expected type")?.value)
        } else { None };
        self.consume(TokenType::Assign, "Expected '='")?;
        let value = self.parse_expression()?;
        Ok(Some(Statement::VariableDeclaration(VariableDeclaration {
            name, type_annotation, value, mutable, decl_type, line,
        })))
    }

    fn parse_destructuring_declaration(&mut self, decl_type: DeclType) -> Result<DestructuringDeclaration, String> {
        let line = self.peek().line;
        let pattern = if self.check(TokenType::LBracket) {
            self.advance();
            let mut names = Vec::new();
            while !self.check(TokenType::RBracket) && !self.is_at_end() {
                names.push(self.consume(TokenType::Identifier, "Expected name")?.value);
                if self.check(TokenType::Comma) { self.advance(); }
            }
            self.consume(TokenType::RBracket, "Expected ']'")?;
            DestructurePattern::Array(names)
        } else {
            self.consume(TokenType::LBrace, "Expected '{'")?;
            let mut fields = Vec::new();
            while !self.check(TokenType::RBrace) && !self.is_at_end() {
                let key = self.consume(TokenType::Identifier, "Expected key")?.value;
                let alias = if self.check(TokenType::Colon) {
                    self.advance();
                    Some(self.consume(TokenType::Identifier, "Expected alias")?.value)
                } else { None };
                fields.push(ObjectPatternField { key, alias });
                if self.check(TokenType::Comma) { self.advance(); }
            }
            self.consume(TokenType::RBrace, "Expected '}'")?;
            DestructurePattern::Object(fields)
        };
        self.consume(TokenType::Assign, "Expected '='")?;
        let value = self.parse_expression()?;
        Ok(DestructuringDeclaration { pattern, value, decl_type, line })
    }

    fn parse_variable_declaration(&mut self) -> Result<VariableDeclaration, String> {
        let line = self.peek().line;
        let name = self.consume(TokenType::Identifier, "Expected variable name")?.value;
        let type_annotation = if self.check(TokenType::Identifier) && self.peek_next().map(|t| t.token_type == TokenType::Assign).unwrap_or(false) {
            Some(self.advance().value)
        } else { None };
        self.consume(TokenType::Assign, "Expected '='")?;
        let value = self.parse_expression()?;
        Ok(VariableDeclaration { name, type_annotation, value, mutable: true, decl_type: DeclType::Inferred, line })
    }

    fn parse_function_declaration(&mut self) -> Result<FunctionDeclaration, String> {
        let line = self.peek().line;
        let name = self.consume(TokenType::Identifier, "Expected function name")?.value;
        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        self.consume(TokenType::Assign, "Expected '='")?;
        let body = self.parse_function_body()?;
        Ok(FunctionDeclaration { name, params, return_type: None, body, is_async: false, generic_params: Vec::new(), line })
    }

    fn parse_struct_declaration(&mut self) -> Result<StructDeclaration, String> {
        let line = self.peek().line;
        let name = self.consume(TokenType::Identifier, "Expected struct name")?.value;
        self.consume(TokenType::LBrace, "Expected '{'")?;
        let mut fields: Vec<StructField> = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let field_name = self.consume(TokenType::Identifier, "Expected field name")?.value;
            let field_type = self.consume(TokenType::Identifier, "Expected field type")?.value;
            fields.push(StructField { name: field_name, field_type });
        }
        self.consume(TokenType::RBrace, "Expected '}'")?;
        Ok(StructDeclaration { name, fields, line })
    }

    fn parse_method_declaration(&mut self) -> Result<MethodDeclaration, String> {
        let line = self.peek().line;
        let struct_name = self.consume(TokenType::Identifier, "Expected struct name")?.value;
        self.consume(TokenType::Dot, "Expected '.'")?;
        let method_name = self.consume(TokenType::Identifier, "Expected method name")?.value;
        self.consume(TokenType::LParen, "Expected '('")?;
        let params = self.parse_parameter_list()?;
        self.consume(TokenType::RParen, "Expected ')'")?;
        self.consume(TokenType::Assign, "Expected '='")?;
        let body = self.parse_function_body()?;
        Ok(MethodDeclaration { struct_name, method_name, params, body, line })
    }

    fn parse_identifier_led_statement(&mut self) -> Result<Option<Statement>, String> {
        let next = self.peek_next();
        let next_next = self.peek_n(2);
        let token = self.peek();

        // Struct declaration: User { name String age Int }
        if let Some(ref next_tok) = next {
            if next_tok.token_type == TokenType::LBrace && self.is_capitalized(&token.value) {
                return Ok(Some(Statement::StructDeclaration(self.parse_struct_declaration()?)));
            }
        }
        // Method declaration: User.greet(self) = ...
        if let Some(ref next_tok) = next {
            if next_tok.token_type == TokenType::Dot && self.is_capitalized(&token.value) {
                return Ok(Some(Statement::MethodDeclaration(self.parse_method_declaration()?)));
            }
        }
        // Function declaration: name(params) = body
        if let Some(ref next_tok) = next {
            if next_tok.token_type == TokenType::LParen && self.is_function_declaration() {
                return Ok(Some(Statement::FunctionDeclaration(self.parse_function_declaration()?)));
            }
        }
        // Variable declaration: name = value or name Type = value
        if let Some(ref next_tok) = next {
            if next_tok.token_type == TokenType::Assign {
                return Ok(Some(Statement::VariableDeclaration(self.parse_variable_declaration()?)));
            }
            if next_tok.token_type == TokenType::Identifier {
                if let Some(ref nnt) = next_next {
                    if nnt.token_type == TokenType::Assign {
                        return Ok(Some(Statement::VariableDeclaration(self.parse_variable_declaration()?)));
                    }
                }
            }
        }
        // Expression statement
        Ok(Some(Statement::ExpressionStatement(self.parse_expression_statement()?)))
    }

    fn parse_expression_statement(&mut self) -> Result<ExpressionStatement, String> {
        let line = self.peek().line;
        let expression = self.parse_expression()?;
        Ok(ExpressionStatement { expression, line })
    }

    // ============================================================
    // Expression parsing - precedence climbing
    // ============================================================

    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_pipe()
    }

    fn parse_pipe(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_assignment()?;
        while self.check(TokenType::PipeOp) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_assignment()?;
            expr = Expression::PipeExpression(Box::new(PipeExpression { left: expr, right, line }));
        }
        Ok(expr)
    }

    fn parse_assignment(&mut self) -> Result<Expression, String> {
        let expr = self.parse_ternary()?;
        if self.check(TokenType::Assign) {
            let line = self.peek().line;
            self.advance();
            let value = self.parse_assignment()?;
            return Ok(Expression::AssignmentExpression(Box::new(AssignmentExpression {
                target: Box::new(expr), value, line,
            })));
        }
        if self.check(TokenType::PlusAssign) || self.check(TokenType::MinusAssign)
            || self.check(TokenType::StarAssign) || self.check(TokenType::SlashAssign)
            || self.check(TokenType::ModuloAssign) || self.check(TokenType::PowerAssign)
        {
            let line = self.peek().line;
            let op = self.advance().value;
            let value = self.parse_assignment()?;
            return Ok(Expression::CompoundAssignmentExpression(Box::new(CompoundAssignmentExpression {
                target: Box::new(expr), operator: op, value, line,
            })));
        }
        Ok(expr)
    }

    fn parse_ternary(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_null_coalescing()?;
        if self.check(TokenType::Question) {
            let line = self.peek().line;
            self.advance();
            let consequent = self.parse_expression()?;
            self.consume(TokenType::Colon, "Expected ':' in ternary")?;
            let alternate = self.parse_expression()?;
            expr = Expression::TernaryExpression(Box::new(TernaryExpression { condition: expr, consequent, alternate, line }));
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
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: "or".to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_equality()?;
        while self.check(TokenType::And) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_equality()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: "and".to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_comparison()?;
        while self.check(TokenType::Equals) || self.check(TokenType::NotEquals) {
            let line = self.peek().line;
            let op = if self.check(TokenType::Equals) { "==" } else { "!=" };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: op.to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_is_instanceof()?;
        while self.check(TokenType::Less) || self.check(TokenType::LessEquals)
            || self.check(TokenType::Greater) || self.check(TokenType::GreaterEquals)
        {
            let line = self.peek().line;
            let op = match self.peek().token_type {
                TokenType::Less => "<", TokenType::LessEquals => "<=",
                TokenType::Greater => ">", TokenType::GreaterEquals => ">=",
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_is_instanceof()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: op.to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_is_instanceof(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_or()?;
        if self.check(TokenType::Is) {
            let line = self.peek().line;
            self.advance();
            let type_name = self.consume(TokenType::Identifier, "Expected type name")?.value;
            left = Expression::IsExpression(Box::new(IsExpression { left, type_name, line }));
        } else if self.check(TokenType::Instanceof) {
            let line = self.peek().line;
            self.advance();
            let type_name = self.consume(TokenType::Identifier, "Expected type name")?.value;
            left = Expression::InstanceofExpression(Box::new(InstanceofExpression { left, right: type_name, line }));
        }
        Ok(left)
    }

    fn parse_bitwise_or(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_xor()?;
        while self.check(TokenType::BitwiseOr) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_bitwise_xor()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: "|".to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_bitwise_xor(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_bitwise_and()?;
        while self.check(TokenType::BitwiseXor) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_bitwise_and()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: "^".to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_bitwise_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_shift()?;
        while self.check(TokenType::BitwiseAnd) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_shift()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: "&".to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_range()?;
        while self.check(TokenType::LeftShift) || self.check(TokenType::RightShift) {
            let line = self.peek().line;
            let op = if self.check(TokenType::LeftShift) { "<<" } else { ">>" };
            self.advance();
            let right = self.parse_range()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: op.to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_range(&mut self) -> Result<Expression, String> {
        let left = self.parse_term()?;
        if self.check(TokenType::Range) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_term()?;
            return Ok(Expression::RangeExpression(Box::new(RangeExpression { start: left, end: right, line })));
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_factor()?;
        while self.check(TokenType::Plus) || self.check(TokenType::Minus) {
            let line = self.peek().line;
            let op = if self.check(TokenType::Plus) { "+" } else { "-" };
            self.advance();
            let right = self.parse_factor()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: op.to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_power()?;
        while self.check(TokenType::Star) || self.check(TokenType::Slash)
            || self.check(TokenType::Modulo) || self.check(TokenType::DoubleSlash)
        {
            let line = self.peek().line;
            let op = match self.peek().token_type {
                TokenType::Star => "*", TokenType::Slash => "/",
                TokenType::Modulo => "%", TokenType::DoubleSlash => "//",
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_power()?;
            left = Expression::BinaryExpression(Box::new(BinaryExpression { operator: op.to_string(), left, right, line }));
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expression, String> {
        let left = self.parse_unary()?;
        if self.check(TokenType::Power) {
            let line = self.peek().line;
            self.advance();
            let right = self.parse_power()?;
            return Ok(Expression::BinaryExpression(Box::new(BinaryExpression { operator: "**".to_string(), left, right, line })));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, String> {
        if self.check(TokenType::Minus) || self.check(TokenType::Not) || self.check(TokenType::BitwiseNot) {
            let line = self.peek().line;
            let op = match self.peek().token_type {
                TokenType::Minus => "-", TokenType::BitwiseNot => "~", _ => "not",
            };
            self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expression::UnaryExpression(Box::new(UnaryExpression { operator: op.to_string(), operand, line })));
        }
        if self.check(TokenType::Typeof) {
            let line = self.peek().line;
            self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expression::TypeofExpression(Box::new(TypeofExpression { operand, line })));
        }
        if self.check(TokenType::Await) {
            let line = self.peek().line;
            self.advance();
            let expression = self.parse_unary()?;
            return Ok(Expression::AwaitExpression(Box::new(AwaitExpression { expression, line })));
        }
        if self.check(TokenType::Spread) {
            let line = self.peek().line;
            self.advance();
            let expression = self.parse_unary()?;
            return Ok(Expression::SpreadExpression(Box::new(SpreadExpression { expression, line })));
        }
        self.parse_postfix()
    }

    // ============================================================
    // Postfix and primary expressions
    // ============================================================

    fn parse_postfix(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.check(TokenType::LParen) {
                let line = self.peek().line;
                self.advance();
                let args = self.parse_argument_list()?;
                self.consume(TokenType::RParen, "Expected ')'")?;
                expr = Expression::CallExpression(Box::new(CallExpression { callee: expr, arguments: args, line }));
            } else if self.check(TokenType::Dot) {
                let line = self.peek().line;
                self.advance();
                let property = self.consume(TokenType::Identifier, "Expected property name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let args = self.parse_argument_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    expr = Expression::CallExpression(Box::new(CallExpression {
                        callee: Expression::MemberExpression(Box::new(MemberExpression { object: expr, property, line })),
                        arguments: args, line,
                    }));
                } else {
                    expr = Expression::MemberExpression(Box::new(MemberExpression { object: expr, property, line }));
                }
            } else if self.check(TokenType::OptionalChain) {
                let line = self.peek().line;
                self.advance();
                let property = self.consume(TokenType::Identifier, "Expected property name")?.value;
                if self.check(TokenType::LParen) {
                    self.advance();
                    let args = self.parse_argument_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    expr = Expression::CallExpression(Box::new(CallExpression {
                        callee: Expression::OptionalChainExpression(Box::new(OptionalChainExpression { object: expr, property, line })),
                        arguments: args, line,
                    }));
                } else {
                    expr = Expression::OptionalChainExpression(Box::new(OptionalChainExpression { object: expr, property, line }));
                }
            } else if self.check(TokenType::LBracket) {
                let line = self.peek().line;
                self.advance();
                let index = self.parse_expression()?;
                self.consume(TokenType::RBracket, "Expected ']'")?;
                expr = Expression::IndexExpression(Box::new(IndexExpression { object: expr, index, line }));
            } else if self.check(TokenType::Increment) || self.check(TokenType::Decrement) {
                let line = self.peek().line;
                let op = self.advance().value;
                expr = Expression::PostfixExpression(Box::new(PostfixExpression { operator: op, operand: expr, line }));
            } else if self.check(TokenType::Instanceof) {
                let line = self.peek().line;
                self.advance();
                let type_name = self.consume(TokenType::Identifier, "Expected type name")?.value;
                expr = Expression::InstanceofExpression(Box::new(InstanceofExpression { left: expr, right: type_name, line }));
            } else if matches!(&expr, Expression::Identifier(_)) && self.can_be_argument() {
                let line = match &expr { Expression::Identifier(id) => id.line, _ => 0 };
                let arg = self.parse_space_call_argument()?;
                expr = Expression::CallExpression(Box::new(CallExpression { callee: expr, arguments: vec![arg], line }));
                break;
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_space_call_argument(&mut self) -> Result<Expression, String> {
        self.parse_ternary()
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        let token = self.peek().clone();

        match token.token_type {
            TokenType::Number => {
                self.advance();
                let value: f64 = token.value.replace('_', "").parse().map_err(|_| format!("Invalid number: {}", token.value))?;
                Ok(Expression::NumberLiteral(NumberLiteral { value, line: token.line }))
            }
            TokenType::String => {
                self.advance();
                Ok(Expression::StringLiteral(StringLiteral { value: token.value, line: token.line }))
            }
            TokenType::Boolean => {
                self.advance();
                Ok(Expression::BooleanLiteral(BooleanLiteral { value: token.value == "true", line: token.line }))
            }
            TokenType::Null => {
                self.advance();
                Ok(Expression::NullLiteral(NullLiteral { line: token.line }))
            }
            TokenType::Identifier => {
                self.advance();
                if token.value == "_" {
                    return Ok(Expression::Wildcard(Wildcard { line: token.line }));
                }
                // Struct instantiation: Name { ... }
                if self.check(TokenType::LBrace) && self.is_capitalized(&token.value) {
                    return self.parse_struct_instantiation(&token.value, token.line);
                }
                Ok(Expression::Identifier(Identifier { name: token.value, line: token.line }))
            }
            TokenType::New => {
                self.advance();
                let line = token.line;
                let class_name = self.consume(TokenType::Identifier, "Expected class name")?.value;
                self.consume(TokenType::LParen, "Expected '('")?;
                let arguments = self.parse_argument_list()?;
                self.consume(TokenType::RParen, "Expected ')'")?;
                Ok(Expression::NewExpression(Box::new(NewExpression { class_name, arguments, line })))
            }
            TokenType::LBracket => {
                self.advance();
                let line = token.line;
                // Check for list comprehension: [expr for x in iter]
                if !self.check(TokenType::RBracket) {
                    let first = self.parse_expression()?;
                    if self.check(TokenType::For) {
                        self.advance();
                        let variable = self.consume(TokenType::Identifier, "Expected variable")?.value;
                        self.consume(TokenType::In, "Expected 'in'")?;
                        let iterable = self.parse_expression()?;
                        let condition = if self.check(TokenType::If) { self.advance(); Some(self.parse_expression()?) } else { None };
                        self.consume(TokenType::RBracket, "Expected ']'")?;
                        return Ok(Expression::ListComprehension(Box::new(ListComprehension {
                            expression: first, variable, iterable, condition, line,
                        })));
                    }
                    let mut elements = vec![first];
                    while self.check(TokenType::Comma) {
                        self.advance();
                        if self.check(TokenType::RBracket) { break; }
                        elements.push(self.parse_expression()?);
                    }
                    self.consume(TokenType::RBracket, "Expected ']'")?;
                    return Ok(Expression::ArrayLiteral(ArrayLiteral { elements, line }));
                }
                self.consume(TokenType::RBracket, "Expected ']'")?;
                Ok(Expression::ArrayLiteral(ArrayLiteral { elements: Vec::new(), line }))
            }
            TokenType::LBrace => {
                self.advance();
                let line = token.line;
                // Empty object/map
                if self.check(TokenType::RBrace) {
                    self.advance();
                    return Ok(Expression::ObjectLiteral(ObjectLiteral { properties: Vec::new(), line }));
                }
                // Peek to determine: set {1, 2}, map {k => v}, or object {k: v}
                let first = self.parse_expression()?;
                if self.check(TokenType::FatArrow) {
                    // Map literal: {key => value, ...}
                    self.advance();
                    let val = self.parse_expression()?;
                    let mut entries = vec![MapEntry { key: first, value: val }];
                    while self.check(TokenType::Comma) {
                        self.advance();
                        if self.check(TokenType::RBrace) { break; }
                        let k = self.parse_expression()?;
                        self.consume(TokenType::FatArrow, "Expected '=>'")?;
                        let v = self.parse_expression()?;
                        entries.push(MapEntry { key: k, value: v });
                    }
                    self.consume(TokenType::RBrace, "Expected '}'")?;
                    Ok(Expression::MapLiteral(MapLiteral { entries, line }))
                } else if self.check(TokenType::Colon) {
                    // Object literal: {key: value, ...}
                    self.advance();
                    let val = self.parse_expression()?;
                    let key_name = match first {
                        Expression::Identifier(ref id) => id.name.clone(),
                        Expression::StringLiteral(ref s) => s.value.clone(),
                        _ => return Err("Expected identifier or string as object key".to_string()),
                    };
                    let mut properties = vec![ObjectProperty { key: key_name, value: val }];
                    while self.check(TokenType::Comma) {
                        self.advance();
                        if self.check(TokenType::RBrace) { break; }
                        let k = self.consume(TokenType::Identifier, "Expected key")?.value;
                        self.consume(TokenType::Colon, "Expected ':'")?;
                        let v = self.parse_expression()?;
                        properties.push(ObjectProperty { key: k, value: v });
                    }
                    self.consume(TokenType::RBrace, "Expected '}'")?;
                    Ok(Expression::ObjectLiteral(ObjectLiteral { properties, line }))
                } else if self.check(TokenType::Comma) || self.check(TokenType::RBrace) {
                    // Set literal: {1, 2, 3}
                    let mut elements = vec![first];
                    while self.check(TokenType::Comma) {
                        self.advance();
                        if self.check(TokenType::RBrace) { break; }
                        elements.push(self.parse_expression()?);
                    }
                    self.consume(TokenType::RBrace, "Expected '}'")?;
                    Ok(Expression::SetLiteral(SetLiteral { elements, line }))
                } else {
                    // Single expression in braces
                    self.consume(TokenType::RBrace, "Expected '}'")?;
                    Ok(Expression::SetLiteral(SetLiteral { elements: vec![first], line }))
                }
            }
            TokenType::LParen => {
                self.advance();
                let line = token.line;
                // Empty parens -> empty tuple or lambda
                if self.check(TokenType::RParen) {
                    self.advance();
                    // () => body  or  () body
                    if self.check(TokenType::FatArrow) || self.check(TokenType::Assign) {
                        if self.check(TokenType::FatArrow) { self.advance(); }
                        else { self.advance(); }
                        let body = self.parse_function_body()?;
                        return Ok(Expression::LambdaExpression(Box::new(LambdaExpression { params: Vec::new(), body, line })));
                    }
                    return Ok(Expression::TupleLiteral(TupleLiteral { elements: Vec::new(), line }));
                }
                // Try lambda: (params) => body or (params) = body
                if let Some(lambda) = self.try_parse_lambda(line)? {
                    return Ok(lambda);
                }
                // Regular grouped expression or tuple
                let first = self.parse_expression()?;
                if self.check(TokenType::Comma) {
                    // Tuple: (a, b, c)
                    let mut elements = vec![first];
                    while self.check(TokenType::Comma) {
                        self.advance();
                        if self.check(TokenType::RParen) { break; }
                        elements.push(self.parse_expression()?);
                    }
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    return Ok(Expression::TupleLiteral(TupleLiteral { elements, line }));
                }
                self.consume(TokenType::RParen, "Expected ')'")?;
                Ok(first)
            }
            TokenType::Fn | TokenType::Lambda => {
                self.advance();
                let line = token.line;
                // fn(params) => body  or  lambda(params) => body
                let params = if self.check(TokenType::LParen) {
                    self.advance();
                    let p = self.parse_parameter_list()?;
                    self.consume(TokenType::RParen, "Expected ')'")?;
                    p
                } else { Vec::new() };
                if self.check(TokenType::FatArrow) { self.advance(); }
                else if self.check(TokenType::Assign) { self.advance(); }
                let body = self.parse_function_body()?;
                Ok(Expression::LambdaExpression(Box::new(LambdaExpression { params, body, line })))
            }
            TokenType::When => {
                self.advance();
                let line = token.line;
                self.skip_newlines();
                let mut cases: Vec<WhenCase> = Vec::new();
                let mut else_body: Option<Box<Expression>> = None;
                if self.check(TokenType::Indent) {
                    self.advance();
                    while !self.check(TokenType::Dedent) && !self.is_at_end() {
                        self.skip_newlines();
                        if self.check(TokenType::Dedent) { break; }
                        if self.check(TokenType::Else) {
                            self.advance();
                            if self.check(TokenType::Arrow) || self.check(TokenType::Then) { self.advance(); }
                            else if self.check(TokenType::FatArrow) { self.advance(); }
                            let body = self.parse_expression()?;
                            else_body = Some(Box::new(body));
                        } else {
                            let condition = self.parse_expression()?;
                            if self.check(TokenType::Arrow) || self.check(TokenType::Then) { self.advance(); }
                            else if self.check(TokenType::FatArrow) { self.advance(); }
                            let body = self.parse_expression()?;
                            cases.push(WhenCase { condition, body });
                        }
                        self.skip_newlines();
                    }
                    if self.check(TokenType::Dedent) { self.advance(); }
                }
                Ok(Expression::WhenExpression(Box::new(WhenExpression { cases, else_body, line })))
            }
            TokenType::Match => {
                // Match as expression
                self.advance();
                let line = token.line;
                let value = self.parse_expression()?;
                self.skip_newlines();
                let mut cases: Vec<MatchCase> = Vec::new();
                if self.check(TokenType::Indent) {
                    self.advance();
                    while !self.check(TokenType::Dedent) && !self.is_at_end() {
                        self.skip_newlines();
                        if self.check(TokenType::Dedent) { break; }
                        let pattern = if self.check(TokenType::Identifier) && self.peek().value == "_" {
                            self.advance(); MatchPattern::Wildcard
                        } else { MatchPattern::Expression(self.parse_expression()?) };
                        let guard = if self.check(TokenType::Where) { self.advance(); Some(self.parse_expression()?) } else { None };
                        self.consume(TokenType::Arrow, "Expected '->' in match")?;
                        self.skip_newlines();
                        let body = if self.check(TokenType::Indent) {
                            MatchCaseBody::Block(self.parse_block()?)
                        } else { MatchCaseBody::Expression(self.parse_expression()?) };
                        cases.push(MatchCase { pattern, guard, body });
                        self.skip_newlines();
                    }
                    if self.check(TokenType::Dedent) { self.advance(); }
                }
                Ok(Expression::MatchExpression(Box::new(MatchExpression { value, cases, line })))
            }
            TokenType::Super => {
                self.advance();
                Ok(Expression::Identifier(Identifier { name: "super".to_string(), line: token.line }))
            }
            _ => Err(format!("Unexpected token: {:?} '{}' at line {}", token.token_type, token.value, token.line)),
        }
    }

    fn try_parse_lambda(&mut self, line: usize) -> Result<Option<Expression>, String> {
        let start = self.current;
        let mut params: Vec<Parameter> = Vec::new();
        // Try parsing parameter list
        while self.check(TokenType::Identifier) {
            let is_spread = false;
            let name = self.advance().value;
            let type_annotation = if self.check(TokenType::Colon) {
                self.advance();
                if self.check(TokenType::Identifier) { Some(self.advance().value) } else { self.current = start; return Ok(None); }
            } else { None };
            let default_value = if self.check(TokenType::Assign) {
                // This could be ambiguous, backtrack
                self.current = start;
                return Ok(None);
            } else { None };
            params.push(Parameter { name, type_annotation, default_value, is_spread });
            if self.check(TokenType::Comma) { self.advance(); }
        }
        if self.check(TokenType::RParen) {
            self.advance();
            // Check for => or = or body
            if self.check(TokenType::FatArrow) {
                self.advance();
                let body = self.parse_function_body()?;
                return Ok(Some(Expression::LambdaExpression(Box::new(LambdaExpression { params, body, line }))));
            }
            if self.check(TokenType::Assign) {
                self.advance();
                let body = self.parse_function_body()?;
                return Ok(Some(Expression::LambdaExpression(Box::new(LambdaExpression { params, body, line }))));
            }
            // Check if next token looks like a body expression (not newline/eof/comma/rparen)
            if !self.check(TokenType::Newline) && !self.check(TokenType::Eof)
                && !self.check(TokenType::Comma) && !self.check(TokenType::RParen)
                && !self.check(TokenType::Dedent)
            {
                let body = FunctionBody::Expression(self.parse_expression()?);
                return Ok(Some(Expression::LambdaExpression(Box::new(LambdaExpression { params, body, line }))));
            }
        }
        self.current = start;
        Ok(None)
    }

    fn parse_struct_instantiation(&mut self, struct_name: &str, line: usize) -> Result<Expression, String> {
        self.consume(TokenType::LBrace, "Expected '{'")?;
        let mut fields: Vec<StructFieldValue> = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let field_name = self.consume(TokenType::Identifier, "Expected field name")?.value;
            let field_value = self.parse_expression()?;
            fields.push(StructFieldValue { name: field_name, value: field_value });
        }
        self.consume(TokenType::RBrace, "Expected '}'")?;
        Ok(Expression::StructInstantiation(StructInstantiation { struct_name: struct_name.to_string(), fields, line }))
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
            Statement::VariableDeclaration(decl) => assert_eq!(decl.name, "x"),
            _ => panic!("Expected VariableDeclaration"),
        }
    }

    #[test]
    fn test_parse_function_declaration() {
        let mut lexer = Lexer::new("add(a, b) = a + b\n");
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

    #[test]
    fn test_parse_const_let() {
        let mut lexer = Lexer::new("const x = 10\nlet y = 20\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        assert_eq!(ast.body.len(), 2);
    }

    #[test]
    fn test_parse_pipe() {
        let mut lexer = Lexer::new("x |> double |> print\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        assert_eq!(ast.body.len(), 1);
    }

    #[test]
    fn test_parse_fn_keyword() {
        let mut lexer = Lexer::new("fn add(a, b) = a + b\n");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        assert_eq!(ast.body.len(), 1);
        match &ast.body[0] {
            Statement::FunctionDeclaration(decl) => assert_eq!(decl.name, "add"),
            _ => panic!("Expected FunctionDeclaration"),
        }
    }
}
