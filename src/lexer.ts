// GucciLang Token Types
export enum TokenType {
  // Literals
  NUMBER = 'NUMBER',
  STRING = 'STRING',
  IDENTIFIER = 'IDENTIFIER',
  BOOLEAN = 'BOOLEAN',
  
  // Operators
  PLUS = 'PLUS',
  MINUS = 'MINUS',
  STAR = 'STAR',
  SLASH = 'SLASH',
  MODULO = 'MODULO',
  POWER = 'POWER',
  INCREMENT = 'INCREMENT',
  DECREMENT = 'DECREMENT',
  
  // Bitwise operators
  BITWISE_AND = 'BITWISE_AND',
  BITWISE_OR = 'BITWISE_OR',
  BITWISE_XOR = 'BITWISE_XOR',
  BITWISE_NOT = 'BITWISE_NOT',
  LEFT_SHIFT = 'LEFT_SHIFT',
  RIGHT_SHIFT = 'RIGHT_SHIFT',
  
  // Comparison
  EQUALS = 'EQUALS',
  NOT_EQUALS = 'NOT_EQUALS',
  LESS = 'LESS',
  LESS_EQUALS = 'LESS_EQUALS',
  GREATER = 'GREATER',
  GREATER_EQUALS = 'GREATER_EQUALS',
  
  // Logical
  AND = 'AND',
  OR = 'OR',
  NOT = 'NOT',
  
  // Assignment
  ASSIGN = 'ASSIGN',
  PLUS_ASSIGN = 'PLUS_ASSIGN',
  MINUS_ASSIGN = 'MINUS_ASSIGN',
  STAR_ASSIGN = 'STAR_ASSIGN',
  SLASH_ASSIGN = 'SLASH_ASSIGN',
  MODULO_ASSIGN = 'MODULO_ASSIGN',
  POWER_ASSIGN = 'POWER_ASSIGN',
  AND_ASSIGN = 'AND_ASSIGN',
  OR_ASSIGN = 'OR_ASSIGN',
  XOR_ASSIGN = 'XOR_ASSIGN',
  
  // Delimiters
  LPAREN = 'LPAREN',
  RPAREN = 'RPAREN',
  LBRACE = 'LBRACE',
  RBRACE = 'RBRACE',
  LBRACKET = 'LBRACKET',
  RBRACKET = 'RBRACKET',
  COMMA = 'COMMA',
  DOT = 'DOT',
  COLON = 'COLON',
  SEMICOLON = 'SEMICOLON',
  ARROW = 'ARROW',
  QUESTION = 'QUESTION',
  DOUBLE_QUESTION = 'DOUBLE_QUESTION',
  RANGE = 'RANGE',
  
  // Keywords
  IF = 'IF',
  ELSE = 'ELSE',
  FOR = 'FOR',
  WHILE = 'WHILE',
  DO = 'DO',
  LOOP = 'LOOP',
  BREAK = 'BREAK',
  CONTINUE = 'CONTINUE',
  RETURN = 'RETURN',
  MATCH = 'MATCH',
  SWITCH = 'SWITCH',
  CASE = 'CASE',
  DEFAULT = 'DEFAULT',
  TRY = 'TRY',
  CATCH = 'CATCH',
  FINALLY = 'FINALLY',
  THROW = 'THROW',
  CLASS = 'CLASS',
  EXTENDS = 'EXTENDS',
  SUPER = 'SUPER',
  NEW = 'NEW',
  THIS = 'THIS',
  IMPORT = 'IMPORT',
  AS = 'AS',
  FROM = 'FROM',
  PKG = 'PKG',
  FUSE = 'FUSE',
  SYNTAX = 'SYNTAX',
  WITH = 'WITH',
  IN = 'IN',
  TYPEOF = 'TYPEOF',
  INSTANCEOF = 'INSTANCEOF',
  ENUM = 'ENUM',
  NULL = 'NULL',
  
  // Special
  NEWLINE = 'NEWLINE',
  INDENT = 'INDENT',
  DEDENT = 'DEDENT',
  EOF = 'EOF',
  COMMENT = 'COMMENT',
}

export interface Token {
  type: TokenType;
  value: string;
  line: number;
  column: number;
}

export class Lexer {
  private source: string;
  private tokens: Token[] = [];
  private current = 0;
  private line = 1;
  private column = 1;
  private indentStack: number[] = [0];

  private static keywords: Record<string, TokenType> = {
    'if': TokenType.IF,
    'else': TokenType.ELSE,
    'for': TokenType.FOR,
    'while': TokenType.WHILE,
    'do': TokenType.DO,
    'loop': TokenType.LOOP,
    'break': TokenType.BREAK,
    'continue': TokenType.CONTINUE,
    'return': TokenType.RETURN,
    'match': TokenType.MATCH,
    'switch': TokenType.SWITCH,
    'case': TokenType.CASE,
    'default': TokenType.DEFAULT,
    'try': TokenType.TRY,
    'catch': TokenType.CATCH,
    'finally': TokenType.FINALLY,
    'throw': TokenType.THROW,
    'class': TokenType.CLASS,
    'extends': TokenType.EXTENDS,
    'super': TokenType.SUPER,
    'new': TokenType.NEW,
    'this': TokenType.THIS,
    'import': TokenType.IMPORT,
    'as': TokenType.AS,
    'from': TokenType.FROM,
    'pkg': TokenType.PKG,
    'fuse': TokenType.FUSE,
    'syntax': TokenType.SYNTAX,
    'with': TokenType.WITH,
    'in': TokenType.IN,
    'typeof': TokenType.TYPEOF,
    'instanceof': TokenType.INSTANCEOF,
    'enum': TokenType.ENUM,
    'null': TokenType.NULL,
    'true': TokenType.BOOLEAN,
    'false': TokenType.BOOLEAN,
    'and': TokenType.AND,
    'or': TokenType.OR,
    'not': TokenType.NOT,
  };

  constructor(source: string) {
    this.source = source;
  }

  tokenize(): Token[] {
    while (!this.isAtEnd()) {
      this.scanToken();
    }

    // Handle remaining dedents
    while (this.indentStack.length > 1) {
      this.indentStack.pop();
      this.addToken(TokenType.DEDENT, '');
    }

    this.addToken(TokenType.EOF, '');
    return this.tokens;
  }

  private scanToken(): void {
    const char = this.peek();

    // Handle start of line (indentation)
    if (this.column === 1 && (char === ' ' || char === '\t')) {
      this.handleIndentation();
      return;
    }

    // Handle start of line with no indentation - need to emit DEDENTs if we were indented
    if (this.column === 1 && char !== '\n' && char !== '\r' && char !== '#') {
      // We're at column 1 with a non-whitespace character, so indent level is 0
      while (this.indentStack.length > 1) {
        this.indentStack.pop();
        this.addToken(TokenType.DEDENT, '');
      }
    }

    // Skip whitespace (but not newlines)
    if (char === ' ' || char === '\t') {
      this.advance();
      return;
    }

    // Comments
    if (char === '#') {
      this.skipComment();
      return;
    }

    // Newlines
    if (char === '\n') {
      this.addToken(TokenType.NEWLINE, '\\n');
      this.advance();
      this.line++;
      this.column = 1;
      return;
    }

    // Skip carriage return
    if (char === '\r') {
      this.advance();
      return;
    }

    // Strings
    if (char === '"' || char === "'") {
      this.readString(char);
      return;
    }

    // Numbers
    if (this.isDigit(char)) {
      this.readNumber();
      return;
    }

    // Identifiers and keywords
    if (this.isAlpha(char)) {
      this.readIdentifier();
      return;
    }

    // Operators and delimiters
    this.readOperator();
  }

  private handleIndentation(): void {
    let spaces = 0;
    while (!this.isAtEnd() && (this.peek() === ' ' || this.peek() === '\t')) {
      if (this.peek() === '\t') {
        spaces += 4; // Tab = 4 spaces
      } else {
        spaces++;
      }
      this.advance();
    }

    // Skip blank lines
    if (this.peek() === '\n' || this.peek() === '#') {
      return;
    }

    const currentIndent = this.indentStack[this.indentStack.length - 1];

    if (spaces > currentIndent) {
      this.indentStack.push(spaces);
      this.addToken(TokenType.INDENT, '');
    } else {
      while (this.indentStack.length > 1 && spaces < this.indentStack[this.indentStack.length - 1]) {
        this.indentStack.pop();
        this.addToken(TokenType.DEDENT, '');
      }
    }
  }

  private skipComment(): void {
    while (!this.isAtEnd() && this.peek() !== '\n') {
      this.advance();
    }
  }

  private readString(quote: string): void {
    this.advance(); // Skip opening quote
    const start = this.current;

    while (!this.isAtEnd() && this.peek() !== quote) {
      if (this.peek() === '\n') {
        this.line++;
        this.column = 1;
      }
      if (this.peek() === '\\' && this.peekNext() === quote) {
        this.advance(); // Skip escape char
      }
      this.advance();
    }

    const value = this.source.slice(start, this.current);
    this.advance(); // Skip closing quote
    this.addToken(TokenType.STRING, value);
  }

  private readNumber(): void {
    const start = this.current;

    while (this.isDigit(this.peek())) {
      this.advance();
    }

    // Check for decimal
    if (this.peek() === '.' && this.isDigit(this.peekNext())) {
      this.advance(); // Skip '.'
      while (this.isDigit(this.peek())) {
        this.advance();
      }
    }

    const value = this.source.slice(start, this.current);
    this.addToken(TokenType.NUMBER, value);
  }

  private readIdentifier(): void {
    const start = this.current;

    while (this.isAlphaNumeric(this.peek())) {
      this.advance();
    }

    const value = this.source.slice(start, this.current);
    const type = Lexer.keywords[value] || TokenType.IDENTIFIER;
    this.addToken(type, value);
  }

  private readOperator(): void {
    const char = this.advance();
    const next = this.peek();

    switch (char) {
      case '+':
        if (next === '+') {
          this.advance();
          this.addToken(TokenType.INCREMENT, '++');
        } else if (next === '=') {
          this.advance();
          this.addToken(TokenType.PLUS_ASSIGN, '+=');
        } else {
          this.addToken(TokenType.PLUS, '+');
        }
        break;
      case '-':
        if (next === '-') {
          this.advance();
          this.addToken(TokenType.DECREMENT, '--');
        } else if (next === '>') {
          this.advance();
          this.addToken(TokenType.ARROW, '->');
        } else if (next === '=') {
          this.advance();
          this.addToken(TokenType.MINUS_ASSIGN, '-=');
        } else {
          this.addToken(TokenType.MINUS, '-');
        }
        break;
      case '*':
        if (next === '*') {
          this.advance();
          if (this.peek() === '=') {
            this.advance();
            this.addToken(TokenType.POWER_ASSIGN, '**=');
          } else {
            this.addToken(TokenType.POWER, '**');
          }
        } else if (next === '=') {
          this.advance();
          this.addToken(TokenType.STAR_ASSIGN, '*=');
        } else {
          this.addToken(TokenType.STAR, '*');
        }
        break;
      case '/':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.SLASH_ASSIGN, '/=');
        } else {
          this.addToken(TokenType.SLASH, '/');
        }
        break;
      case '%':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.MODULO_ASSIGN, '%=');
        } else {
          this.addToken(TokenType.MODULO, '%');
        }
        break;
      case '=':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.EQUALS, '==');
        } else {
          this.addToken(TokenType.ASSIGN, '=');
        }
        break;
      case '!':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.NOT_EQUALS, '!=');
        } else {
          this.addToken(TokenType.NOT, '!');
        }
        break;
      case '<':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.LESS_EQUALS, '<=');
        } else if (next === '<') {
          this.advance();
          this.addToken(TokenType.LEFT_SHIFT, '<<');
        } else {
          this.addToken(TokenType.LESS, '<');
        }
        break;
      case '>':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.GREATER_EQUALS, '>=');
        } else if (next === '>') {
          this.advance();
          this.addToken(TokenType.RIGHT_SHIFT, '>>');
        } else {
          this.addToken(TokenType.GREATER, '>');
        }
        break;
      case '&':
        if (next === '&') {
          this.advance();
          this.addToken(TokenType.AND, '&&');
        } else if (next === '=') {
          this.advance();
          this.addToken(TokenType.AND_ASSIGN, '&=');
        } else {
          this.addToken(TokenType.BITWISE_AND, '&');
        }
        break;
      case '|':
        if (next === '|') {
          this.advance();
          this.addToken(TokenType.OR, '||');
        } else if (next === '=') {
          this.advance();
          this.addToken(TokenType.OR_ASSIGN, '|=');
        } else {
          this.addToken(TokenType.BITWISE_OR, '|');
        }
        break;
      case '^':
        if (next === '=') {
          this.advance();
          this.addToken(TokenType.XOR_ASSIGN, '^=');
        } else {
          this.addToken(TokenType.BITWISE_XOR, '^');
        }
        break;
      case '~':
        this.addToken(TokenType.BITWISE_NOT, '~');
        break;
      case '?':
        if (next === '?') {
          this.advance();
          this.addToken(TokenType.DOUBLE_QUESTION, '??');
        } else {
          this.addToken(TokenType.QUESTION, '?');
        }
        break;
      case '.':
        if (next === '.') {
          this.advance();
          this.addToken(TokenType.RANGE, '..');
        } else {
          this.addToken(TokenType.DOT, '.');
        }
        break;
      case '(':
        this.addToken(TokenType.LPAREN, '(');
        break;
      case ')':
        this.addToken(TokenType.RPAREN, ')');
        break;
      case '{':
        this.addToken(TokenType.LBRACE, '{');
        break;
      case '}':
        this.addToken(TokenType.RBRACE, '}');
        break;
      case '[':
        this.addToken(TokenType.LBRACKET, '[');
        break;
      case ']':
        this.addToken(TokenType.RBRACKET, ']');
        break;
      case ',':
        this.addToken(TokenType.COMMA, ',');
        break;
      case ';':
        this.addToken(TokenType.SEMICOLON, ';');
        break;
      case ':':
        this.addToken(TokenType.COLON, ':');
        break;
    }
  }

  private peek(): string {
    if (this.isAtEnd()) return '\0';
    return this.source[this.current];
  }

  private peekNext(): string {
    if (this.current + 1 >= this.source.length) return '\0';
    return this.source[this.current + 1];
  }

  private advance(): string {
    const char = this.source[this.current++];
    this.column++;
    return char;
  }

  private addToken(type: TokenType, value: string): void {
    this.tokens.push({
      type,
      value,
      line: this.line,
      column: this.column,
    });
  }

  private isAtEnd(): boolean {
    return this.current >= this.source.length;
  }

  private isDigit(char: string): boolean {
    return char >= '0' && char <= '9';
  }

  private isAlpha(char: string): boolean {
    return (char >= 'a' && char <= 'z') ||
           (char >= 'A' && char <= 'Z') ||
           char === '_';
  }

  private isAlphaNumeric(char: string): boolean {
    return this.isAlpha(char) || this.isDigit(char);
  }
}
