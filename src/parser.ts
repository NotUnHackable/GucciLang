// GucciLang Parser
import { Token, TokenType } from './lexer.js';
import * as AST from './ast.js';

export class Parser {
  private tokens: Token[];
  private current = 0;

  constructor(tokens: Token[]) {
    this.tokens = tokens.filter(t => t.type !== TokenType.COMMENT);
  }

  parse(): AST.Program {
    const body: AST.Statement[] = [];

    while (!this.isAtEnd()) {
      this.skipNewlines();
      if (this.isAtEnd()) break;
      
      const stmt = this.parseStatement();
      if (stmt) body.push(stmt);
    }

    return { type: 'Program', body };
  }

  private parseStatement(): AST.Statement | null {
    // Skip empty lines
    if (this.check(TokenType.NEWLINE)) {
      this.advance();
      return null;
    }

    // Handle dedent
    if (this.check(TokenType.DEDENT)) {
      this.advance();
      return null;
    }

    const token = this.peek();

    // Control flow
    if (this.check(TokenType.IF)) return this.parseIfStatement();
    if (this.check(TokenType.FOR)) return this.parseForStatement();
    if (this.check(TokenType.WHILE)) return this.parseWhileStatement();
    if (this.check(TokenType.DO)) return this.parseDoWhileStatement();
    if (this.check(TokenType.LOOP)) return this.parseLoopStatement();
    if (this.check(TokenType.MATCH)) return this.parseMatchStatement();
    if (this.check(TokenType.SWITCH)) return this.parseSwitchStatement();
    if (this.check(TokenType.TRY)) return this.parseTryStatement();
    if (this.check(TokenType.THROW)) return this.parseThrowStatement();
    if (this.check(TokenType.RETURN)) return this.parseReturnStatement();
    if (this.check(TokenType.BREAK)) return this.parseBreakStatement();
    if (this.check(TokenType.CONTINUE)) return this.parseContinueStatement();

    // Imports
    if (this.check(TokenType.IMPORT)) return this.parseImportStatement();
    if (this.check(TokenType.PKG)) return this.parsePackageStatement();
    if (this.check(TokenType.FUSE)) return this.parseFuseStatement();

    // Enum declaration
    if (this.check(TokenType.ENUM)) return this.parseEnumDeclaration();

    // Class declaration
    if (this.check(TokenType.CLASS)) return this.parseClassDeclaration();

    // Check for struct declaration: Name { field Type ... }
    if (this.check(TokenType.IDENTIFIER)) {
      const next = this.peekNext();
      const nextNext = this.peekN(2);

      // Struct declaration: User { name String age Int }
      if (next?.type === TokenType.LBRACE && this.isCapitalized(token.value)) {
        return this.parseStructDeclaration();
      }

      // Method declaration: User.greet(self) = ...
      if (next?.type === TokenType.DOT && this.isCapitalized(token.value)) {
        return this.parseMethodDeclaration();
      }

      // Function declaration: name(params) = ...
      // We need to check if this is a function declaration or a function call
      // Function declarations have the form: name(params) = body
      // Function calls have the form: name(args)
      if (next?.type === TokenType.LPAREN) {
        // Look ahead to find the closing paren and check for '='
        if (this.isFunctionDeclaration()) {
          return this.parseFunctionDeclaration();
        }
        // Otherwise, it's a function call - fall through to expression statement
      }

      // Variable declaration or expression
      if (next?.type === TokenType.ASSIGN || next?.type === TokenType.IDENTIFIER) {
        // Check for type annotation: name Type = value
        if (next?.type === TokenType.IDENTIFIER && nextNext?.type === TokenType.ASSIGN) {
          return this.parseVariableDeclaration();
        }
        if (next?.type === TokenType.ASSIGN) {
          return this.parseVariableDeclaration();
        }
      }
      
      // Compound assignment operators (+=, -=, *=, /=, %=, **=, &=, |=, ^=)
      if (next?.type === TokenType.PLUS_ASSIGN ||
          next?.type === TokenType.MINUS_ASSIGN ||
          next?.type === TokenType.STAR_ASSIGN ||
          next?.type === TokenType.SLASH_ASSIGN ||
          next?.type === TokenType.MODULO_ASSIGN ||
          next?.type === TokenType.POWER_ASSIGN ||
          next?.type === TokenType.AND_ASSIGN ||
          next?.type === TokenType.OR_ASSIGN ||
          next?.type === TokenType.XOR_ASSIGN) {
        return this.parseCompoundAssignment();
      }
    }

    // Expression statement
    return this.parseExpressionStatement();
  }
  
  private parseCompoundAssignment(): AST.ExpressionStatement {
    const line = this.peek().line;
    const name = this.consume(TokenType.IDENTIFIER, "Expected variable name").value;
    const operator = this.advance().value; // +=, -=, *=, etc.
    const value = this.parseExpression();
    
    return {
      type: 'ExpressionStatement',
      expression: {
        type: 'AssignmentExpression',
        name,
        operator,
        value,
        line,
      },
      line,
    };
  }

  private parseIfStatement(): AST.IfStatement {
    const line = this.peek().line;
    this.consume(TokenType.IF, "Expected 'if'");
    
    const condition = this.parseExpression();
    this.skipNewlines();
    
    const consequent = this.parseBlock();
    
    let alternate: AST.Statement[] | AST.IfStatement | undefined;
    
    this.skipNewlines();
    if (this.check(TokenType.ELSE)) {
      this.advance();
      if (this.check(TokenType.IF)) {
        alternate = this.parseIfStatement();
      } else {
        this.skipNewlines();
        alternate = this.parseBlock();
      }
    }

    return {
      type: 'IfStatement',
      condition,
      consequent,
      alternate,
      line,
    };
  }

  private parseForStatement(): AST.ForStatement {
    const line = this.peek().line;
    this.consume(TokenType.FOR, "Expected 'for'");
    
    const varToken = this.consume(TokenType.IDENTIFIER, "Expected variable name");
    this.consume(TokenType.IN, "Expected 'in' after variable in for loop");
    const iterable = this.parseExpression();
    this.skipNewlines();
    
    const body = this.parseBlock();

    return {
      type: 'ForStatement',
      variable: varToken.value,
      iterable,
      body,
      line,
    };
  }

  private parseLoopStatement(): AST.LoopStatement {
    const line = this.peek().line;
    this.consume(TokenType.LOOP, "Expected 'loop'");
    this.skipNewlines();
    
    const body = this.parseBlock();

    return {
      type: 'LoopStatement',
      body,
      line,
    };
  }

  private parseMatchStatement(): AST.MatchStatement {
    const line = this.peek().line;
    this.consume(TokenType.MATCH, "Expected 'match'");
    
    const value = this.parseExpression();
    this.skipNewlines();
    
    const cases: AST.MatchCase[] = [];
    
    if (this.check(TokenType.INDENT)) {
      this.advance();
      
      while (!this.check(TokenType.DEDENT) && !this.isAtEnd()) {
        this.skipNewlines();
        if (this.check(TokenType.DEDENT)) break;
        
        const pattern = this.parseExpression();
        this.consume(TokenType.ARROW, "Expected '->' in match case");
        const body = this.parseExpression();
        
        cases.push({ pattern, body });
        this.skipNewlines();
      }
      
      if (this.check(TokenType.DEDENT)) this.advance();
    }

    return {
      type: 'MatchStatement',
      value,
      cases,
      line,
    };
  }

  private parseWhileStatement(): AST.WhileStatement {
    const line = this.peek().line;
    this.consume(TokenType.WHILE, "Expected 'while'");
    
    const condition = this.parseExpression();
    this.skipNewlines();
    
    const body = this.parseBlock();

    return {
      type: 'WhileStatement',
      condition,
      body,
      line,
    };
  }

  private parseDoWhileStatement(): AST.DoWhileStatement {
    const line = this.peek().line;
    this.consume(TokenType.DO, "Expected 'do'");
    this.skipNewlines();
    
    const body = this.parseBlock();
    
    this.skipNewlines();
    this.consume(TokenType.WHILE, "Expected 'while' after do block");
    const condition = this.parseExpression();

    return {
      type: 'DoWhileStatement',
      body,
      condition,
      line,
    };
  }

  private parseSwitchStatement(): AST.SwitchStatement {
    const line = this.peek().line;
    this.consume(TokenType.SWITCH, "Expected 'switch'");
    
    const value = this.parseExpression();
    this.skipNewlines();
    
    const cases: AST.SwitchCase[] = [];
    let defaultCase: AST.Statement[] | undefined;
    
    if (this.check(TokenType.INDENT)) {
      this.advance();
      
      while (!this.check(TokenType.DEDENT) && !this.isAtEnd()) {
        this.skipNewlines();
        if (this.check(TokenType.DEDENT)) break;
        
        if (this.check(TokenType.CASE)) {
          this.advance();
          const caseValue = this.parseExpression();
          this.skipNewlines();
          const caseBody = this.parseBlock();
          cases.push({ value: caseValue, body: caseBody, fallthrough: false });
        } else if (this.check(TokenType.DEFAULT)) {
          this.advance();
          this.skipNewlines();
          defaultCase = this.parseBlock();
        }
        
        this.skipNewlines();
      }
      
      if (this.check(TokenType.DEDENT)) this.advance();
    }

    return {
      type: 'SwitchStatement',
      value,
      cases,
      defaultCase,
      line,
    };
  }

  private parseTryStatement(): AST.TryStatement {
    const line = this.peek().line;
    this.consume(TokenType.TRY, "Expected 'try'");
    this.skipNewlines();
    
    const tryBlock = this.parseBlock();
    
    let catchParam: string | undefined;
    let catchBlock: AST.Statement[] | undefined;
    let finallyBlock: AST.Statement[] | undefined;
    
    this.skipNewlines();
    if (this.check(TokenType.CATCH)) {
      this.advance();
      if (this.check(TokenType.IDENTIFIER)) {
        catchParam = this.advance().value;
      }
      this.skipNewlines();
      catchBlock = this.parseBlock();
    }
    
    this.skipNewlines();
    if (this.check(TokenType.FINALLY)) {
      this.advance();
      this.skipNewlines();
      finallyBlock = this.parseBlock();
    }

    return {
      type: 'TryStatement',
      tryBlock,
      catchParam,
      catchBlock,
      finallyBlock,
      line,
    };
  }

  private parseThrowStatement(): AST.ThrowStatement {
    const line = this.peek().line;
    this.consume(TokenType.THROW, "Expected 'throw'");
    const value = this.parseExpression();
    return { type: 'ThrowStatement', value, line };
  }

  private parseEnumDeclaration(): AST.EnumDeclaration {
    const line = this.peek().line;
    this.consume(TokenType.ENUM, "Expected 'enum'");
    
    const name = this.consume(TokenType.IDENTIFIER, "Expected enum name").value;
    const variants: AST.EnumVariant[] = [];
    
    this.skipNewlines();
    
    if (this.check(TokenType.INDENT)) {
      this.advance();
      
      while (!this.check(TokenType.DEDENT) && !this.isAtEnd()) {
        this.skipNewlines();
        if (this.check(TokenType.DEDENT)) break;
        
        const variantName = this.consume(TokenType.IDENTIFIER, "Expected variant name").value;
        let data: string[] | undefined;
        
        // Check for data types: VariantName(Type1 Type2)
        if (this.check(TokenType.LPAREN)) {
          this.advance();
          data = [];
          while (!this.check(TokenType.RPAREN) && !this.isAtEnd()) {
            const typeName = this.consume(TokenType.IDENTIFIER, "Expected type name").value;
            data.push(typeName);
          }
          this.consume(TokenType.RPAREN, "Expected ')' after variant data types");
        }
        
        variants.push({ name: variantName, data });
        this.skipNewlines();
      }
      
      if (this.check(TokenType.DEDENT)) this.advance();
    }
    
    return {
      type: 'EnumDeclaration',
      name,
      variants,
      line,
    };
  }

  private parseClassDeclaration(): AST.ClassDeclaration {
    const line = this.peek().line;
    this.consume(TokenType.CLASS, "Expected 'class'");
    
    const name = this.consume(TokenType.IDENTIFIER, "Expected class name").value;
    
    let superClass: string | undefined;
    if (this.check(TokenType.EXTENDS)) {
      this.advance();
      superClass = this.consume(TokenType.IDENTIFIER, "Expected superclass name").value;
    }
    
    this.skipNewlines();
    
    const fields: AST.StructField[] = [];
    const methods: AST.MethodDeclaration[] = [];
    
    if (this.check(TokenType.INDENT)) {
      this.advance();
      
      while (!this.check(TokenType.DEDENT) && !this.isAtEnd()) {
        this.skipNewlines();
        if (this.check(TokenType.DEDENT)) break;
        
        // Parse field or method
        const memberName = this.consume(TokenType.IDENTIFIER, "Expected field or method name").value;
        
        if (this.check(TokenType.LPAREN)) {
          // Method
          this.advance();
          const params = this.parseParameters();
          this.consume(TokenType.RPAREN, "Expected ')'");
          this.consume(TokenType.ASSIGN, "Expected '='");
          
          if (this.check(TokenType.NEWLINE)) {
            this.skipNewlines();
            const body = this.parseBlock();
            methods.push({
              type: 'MethodDeclaration',
              structName: name,
              methodName: memberName,
              params,
              body,
              line: this.peek().line,
            });
          } else {
            const body = this.parseExpression();
            methods.push({
              type: 'MethodDeclaration',
              structName: name,
              methodName: memberName,
              params,
              body,
              line: this.peek().line,
            });
          }
        } else {
          // Field: name Type
          const fieldType = this.consume(TokenType.IDENTIFIER, "Expected field type").value;
          fields.push({ name: memberName, fieldType });
        }
        
        this.skipNewlines();
      }
      
      if (this.check(TokenType.DEDENT)) this.advance();
    }

    return {
      type: 'ClassDeclaration',
      name,
      superClass,
      fields,
      methods,
      line,
    };
  }

  private parseReturnStatement(): AST.ReturnStatement {
    const line = this.peek().line;
    this.consume(TokenType.RETURN, "Expected 'return'");
    
    let value: AST.Expression | undefined;
    if (!this.check(TokenType.NEWLINE) && !this.isAtEnd()) {
      value = this.parseExpression();
    }
    
    return {
      type: 'ReturnStatement',
      value,
      line,
    };
  }

  private parseBreakStatement(): AST.BreakStatement {
    const line = this.peek().line;
    this.consume(TokenType.BREAK, "Expected 'break'");
    return { type: 'BreakStatement', line };
  }

  private parseContinueStatement(): AST.ContinueStatement {
    const line = this.peek().line;
    this.consume(TokenType.CONTINUE, "Expected 'continue'");
    return { type: 'ContinueStatement', line };
  }

  private parseImportStatement(): AST.ImportStatement {
    const line = this.peek().line;
    this.consume(TokenType.IMPORT, "Expected 'import'");
    
    const moduleToken = this.consume(TokenType.IDENTIFIER, "Expected module name");
    let alias: string | undefined;
    
    if (this.check(TokenType.AS)) {
      this.advance();
      alias = this.consume(TokenType.IDENTIFIER, "Expected alias").value;
    }

    return {
      type: 'ImportStatement',
      module: moduleToken.value,
      alias,
      line,
    };
  }

  private parsePackageStatement(): AST.PackageStatement {
    const line = this.peek().line;
    this.consume(TokenType.PKG, "Expected 'pkg'");
    this.consume(TokenType.FROM, "Expected 'from'");
    
    const ecosystem = this.consume(TokenType.IDENTIFIER, "Expected ecosystem name").value;
    const packageName = this.consume(TokenType.STRING, "Expected package name").value;
    
    this.consume(TokenType.AS, "Expected 'as'");
    const alias = this.consume(TokenType.IDENTIFIER, "Expected alias").value;

    return {
      type: 'PackageStatement',
      ecosystem,
      packageName,
      alias,
      line,
    };
  }

  private parseFuseStatement(): AST.FuseStatement {
    const line = this.peek().line;
    this.consume(TokenType.FUSE, "Expected 'fuse'");
    
    const language = this.consume(TokenType.IDENTIFIER, "Expected language name").value;
    this.consume(TokenType.LBRACE, "Expected '{'");
    
    // Collect all tokens until matching '}'
    let braceCount = 1;
    let code = '';
    
    while (!this.isAtEnd() && braceCount > 0) {
      const token = this.advance();
      if (token.type === TokenType.LBRACE) braceCount++;
      else if (token.type === TokenType.RBRACE) {
        braceCount--;
        if (braceCount === 0) break;
      }
      code += token.value + ' ';
    }

    return {
      type: 'FuseStatement',
      language,
      code: code.trim(),
      line,
    };
  }

  private parseStructDeclaration(): AST.StructDeclaration {
    const line = this.peek().line;
    const name = this.consume(TokenType.IDENTIFIER, "Expected struct name").value;
    this.consume(TokenType.LBRACE, "Expected '{'");
    
    const fields: AST.StructField[] = [];
    
    while (!this.check(TokenType.RBRACE) && !this.isAtEnd()) {
      const fieldName = this.consume(TokenType.IDENTIFIER, "Expected field name").value;
      const fieldType = this.consume(TokenType.IDENTIFIER, "Expected field type").value;
      fields.push({ name: fieldName, fieldType });
    }
    
    this.consume(TokenType.RBRACE, "Expected '}'");

    return {
      type: 'StructDeclaration',
      name,
      fields,
      line,
    };
  }

  private parseMethodDeclaration(): AST.MethodDeclaration {
    const line = this.peek().line;
    const structName = this.consume(TokenType.IDENTIFIER, "Expected struct name").value;
    this.consume(TokenType.DOT, "Expected '.'");
    const methodName = this.consume(TokenType.IDENTIFIER, "Expected method name").value;
    
    this.consume(TokenType.LPAREN, "Expected '('");
    const params = this.parseParameters();
    this.consume(TokenType.RPAREN, "Expected ')'");
    
    this.consume(TokenType.ASSIGN, "Expected '='");
    
    // Check if multiline
    if (this.check(TokenType.NEWLINE)) {
      this.skipNewlines();
      const body = this.parseBlock();
      return { type: 'MethodDeclaration', structName, methodName, params, body, line };
    }
    
    const body = this.parseExpression();
    return { type: 'MethodDeclaration', structName, methodName, params, body, line };
  }

  private parseFunctionDeclaration(): AST.FunctionDeclaration {
    const line = this.peek().line;
    const name = this.consume(TokenType.IDENTIFIER, "Expected function name").value;
    
    this.consume(TokenType.LPAREN, "Expected '('");
    const params = this.parseParameters();
    this.consume(TokenType.RPAREN, "Expected ')'");
    
    let returnType: string | undefined;
    if (this.check(TokenType.IDENTIFIER) && !this.checkNext(TokenType.ASSIGN)) {
      returnType = this.advance().value;
    }
    
    this.consume(TokenType.ASSIGN, "Expected '='");
    
    // Check if multiline function
    if (this.check(TokenType.NEWLINE)) {
      this.skipNewlines();
      const body = this.parseBlock();
      return { type: 'FunctionDeclaration', name, params, returnType, body, line };
    }
    
    // Single expression body
    const body = this.parseExpression();
    return { type: 'FunctionDeclaration', name, params, returnType, body, line };
  }

  private parseParameters(): AST.Parameter[] {
    const params: AST.Parameter[] = [];
    
    while (!this.check(TokenType.RPAREN) && !this.isAtEnd()) {
      const name = this.consume(TokenType.IDENTIFIER, "Expected parameter name").value;
      let typeAnnotation: string | undefined;
      
      // Check for type annotation
      if (this.check(TokenType.IDENTIFIER) && !this.check(TokenType.RPAREN)) {
        // Could be type or next param - check if capitalized
        const next = this.peek();
        if (this.isCapitalized(next.value)) {
          typeAnnotation = this.advance().value;
        }
      }
      
      params.push({ name, typeAnnotation });
    }
    
    return params;
  }

  private parseVariableDeclaration(): AST.VariableDeclaration {
    const line = this.peek().line;
    const name = this.consume(TokenType.IDENTIFIER, "Expected variable name").value;
    
    let typeAnnotation: string | undefined;
    if (this.check(TokenType.IDENTIFIER)) {
      typeAnnotation = this.advance().value;
    }
    
    this.consume(TokenType.ASSIGN, "Expected '='");
    const value = this.parseExpression();

    return {
      type: 'VariableDeclaration',
      name,
      typeAnnotation,
      value,
      line,
    };
  }

  private parseExpressionStatement(): AST.ExpressionStatement {
    const line = this.peek().line;
    const expression = this.parseExpression();
    return { type: 'ExpressionStatement', expression, line };
  }

  private parseBlock(): AST.Statement[] {
    const statements: AST.Statement[] = [];
    
    if (this.check(TokenType.INDENT)) {
      this.advance();
      
      while (!this.check(TokenType.DEDENT) && !this.isAtEnd()) {
        this.skipNewlines();
        if (this.check(TokenType.DEDENT)) break;
        
        const stmt = this.parseStatement();
        if (stmt) statements.push(stmt);
      }
      
      if (this.check(TokenType.DEDENT)) this.advance();
    }
    
    return statements;
  }

  // Expression parsing with precedence
  private parseExpression(): AST.Expression {
    return this.parseTernary();
  }

  private parseTernary(): AST.Expression {
    let expr = this.parseNullCoalescing();
    
    if (this.check(TokenType.QUESTION) && !this.checkNext(TokenType.QUESTION)) {
      const line = this.peek().line;
      this.advance();
      const consequent = this.parseExpression();
      this.consume(TokenType.COLON, "Expected ':' in ternary expression");
      const alternate = this.parseExpression();
      return {
        type: 'TernaryExpression',
        condition: expr,
        consequent,
        alternate,
        line,
      };
    }
    
    return expr;
  }

  private parseNullCoalescing(): AST.Expression {
    let left = this.parseOr();
    
    while (this.check(TokenType.DOUBLE_QUESTION)) {
      const line = this.peek().line;
      this.advance();
      const right = this.parseOr();
      left = { type: 'NullCoalescing', left, right, line };
    }
    
    return left;
  }

  private parseOr(): AST.Expression {
    let left = this.parseAnd();
    
    while (this.check(TokenType.OR)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseAnd();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseAnd(): AST.Expression {
    let left = this.parseBitwiseOr();
    
    while (this.check(TokenType.AND)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseBitwiseOr();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseBitwiseOr(): AST.Expression {
    let left = this.parseBitwiseXor();
    
    while (this.check(TokenType.BITWISE_OR)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseBitwiseXor();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseBitwiseXor(): AST.Expression {
    let left = this.parseBitwiseAnd();
    
    while (this.check(TokenType.BITWISE_XOR)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseBitwiseAnd();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseBitwiseAnd(): AST.Expression {
    let left = this.parseEquality();
    
    while (this.check(TokenType.BITWISE_AND)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseEquality();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseEquality(): AST.Expression {
    let left = this.parseComparison();
    
    while (this.check(TokenType.EQUALS) || this.check(TokenType.NOT_EQUALS)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseComparison();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseComparison(): AST.Expression {
    let left = this.parseInstanceof();
    
    while (
      this.check(TokenType.LESS) ||
      this.check(TokenType.LESS_EQUALS) ||
      this.check(TokenType.GREATER) ||
      this.check(TokenType.GREATER_EQUALS)
    ) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseInstanceof();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseInstanceof(): AST.Expression {
    let left = this.parseShift();
    
    if (this.check(TokenType.INSTANCEOF)) {
      const line = this.peek().line;
      this.advance();
      const right = this.parseShift();
      return { type: 'InstanceofExpression', left, right, line };
    }
    
    return left;
  }

  private parseShift(): AST.Expression {
    let left = this.parseRange();
    
    while (this.check(TokenType.LEFT_SHIFT) || this.check(TokenType.RIGHT_SHIFT)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseRange();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseRange(): AST.Expression {
    let left = this.parseTerm();
    
    if (this.check(TokenType.RANGE)) {
      const line = this.peek().line;
      this.advance();
      const right = this.parseTerm();
      return { type: 'RangeExpression', start: left, end: right, line };
    }
    
    return left;
  }

  private parseTerm(): AST.Expression {
    let left = this.parseFactor();
    
    while (this.check(TokenType.PLUS) || this.check(TokenType.MINUS)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseFactor();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseFactor(): AST.Expression {
    let left = this.parsePower();
    
    while (this.check(TokenType.STAR) || this.check(TokenType.SLASH) || this.check(TokenType.MODULO)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parsePower();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parsePower(): AST.Expression {
    let left = this.parseUnary();
    
    if (this.check(TokenType.POWER)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parsePower(); // Right associative
      return { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseUnary(): AST.Expression {
    // Prefix operators: not, -, ~, ++, --, typeof
    if (this.check(TokenType.NOT) || this.check(TokenType.MINUS) || this.check(TokenType.BITWISE_NOT)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const operand = this.parseUnary();
      return { type: 'UnaryExpression', operator: op, operand, line };
    }
    
    if (this.check(TokenType.INCREMENT) || this.check(TokenType.DECREMENT)) {
      const line = this.peek().line;
      const op = this.advance().value as '++' | '--';
      const argument = this.parseUnary();
      return { type: 'UpdateExpression', operator: op, argument, prefix: true, line };
    }
    
    if (this.check(TokenType.TYPEOF)) {
      const line = this.peek().line;
      this.advance();
      const argument = this.parseUnary();
      return { type: 'TypeofExpression', argument, line };
    }
    
    if (this.check(TokenType.NEW)) {
      return this.parseNewExpression();
    }
    
    return this.parsePostfix();
  }

  private parseNewExpression(): AST.NewExpression {
    const line = this.peek().line;
    this.consume(TokenType.NEW, "Expected 'new'");
    const callee = this.parsePrimary();
    
    const args: AST.Expression[] = [];
    if (this.check(TokenType.LPAREN)) {
      this.advance();
      while (!this.check(TokenType.RPAREN) && !this.isAtEnd()) {
        args.push(this.parseExpression());
        if (this.check(TokenType.COMMA)) this.advance();
      }
      this.consume(TokenType.RPAREN, "Expected ')' after arguments");
    }
    
    return { type: 'NewExpression', callee, arguments: args, line };
  }

  private parsePostfix(): AST.Expression {
    let expr = this.parseCall();
    
    // Postfix operators: ++, --
    if (this.check(TokenType.INCREMENT) || this.check(TokenType.DECREMENT)) {
      const line = this.peek().line;
      const op = this.advance().value as '++' | '--';
      return { type: 'UpdateExpression', operator: op, argument: expr, prefix: false, line };
    }
    
    return expr;
  }

  private parseCall(): AST.Expression {
    let expr = this.parsePrimary();
    
    while (true) {
      if (this.check(TokenType.LPAREN)) {
        const line = this.peek().line;
        this.advance();
        const args: AST.Expression[] = [];
        
        while (!this.check(TokenType.RPAREN) && !this.isAtEnd()) {
          args.push(this.parseExpression());
          if (this.check(TokenType.COMMA)) this.advance();
        }
        
        this.consume(TokenType.RPAREN, "Expected ')' after arguments");
        expr = { type: 'CallExpression', callee: expr, arguments: args, line };
      } else if (this.check(TokenType.DOT)) {
        const line = this.peek().line;
        this.advance();
        const prop = this.consume(TokenType.IDENTIFIER, "Expected property name").value;
        expr = { type: 'MemberExpression', object: expr, property: prop, line };
      } else if (this.check(TokenType.LBRACKET)) {
        const line = this.peek().line;
        this.advance();
        const index = this.parseExpression();
        this.consume(TokenType.RBRACKET, "Expected ']'");
        expr = { type: 'IndexExpression', object: expr, index, line };
      } else if (expr.type === 'Identifier' && this.canBeArgument()) {
        // Handle space-separated function calls: print "Hello"
        // But we need to parse the full expression for the argument, not just the primary
        const line = expr.line;
        
        // Parse the first argument as a full expression to handle: print "a" + "b"
        const arg = this.parseTermForSpaceCall();
        
        expr = { type: 'CallExpression', callee: expr, arguments: [arg], line };
        break;
      } else {
        break;
      }
    }
    
    return expr;
  }

  // Parse an expression for a space-separated function call argument
  // This parses everything up to a newline, but handles operators properly
  private parseTermForSpaceCall(): AST.Expression {
    // For space-separated function calls, parse a complete expression
    // respecting operator precedence
    return this.parseTernaryForSpaceCall();
  }

  // Duplicate the precedence chain for space-separated calls
  // but use parsePrimaryWithFollowups instead of parseCall
  private parseTernaryForSpaceCall(): AST.Expression {
    let expr = this.parseNullCoalescingForSpaceCall();
    
    if (this.check(TokenType.QUESTION) && !this.checkNext(TokenType.QUESTION)) {
      const line = this.peek().line;
      this.advance();
      const consequent = this.parseTernaryForSpaceCall();
      this.consume(TokenType.COLON, "Expected ':' in ternary expression");
      const alternate = this.parseTernaryForSpaceCall();
      return {
        type: 'TernaryExpression',
        condition: expr,
        consequent,
        alternate,
        line,
      };
    }
    
    return expr;
  }

  private parseNullCoalescingForSpaceCall(): AST.Expression {
    let left = this.parseOrForSpaceCall();
    
    while (this.check(TokenType.DOUBLE_QUESTION)) {
      const line = this.peek().line;
      this.advance();
      const right = this.parseOrForSpaceCall();
      left = { type: 'NullCoalescing', left, right, line };
    }
    
    return left;
  }

  private parseOrForSpaceCall(): AST.Expression {
    let left = this.parseAndForSpaceCall();
    
    while (this.check(TokenType.OR)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseAndForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseAndForSpaceCall(): AST.Expression {
    let left = this.parseEqualityForSpaceCall();
    
    while (this.check(TokenType.AND)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseEqualityForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseEqualityForSpaceCall(): AST.Expression {
    let left = this.parseComparisonForSpaceCall();
    
    while (this.check(TokenType.EQUALS) || this.check(TokenType.NOT_EQUALS)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseComparisonForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseComparisonForSpaceCall(): AST.Expression {
    let left = this.parseRangeForSpaceCall();
    
    while (
      this.check(TokenType.LESS) ||
      this.check(TokenType.LESS_EQUALS) ||
      this.check(TokenType.GREATER) ||
      this.check(TokenType.GREATER_EQUALS)
    ) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseRangeForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseRangeForSpaceCall(): AST.Expression {
    let left = this.parseTermArithForSpaceCall();
    
    if (this.check(TokenType.RANGE)) {
      const line = this.peek().line;
      this.advance();
      const right = this.parseTermArithForSpaceCall();
      return { type: 'RangeExpression', start: left, end: right, line };
    }
    
    return left;
  }

  private parseTermArithForSpaceCall(): AST.Expression {
    let left = this.parseFactorForSpaceCall();
    
    while (this.check(TokenType.PLUS) || this.check(TokenType.MINUS)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parseFactorForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseFactorForSpaceCall(): AST.Expression {
    let left = this.parsePowerForSpaceCall();
    
    while (this.check(TokenType.STAR) || this.check(TokenType.SLASH) || this.check(TokenType.MODULO)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parsePowerForSpaceCall();
      left = { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parsePowerForSpaceCall(): AST.Expression {
    let left = this.parseUnaryForSpaceCall();
    
    if (this.check(TokenType.POWER)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const right = this.parsePowerForSpaceCall();
      return { type: 'BinaryExpression', operator: op, left, right, line };
    }
    
    return left;
  }

  private parseUnaryForSpaceCall(): AST.Expression {
    if (this.check(TokenType.NOT) || this.check(TokenType.MINUS) || this.check(TokenType.BITWISE_NOT)) {
      const line = this.peek().line;
      const op = this.advance().value;
      const operand = this.parseUnaryForSpaceCall();
      return { type: 'UnaryExpression', operator: op, operand, line };
    }
    
    if (this.check(TokenType.TYPEOF)) {
      const line = this.peek().line;
      this.advance();
      const argument = this.parseUnaryForSpaceCall();
      return { type: 'TypeofExpression', argument, line };
    }
    
    return this.parsePrimaryWithFollowups();
  }

  // Parse a primary expression followed by any method calls, indexing, or function calls with parens
  private parsePrimaryWithFollowups(): AST.Expression {
    let expr = this.parsePrimary();
    
    while (true) {
      if (this.check(TokenType.LPAREN)) {
        const line = this.peek().line;
        this.advance();
        const args: AST.Expression[] = [];
        
        while (!this.check(TokenType.RPAREN) && !this.isAtEnd()) {
          args.push(this.parseExpression());
          if (this.check(TokenType.COMMA)) this.advance();
        }
        
        this.consume(TokenType.RPAREN, "Expected ')' after arguments");
        expr = { type: 'CallExpression', callee: expr, arguments: args, line };
      } else if (this.check(TokenType.DOT)) {
        const line = this.peek().line;
        this.advance();
        const prop = this.consume(TokenType.IDENTIFIER, "Expected property name").value;
        expr = { type: 'MemberExpression', object: expr, property: prop, line };
      } else if (this.check(TokenType.LBRACKET)) {
        const line = this.peek().line;
        this.advance();
        const index = this.parseExpression();
        this.consume(TokenType.RBRACKET, "Expected ']'");
        expr = { type: 'IndexExpression', object: expr, index, line };
      } else {
        break;
      }
    }
    
    return expr;
  }

  private isBinaryOperator(): boolean {
    const t = this.peek().type;
    return t === TokenType.PLUS ||
           t === TokenType.MINUS ||
           t === TokenType.STAR ||
           t === TokenType.SLASH ||
           t === TokenType.MODULO ||
           t === TokenType.POWER ||
           t === TokenType.EQUALS ||
           t === TokenType.NOT_EQUALS ||
           t === TokenType.LESS ||
           t === TokenType.LESS_EQUALS ||
           t === TokenType.GREATER ||
           t === TokenType.GREATER_EQUALS ||
           t === TokenType.AND ||
           t === TokenType.OR;
  }

  private parsePrimary(): AST.Expression {
    const token = this.peek();
    const line = token.line;

    // Numbers
    if (this.check(TokenType.NUMBER)) {
      this.advance();
      return { type: 'NumberLiteral', value: parseFloat(token.value), line };
    }

    // Strings
    if (this.check(TokenType.STRING)) {
      this.advance();
      return { type: 'StringLiteral', value: token.value, line };
    }

    // Booleans
    if (this.check(TokenType.BOOLEAN)) {
      this.advance();
      return { type: 'BooleanLiteral', value: token.value === 'true', line };
    }

    // Null
    if (this.check(TokenType.NULL)) {
      this.advance();
      return { type: 'NullLiteral', line };
    }

    // this keyword
    if (this.check(TokenType.THIS)) {
      this.advance();
      return { type: 'Identifier', name: 'this', line };
    }

    // super keyword
    if (this.check(TokenType.SUPER)) {
      this.advance();
      return { type: 'Identifier', name: 'super', line };
    }

    // Parenthesized expression or lambda
    if (this.check(TokenType.LPAREN)) {
      this.advance();
      
      // Check for lambda: (params) expression
      // Use lookahead to avoid consuming tokens prematurely
      if (this.check(TokenType.IDENTIFIER) && this.isLambdaPattern()) {
        const params: AST.Parameter[] = [];
        
        while (this.check(TokenType.IDENTIFIER)) {
          params.push({ name: this.advance().value });
        }
        
        this.consume(TokenType.RPAREN, "Expected ')' after lambda parameters");
        // This is a lambda if followed by an expression
        if (!this.check(TokenType.NEWLINE) && !this.check(TokenType.EOF)) {
          const body = this.parseExpression();
          return { type: 'LambdaExpression', params, body, line };
        }
      }
      
      // Regular parenthesized expression
      const expr = this.parseExpression();
      this.consume(TokenType.RPAREN, "Expected ')'");
      return expr;
    }

    // Array literal
    if (this.check(TokenType.LBRACKET)) {
      this.advance();
      const elements: AST.Expression[] = [];
      
      while (!this.check(TokenType.RBRACKET) && !this.isAtEnd()) {
        elements.push(this.parseExpression());
        if (this.check(TokenType.COMMA)) this.advance();
      }
      
      this.consume(TokenType.RBRACKET, "Expected ']'");
      return { type: 'ArrayLiteral', elements, line };
    }

    // Object literal: { key: value, ... }
    if (this.check(TokenType.LBRACE)) {
      this.advance();
      const properties: { key: string; value: AST.Expression }[] = [];
      
      while (!this.check(TokenType.RBRACE) && !this.isAtEnd()) {
        const key = this.consume(TokenType.IDENTIFIER, "Expected property name").value;
        this.consume(TokenType.COLON, "Expected ':' after property name");
        const value = this.parseExpression();
        properties.push({ key, value });
        if (this.check(TokenType.COMMA)) this.advance();
      }
      
      this.consume(TokenType.RBRACE, "Expected '}'");
      return { type: 'ObjectLiteral', properties, line };
    }

    // Identifier or struct instantiation
    if (this.check(TokenType.IDENTIFIER)) {
      const name = this.advance().value;
      
      // Struct instantiation: Name { field value ... }
      if (this.isCapitalized(name) && this.check(TokenType.LBRACE)) {
        this.advance();
        const fields: { name: string; value: AST.Expression }[] = [];
        
        while (!this.check(TokenType.RBRACE) && !this.isAtEnd()) {
          const fieldName = this.consume(TokenType.IDENTIFIER, "Expected field name").value;
          const value = this.parseExpression();
          fields.push({ name: fieldName, value });
        }
        
        this.consume(TokenType.RBRACE, "Expected '}'");
        return { type: 'StructInstantiation', structName: name, fields, line };
      }
      
      return { type: 'Identifier', name, line };
    }

    // Wildcard for match patterns
    if (token.value === '_') {
      this.advance();
      return { type: 'Identifier', name: '_', line };
    }

    throw new Error(`Unexpected token: ${token.type} '${token.value}' at line ${token.line}`);
  }

  // Utility methods
  private peek(): Token {
    return this.tokens[this.current];
  }

  private peekNext(): Token | undefined {
    return this.tokens[this.current + 1];
  }

  private peekN(n: number): Token | undefined {
    return this.tokens[this.current + n];
  }

  private check(type: TokenType): boolean {
    if (this.isAtEnd()) return false;
    return this.peek().type === type;
  }

  private checkNext(type: TokenType): boolean {
    const next = this.peekNext();
    return next !== undefined && next.type === type;
  }

  private advance(): Token {
    if (!this.isAtEnd()) this.current++;
    return this.tokens[this.current - 1];
  }

  private consume(type: TokenType, message: string): Token {
    if (this.check(type)) return this.advance();
    const token = this.peek();
    throw new Error(`${message} at line ${token.line}, got ${token.type} '${token.value}'`);
  }

  private isAtEnd(): boolean {
    return this.current >= this.tokens.length || this.peek().type === TokenType.EOF;
  }

  private skipNewlines(): void {
    while (this.check(TokenType.NEWLINE)) {
      this.advance();
    }
  }

  private isCapitalized(str: string): boolean {
    return str.length > 0 && str[0] >= 'A' && str[0] <= 'Z';
  }

  private isFunctionDeclaration(): boolean {
    // Look ahead to see if this is a function declaration (name(params) = body)
    // or a function call (name(args))
    // We need to find the matching ')' and check if next token is '=' on the same line
    let pos = this.current + 2; // Skip identifier and '('
    let parenDepth = 1;
    
    while (pos < this.tokens.length && parenDepth > 0) {
      const token = this.tokens[pos];
      if (token.type === TokenType.LPAREN) parenDepth++;
      else if (token.type === TokenType.RPAREN) parenDepth--;
      pos++;
    }
    
    // Important: Do not skip newlines - function declaration must have '=' on same line
    // After ')' we may have an optional return type, then '='
    
    // Check if we have an optional return type followed by '=' or just '='
    if (pos < this.tokens.length) {
      const nextToken = this.tokens[pos];
      // If it's '=' directly, it's a function declaration
      if (nextToken.type === TokenType.ASSIGN) return true;
      // If it's an identifier (return type) followed by '=', it's also a declaration
      if (nextToken.type === TokenType.IDENTIFIER && 
          pos + 1 < this.tokens.length && 
          this.tokens[pos + 1].type === TokenType.ASSIGN) {
        return true;
      }
    }
    
    return false;
  }

  private canBeArgument(): boolean {
    // Check if the next token can be an argument to a function call
    // Used for space-separated function calls: print "Hello"
    // Note: MINUS is intentionally excluded because including it would cause
    // expressions like `n - 1` to be misparsed as `n` followed by `-1` argument
    const t = this.peek().type;
    return t === TokenType.STRING ||
           t === TokenType.NUMBER ||
           t === TokenType.BOOLEAN ||
           t === TokenType.NULL ||
           t === TokenType.IDENTIFIER ||
           t === TokenType.LBRACKET ||
           t === TokenType.LPAREN ||
           t === TokenType.LBRACE ||
           t === TokenType.TYPEOF ||
           t === TokenType.NEW ||
           t === TokenType.NOT ||
           t === TokenType.BITWISE_NOT;
  }

  private isLambdaPattern(): boolean {
    // Check if the current position matches a lambda pattern: (identifier...) expression
    // We're after the opening '(' and at the first identifier
    // A lambda has only identifiers until ')' and is followed by an expression
    let pos = this.current;
    
    // Skip all identifiers
    while (pos < this.tokens.length && this.tokens[pos].type === TokenType.IDENTIFIER) {
      pos++;
    }
    
    // Must end with ')'
    if (pos >= this.tokens.length || this.tokens[pos].type !== TokenType.RPAREN) {
      return false;
    }
    
    // After ')' must have an expression (not NEWLINE, EOF, or operators that wouldn't make sense)
    pos++;
    if (pos >= this.tokens.length) return false;
    
    const after = this.tokens[pos].type;
    // Lambda must be followed by an expression
    return after !== TokenType.NEWLINE && 
           after !== TokenType.EOF &&
           after !== TokenType.RPAREN &&
           after !== TokenType.RBRACKET &&
           after !== TokenType.RBRACE &&
           after !== TokenType.COMMA;
  }
}
