// GucciLang - Main Entry Point
export { Lexer, Token, TokenType } from './lexer.js';
export { Parser } from './parser.js';
export * from './ast.js';
export { Interpreter, Environment, GucciValue } from './interpreter.js';

import { Lexer } from './lexer.js';
import { Parser } from './parser.js';
import { Interpreter } from './interpreter.js';

/**
 * Run GucciLang source code and return the result
 */
export async function run(source: string): Promise<import('./interpreter.js').GucciValue> {
  const lexer = new Lexer(source);
  const tokens = lexer.tokenize();
  const parser = new Parser(tokens);
  const ast = parser.parse();
  const interpreter = new Interpreter();
  return interpreter.execute(ast);
}

/**
 * Parse GucciLang source code and return the AST
 */
export function parse(source: string): import('./ast.js').Program {
  const lexer = new Lexer(source);
  const tokens = lexer.tokenize();
  const parser = new Parser(tokens);
  return parser.parse();
}

/**
 * Tokenize GucciLang source code
 */
export function tokenize(source: string): import('./lexer.js').Token[] {
  const lexer = new Lexer(source);
  return lexer.tokenize();
}
