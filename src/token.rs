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
    DoubleSlash,    // // integer division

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
    StarAssign,
    SlashAssign,
    ModuloAssign,
    PowerAssign,

    // Increment/Decrement
    Increment,
    Decrement,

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
    Semicolon,
    Arrow,          // ->
    FatArrow,       // =>
    Question,
    DoubleQuestion,
    Pipe,           // |
    PipeOp,         // |>
    Range,          // ..
    Spread,         // ...
    OptionalChain,  // ?.
    At,             // @

    // Keywords - control flow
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
    When,
    Then,

    // Keywords - OOP
    Class,
    Extends,
    New,
    Interface,
    Implements,
    Trait,
    Mixin,
    Abstract,
    Static,
    Private,
    Public,
    Protected,
    Super,

    // Keywords - declarations
    Const,
    Let,
    Mut,
    Fn,
    Lambda,

    // Keywords - types/values
    Enum,
    Instanceof,
    Typeof,
    Null,
    Is,

    // Keywords - modules
    Import,
    As,
    From,
    In,
    Pkg,
    Fuse,
    Syntax,
    With,

    // Keywords - async/concurrency
    Async,
    Await,
    Spawn,
    Channel,
    Select,
    Defer,
    Yield,

    // Keywords - metaprogramming
    Decorator,
    Macro,
    Where,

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
