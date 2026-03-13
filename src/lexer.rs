// GucciLang Lexer

use crate::token::{Token, TokenType};
use std::collections::HashMap;

pub struct Lexer {
    source: Vec<char>,
    tokens: Vec<Token>,
    current: usize,
    line: usize,
    column: usize,
    indent_stack: Vec<usize>,
    keywords: HashMap<String, TokenType>,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        let mut keywords = HashMap::new();
        // Control flow
        keywords.insert("if".to_string(), TokenType::If);
        keywords.insert("else".to_string(), TokenType::Else);
        keywords.insert("for".to_string(), TokenType::For);
        keywords.insert("while".to_string(), TokenType::While);
        keywords.insert("do".to_string(), TokenType::Do);
        keywords.insert("loop".to_string(), TokenType::Loop);
        keywords.insert("break".to_string(), TokenType::Break);
        keywords.insert("continue".to_string(), TokenType::Continue);
        keywords.insert("return".to_string(), TokenType::Return);
        keywords.insert("match".to_string(), TokenType::Match);
        keywords.insert("switch".to_string(), TokenType::Switch);
        keywords.insert("case".to_string(), TokenType::Case);
        keywords.insert("default".to_string(), TokenType::Default);
        keywords.insert("try".to_string(), TokenType::Try);
        keywords.insert("catch".to_string(), TokenType::Catch);
        keywords.insert("finally".to_string(), TokenType::Finally);
        keywords.insert("throw".to_string(), TokenType::Throw);
        keywords.insert("when".to_string(), TokenType::When);
        keywords.insert("then".to_string(), TokenType::Then);

        // OOP
        keywords.insert("class".to_string(), TokenType::Class);
        keywords.insert("extends".to_string(), TokenType::Extends);
        keywords.insert("new".to_string(), TokenType::New);
        keywords.insert("interface".to_string(), TokenType::Interface);
        keywords.insert("implements".to_string(), TokenType::Implements);
        keywords.insert("trait".to_string(), TokenType::Trait);
        keywords.insert("mixin".to_string(), TokenType::Mixin);
        keywords.insert("abstract".to_string(), TokenType::Abstract);
        keywords.insert("static".to_string(), TokenType::Static);
        keywords.insert("private".to_string(), TokenType::Private);
        keywords.insert("public".to_string(), TokenType::Public);
        keywords.insert("protected".to_string(), TokenType::Protected);
        keywords.insert("super".to_string(), TokenType::Super);

        // Declarations
        keywords.insert("const".to_string(), TokenType::Const);
        keywords.insert("let".to_string(), TokenType::Let);
        keywords.insert("mut".to_string(), TokenType::Mut);
        keywords.insert("fn".to_string(), TokenType::Fn);
        keywords.insert("lambda".to_string(), TokenType::Lambda);

        // Types/values
        keywords.insert("enum".to_string(), TokenType::Enum);
        keywords.insert("instanceof".to_string(), TokenType::Instanceof);
        keywords.insert("typeof".to_string(), TokenType::Typeof);
        keywords.insert("null".to_string(), TokenType::Null);
        keywords.insert("true".to_string(), TokenType::Boolean);
        keywords.insert("false".to_string(), TokenType::Boolean);
        keywords.insert("is".to_string(), TokenType::Is);

        // Logical (keyword forms)
        keywords.insert("and".to_string(), TokenType::And);
        keywords.insert("or".to_string(), TokenType::Or);
        keywords.insert("not".to_string(), TokenType::Not);

        // Modules
        keywords.insert("import".to_string(), TokenType::Import);
        keywords.insert("as".to_string(), TokenType::As);
        keywords.insert("from".to_string(), TokenType::From);
        keywords.insert("in".to_string(), TokenType::In);
        keywords.insert("pkg".to_string(), TokenType::Pkg);
        keywords.insert("fuse".to_string(), TokenType::Fuse);
        keywords.insert("syntax".to_string(), TokenType::Syntax);
        keywords.insert("with".to_string(), TokenType::With);

        // Async/concurrency
        keywords.insert("async".to_string(), TokenType::Async);
        keywords.insert("await".to_string(), TokenType::Await);
        keywords.insert("spawn".to_string(), TokenType::Spawn);
        keywords.insert("channel".to_string(), TokenType::Channel);
        keywords.insert("select".to_string(), TokenType::Select);
        keywords.insert("defer".to_string(), TokenType::Defer);
        keywords.insert("yield".to_string(), TokenType::Yield);

        // Metaprogramming
        keywords.insert("decorator".to_string(), TokenType::Decorator);
        keywords.insert("macro".to_string(), TokenType::Macro);
        keywords.insert("where".to_string(), TokenType::Where);

        Lexer {
            source: source.chars().collect(),
            tokens: Vec::new(),
            current: 0,
            line: 1,
            column: 1,
            indent_stack: vec![0],
            keywords,
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        while !self.is_at_end() {
            self.scan_token();
        }

        // Handle remaining dedents
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            self.add_token(TokenType::Dedent, String::new());
        }

        self.add_token(TokenType::Eof, String::new());
        self.tokens.clone()
    }

    fn scan_token(&mut self) {
        let ch = self.peek();

        // Handle start of line (indentation)
        if self.column == 1 && (ch == ' ' || ch == '\t') {
            self.handle_indentation();
            return;
        }

        // Handle start of line with no indentation
        if self.column == 1 && ch != '\n' && ch != '\r' && ch != '#' {
            while self.indent_stack.len() > 1 {
                self.indent_stack.pop();
                self.add_token(TokenType::Dedent, String::new());
            }
        }

        // Skip whitespace (but not newlines)
        if ch == ' ' || ch == '\t' {
            self.advance();
            return;
        }

        // Comments
        if ch == '#' {
            self.skip_comment();
            return;
        }

        // Newlines
        if ch == '\n' {
            self.add_token(TokenType::Newline, "\\n".to_string());
            self.advance();
            self.line += 1;
            self.column = 1;
            return;
        }

        // Skip carriage return
        if ch == '\r' {
            self.advance();
            return;
        }

        // Strings
        if ch == '"' || ch == '\'' {
            self.read_string(ch);
            return;
        }

        // Template strings (backtick)
        if ch == '`' {
            self.read_string(ch);
            return;
        }

        // Numbers
        if self.is_digit(ch) {
            self.read_number();
            return;
        }

        // Identifiers and keywords
        if self.is_alpha(ch) {
            self.read_identifier();
            return;
        }

        // Decorator @
        if ch == '@' {
            self.advance();
            self.add_token(TokenType::At, "@".to_string());
            return;
        }

        // Operators and delimiters
        self.read_operator();
    }

    fn handle_indentation(&mut self) {
        let mut spaces = 0;
        while !self.is_at_end() && (self.peek() == ' ' || self.peek() == '\t') {
            if self.peek() == '\t' {
                spaces += 4;
            } else {
                spaces += 1;
            }
            self.advance();
        }

        // Skip blank lines
        if self.peek() == '\n' || self.peek() == '#' {
            return;
        }

        let current_indent = *self.indent_stack.last().unwrap_or(&0);

        if spaces > current_indent {
            self.indent_stack.push(spaces);
            self.add_token(TokenType::Indent, String::new());
        } else {
            while self.indent_stack.len() > 1 && spaces < *self.indent_stack.last().unwrap_or(&0) {
                self.indent_stack.pop();
                self.add_token(TokenType::Dedent, String::new());
            }
        }
    }

    fn skip_comment(&mut self) {
        while !self.is_at_end() && self.peek() != '\n' {
            self.advance();
        }
    }

    fn read_string(&mut self, quote: char) {
        self.advance(); // Skip opening quote
        let start = self.current;

        while !self.is_at_end() && self.peek() != quote {
            if self.peek() == '\n' {
                self.line += 1;
                self.column = 1;
            }
            if self.peek() == '\\' {
                self.advance(); // Skip escape char
            }
            self.advance();
        }

        let value: String = self.source[start..self.current].iter().collect();
        if !self.is_at_end() {
            self.advance(); // Skip closing quote
        }
        self.add_token(TokenType::String, value);
    }

    fn read_number(&mut self) {
        let start = self.current;

        // Handle hex 0x, octal 0o, binary 0b
        if self.peek() == '0' && !self.is_at_end() {
            let next = self.peek_next();
            if next == 'x' || next == 'X' || next == 'o' || next == 'O' || next == 'b' || next == 'B' {
                self.advance(); // '0'
                self.advance(); // prefix letter
                while self.is_hex_digit(self.peek()) || self.peek() == '_' {
                    self.advance();
                }
                let value: String = self.source[start..self.current].iter().collect();
                self.add_token(TokenType::Number, value);
                return;
            }
        }

        while self.is_digit(self.peek()) || self.peek() == '_' {
            self.advance();
        }

        // Check for decimal
        if self.peek() == '.' && self.is_digit(self.peek_next()) {
            self.advance(); // Skip '.'
            while self.is_digit(self.peek()) || self.peek() == '_' {
                self.advance();
            }
        }

        // Scientific notation
        if self.peek() == 'e' || self.peek() == 'E' {
            self.advance();
            if self.peek() == '+' || self.peek() == '-' {
                self.advance();
            }
            while self.is_digit(self.peek()) {
                self.advance();
            }
        }

        let value: String = self.source[start..self.current].iter().collect();
        self.add_token(TokenType::Number, value);
    }

    fn read_identifier(&mut self) {
        let start = self.current;

        while self.is_alphanumeric(self.peek()) {
            self.advance();
        }

        let value: String = self.source[start..self.current].iter().collect();
        let token_type = self
            .keywords
            .get(&value)
            .cloned()
            .unwrap_or(TokenType::Identifier);
        self.add_token(token_type, value);
    }

    fn read_operator(&mut self) {
        let ch = self.advance();
        let next = self.peek();

        match ch {
            '+' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::PlusAssign, "+=".to_string());
                } else if next == '+' {
                    self.advance();
                    self.add_token(TokenType::Increment, "++".to_string());
                } else {
                    self.add_token(TokenType::Plus, "+".to_string());
                }
            }
            '-' => {
                if next == '>' {
                    self.advance();
                    self.add_token(TokenType::Arrow, "->".to_string());
                } else if next == '=' {
                    self.advance();
                    self.add_token(TokenType::MinusAssign, "-=".to_string());
                } else if next == '-' {
                    self.advance();
                    self.add_token(TokenType::Decrement, "--".to_string());
                } else {
                    self.add_token(TokenType::Minus, "-".to_string());
                }
            }
            '*' => {
                if next == '*' {
                    self.advance();
                    if self.peek() == '=' {
                        self.advance();
                        self.add_token(TokenType::PowerAssign, "**=".to_string());
                    } else {
                        self.add_token(TokenType::Power, "**".to_string());
                    }
                } else if next == '=' {
                    self.advance();
                    self.add_token(TokenType::StarAssign, "*=".to_string());
                } else {
                    self.add_token(TokenType::Star, "*".to_string());
                }
            }
            '/' => {
                if next == '/' {
                    self.advance();
                    self.add_token(TokenType::DoubleSlash, "//".to_string());
                } else if next == '=' {
                    self.advance();
                    self.add_token(TokenType::SlashAssign, "/=".to_string());
                } else {
                    self.add_token(TokenType::Slash, "/".to_string());
                }
            }
            '%' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::ModuloAssign, "%=".to_string());
                } else {
                    self.add_token(TokenType::Modulo, "%".to_string());
                }
            }
            '=' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::Equals, "==".to_string());
                } else if next == '>' {
                    self.advance();
                    self.add_token(TokenType::FatArrow, "=>".to_string());
                } else {
                    self.add_token(TokenType::Assign, "=".to_string());
                }
            }
            '!' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::NotEquals, "!=".to_string());
                } else {
                    self.add_token(TokenType::Not, "!".to_string());
                }
            }
            '<' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::LessEquals, "<=".to_string());
                } else if next == '<' {
                    self.advance();
                    self.add_token(TokenType::LeftShift, "<<".to_string());
                } else {
                    self.add_token(TokenType::Less, "<".to_string());
                }
            }
            '>' => {
                if next == '=' {
                    self.advance();
                    self.add_token(TokenType::GreaterEquals, ">=".to_string());
                } else if next == '>' {
                    self.advance();
                    self.add_token(TokenType::RightShift, ">>".to_string());
                } else {
                    self.add_token(TokenType::Greater, ">".to_string());
                }
            }
            '&' => {
                if next == '&' {
                    self.advance();
                    self.add_token(TokenType::And, "&&".to_string());
                } else {
                    self.add_token(TokenType::BitwiseAnd, "&".to_string());
                }
            }
            '|' => {
                if next == '|' {
                    self.advance();
                    self.add_token(TokenType::Or, "||".to_string());
                } else if next == '>' {
                    self.advance();
                    self.add_token(TokenType::PipeOp, "|>".to_string());
                } else {
                    self.add_token(TokenType::Pipe, "|".to_string());
                }
            }
            '^' => {
                self.add_token(TokenType::BitwiseXor, "^".to_string());
            }
            '~' => {
                self.add_token(TokenType::BitwiseNot, "~".to_string());
            }
            '?' => {
                if next == '?' {
                    self.advance();
                    self.add_token(TokenType::DoubleQuestion, "??".to_string());
                } else if next == '.' {
                    self.advance();
                    self.add_token(TokenType::OptionalChain, "?.".to_string());
                } else {
                    self.add_token(TokenType::Question, "?".to_string());
                }
            }
            '.' => {
                if next == '.' {
                    self.advance();
                    if self.peek() == '.' {
                        self.advance();
                        self.add_token(TokenType::Spread, "...".to_string());
                    } else {
                        self.add_token(TokenType::Range, "..".to_string());
                    }
                } else {
                    self.add_token(TokenType::Dot, ".".to_string());
                }
            }
            '(' => self.add_token(TokenType::LParen, "(".to_string()),
            ')' => self.add_token(TokenType::RParen, ")".to_string()),
            '{' => self.add_token(TokenType::LBrace, "{".to_string()),
            '}' => self.add_token(TokenType::RBrace, "}".to_string()),
            '[' => self.add_token(TokenType::LBracket, "[".to_string()),
            ']' => self.add_token(TokenType::RBracket, "]".to_string()),
            ',' => self.add_token(TokenType::Comma, ",".to_string()),
            ':' => self.add_token(TokenType::Colon, ":".to_string()),
            ';' => self.add_token(TokenType::Semicolon, ";".to_string()),
            _ => {}
        }
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }

    fn advance(&mut self) -> char {
        let ch = self.source[self.current];
        self.current += 1;
        self.column += 1;
        ch
    }

    fn add_token(&mut self, token_type: TokenType, value: String) {
        self.tokens
            .push(Token::new(token_type, value, self.line, self.column));
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn is_digit(&self, ch: char) -> bool {
        ch.is_ascii_digit()
    }

    fn is_hex_digit(&self, ch: char) -> bool {
        ch.is_ascii_hexdigit()
    }

    fn is_alpha(&self, ch: char) -> bool {
        ch.is_ascii_alphabetic() || ch == '_'
    }

    fn is_alphanumeric(&self, ch: char) -> bool {
        self.is_alpha(ch) || self.is_digit(ch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_numbers() {
        let mut lexer = Lexer::new("42 3.14");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::Number);
        assert_eq!(tokens[0].value, "42");
        assert_eq!(tokens[1].token_type, TokenType::Number);
        assert_eq!(tokens[1].value, "3.14");
    }

    #[test]
    fn test_tokenize_strings() {
        let mut lexer = Lexer::new("\"hello\" 'world'");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::String);
        assert_eq!(tokens[0].value, "hello");
        assert_eq!(tokens[1].token_type, TokenType::String);
        assert_eq!(tokens[1].value, "world");
    }

    #[test]
    fn test_tokenize_keywords() {
        let mut lexer = Lexer::new("if else for loop return");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::If);
        assert_eq!(tokens[1].token_type, TokenType::Else);
        assert_eq!(tokens[2].token_type, TokenType::For);
        assert_eq!(tokens[3].token_type, TokenType::Loop);
        assert_eq!(tokens[4].token_type, TokenType::Return);
    }

    #[test]
    fn test_tokenize_new_keywords() {
        let mut lexer = Lexer::new("const let mut fn lambda async await spawn defer yield");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::Const);
        assert_eq!(tokens[1].token_type, TokenType::Let);
        assert_eq!(tokens[2].token_type, TokenType::Mut);
        assert_eq!(tokens[3].token_type, TokenType::Fn);
        assert_eq!(tokens[4].token_type, TokenType::Lambda);
        assert_eq!(tokens[5].token_type, TokenType::Async);
        assert_eq!(tokens[6].token_type, TokenType::Await);
        assert_eq!(tokens[7].token_type, TokenType::Spawn);
        assert_eq!(tokens[8].token_type, TokenType::Defer);
        assert_eq!(tokens[9].token_type, TokenType::Yield);
    }

    #[test]
    fn test_tokenize_operators() {
        let mut lexer = Lexer::new("+ - * / % == != < <= > >=");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::Plus);
        assert_eq!(tokens[1].token_type, TokenType::Minus);
        assert_eq!(tokens[2].token_type, TokenType::Star);
        assert_eq!(tokens[3].token_type, TokenType::Slash);
        assert_eq!(tokens[4].token_type, TokenType::Modulo);
        assert_eq!(tokens[5].token_type, TokenType::Equals);
        assert_eq!(tokens[6].token_type, TokenType::NotEquals);
        assert_eq!(tokens[7].token_type, TokenType::Less);
        assert_eq!(tokens[8].token_type, TokenType::LessEquals);
        assert_eq!(tokens[9].token_type, TokenType::Greater);
        assert_eq!(tokens[10].token_type, TokenType::GreaterEquals);
    }

    #[test]
    fn test_tokenize_new_operators() {
        let mut lexer = Lexer::new("|> => ?. ... // ++ --");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::PipeOp);
        assert_eq!(tokens[1].token_type, TokenType::FatArrow);
        assert_eq!(tokens[2].token_type, TokenType::OptionalChain);
        assert_eq!(tokens[3].token_type, TokenType::Spread);
        assert_eq!(tokens[4].token_type, TokenType::DoubleSlash);
        assert_eq!(tokens[5].token_type, TokenType::Increment);
        assert_eq!(tokens[6].token_type, TokenType::Decrement);
    }

    #[test]
    fn test_tokenize_compound_assign() {
        let mut lexer = Lexer::new("+= -= *= /= %= **=");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0].token_type, TokenType::PlusAssign);
        assert_eq!(tokens[1].token_type, TokenType::MinusAssign);
        assert_eq!(tokens[2].token_type, TokenType::StarAssign);
        assert_eq!(tokens[3].token_type, TokenType::SlashAssign);
        assert_eq!(tokens[4].token_type, TokenType::ModuloAssign);
        assert_eq!(tokens[5].token_type, TokenType::PowerAssign);
    }
}
