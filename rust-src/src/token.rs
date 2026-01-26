// GucciLang Token Types

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Literals
    Number,
    String,
    Identifier,
    Boolean,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Modulo,
    Power,

    // Comparison
    Equals,
    NotEquals,
    Less,
    LessEquals,
    Greater,
    GreaterEquals,

    // Logical
    And,
    Or,
    Not,

    // Bitwise
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    BitwiseNot,
    LeftShift,
    RightShift,

    // Assignment
    Assign,
    PlusAssign,
    MinusAssign,

    // Delimiters
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Dot,
    Colon,
    Arrow,
    Question,
    DoubleQuestion,
    Pipe,
    Range,

    // Keywords
    If,
    Else,
    For,
    While,
    Do,
    Loop,
    Break,
    Continue,
    Return,
    Match,
    Switch,
    Case,
    Default,
    Try,
    Catch,
    Finally,
    Throw,
    Class,
    Extends,
    Enum,
    Instanceof,
    Typeof,
    Null,
    Import,
    As,
    From,
    In,
    Pkg,
    Fuse,
    Syntax,
    With,

    // Special
    Newline,
    Indent,
    Dedent,
    Eof,
    Comment,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(token_type: TokenType, value: String, line: usize, column: usize) -> Self {
        Token {
            token_type,
            value,
            line,
            column,
        }
    }
}
