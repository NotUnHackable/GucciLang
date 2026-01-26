// GucciLang Test Suite
import { test, describe, before } from 'node:test';
import assert from 'node:assert';
import { Lexer, TokenType } from '../dist/lexer.js';
import { Parser } from '../dist/parser.js';
import { Interpreter } from '../dist/interpreter.js';

// Helper to run code and capture output
async function runCode(source) {
  const lexer = new Lexer(source);
  const tokens = lexer.tokenize();
  const parser = new Parser(tokens);
  const ast = parser.parse();
  const interpreter = new Interpreter();
  
  // Capture console.log output
  const output = [];
  const originalLog = console.log;
  console.log = (...args) => output.push(args.join(' '));
  
  try {
    await interpreter.execute(ast);
  } finally {
    console.log = originalLog;
  }
  
  return output;
}

describe('Lexer', () => {
  test('tokenizes numbers', () => {
    const lexer = new Lexer('42 3.14');
    const tokens = lexer.tokenize();
    assert.strictEqual(tokens[0].type, TokenType.NUMBER);
    assert.strictEqual(tokens[0].value, '42');
    assert.strictEqual(tokens[1].type, TokenType.NUMBER);
    assert.strictEqual(tokens[1].value, '3.14');
  });

  test('tokenizes strings', () => {
    const lexer = new Lexer('"hello" \'world\'');
    const tokens = lexer.tokenize();
    assert.strictEqual(tokens[0].type, TokenType.STRING);
    assert.strictEqual(tokens[0].value, 'hello');
    assert.strictEqual(tokens[1].type, TokenType.STRING);
    assert.strictEqual(tokens[1].value, 'world');
  });

  test('tokenizes identifiers', () => {
    const lexer = new Lexer('foo bar_baz');
    const tokens = lexer.tokenize();
    assert.strictEqual(tokens[0].type, TokenType.IDENTIFIER);
    assert.strictEqual(tokens[0].value, 'foo');
    assert.strictEqual(tokens[1].type, TokenType.IDENTIFIER);
    assert.strictEqual(tokens[1].value, 'bar_baz');
  });

  test('tokenizes keywords', () => {
    const lexer = new Lexer('if else for loop return');
    const tokens = lexer.tokenize();
    assert.strictEqual(tokens[0].type, TokenType.IF);
    assert.strictEqual(tokens[1].type, TokenType.ELSE);
    assert.strictEqual(tokens[2].type, TokenType.FOR);
    assert.strictEqual(tokens[3].type, TokenType.LOOP);
    assert.strictEqual(tokens[4].type, TokenType.RETURN);
  });

  test('tokenizes operators', () => {
    const lexer = new Lexer('+ - * / % == != < <= > >= && ||');
    const tokens = lexer.tokenize();
    assert.strictEqual(tokens[0].type, TokenType.PLUS);
    assert.strictEqual(tokens[1].type, TokenType.MINUS);
    assert.strictEqual(tokens[2].type, TokenType.STAR);
    assert.strictEqual(tokens[3].type, TokenType.SLASH);
    assert.strictEqual(tokens[4].type, TokenType.MODULO);
    assert.strictEqual(tokens[5].type, TokenType.EQUALS);
    assert.strictEqual(tokens[6].type, TokenType.NOT_EQUALS);
    assert.strictEqual(tokens[7].type, TokenType.LESS);
    assert.strictEqual(tokens[8].type, TokenType.LESS_EQUALS);
    assert.strictEqual(tokens[9].type, TokenType.GREATER);
    assert.strictEqual(tokens[10].type, TokenType.GREATER_EQUALS);
    assert.strictEqual(tokens[11].type, TokenType.AND);
    assert.strictEqual(tokens[12].type, TokenType.OR);
  });

  test('handles indentation', () => {
    const lexer = new Lexer('if x\n  y\nz');
    const tokens = lexer.tokenize();
    const types = tokens.map(t => t.type);
    assert.ok(types.includes(TokenType.INDENT));
    assert.ok(types.includes(TokenType.DEDENT));
  });
});

describe('Parser', () => {
  test('parses variable declarations', () => {
    const lexer = new Lexer('x = 42\n');
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();
    
    assert.strictEqual(ast.body.length, 1);
    assert.strictEqual(ast.body[0].type, 'VariableDeclaration');
    assert.strictEqual(ast.body[0].name, 'x');
  });

  test('parses function declarations', () => {
    const lexer = new Lexer('add(a b) = a + b\n');
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();
    
    assert.strictEqual(ast.body.length, 1);
    assert.strictEqual(ast.body[0].type, 'FunctionDeclaration');
    assert.strictEqual(ast.body[0].name, 'add');
    assert.strictEqual(ast.body[0].params.length, 2);
  });

  test('parses if statements', () => {
    const lexer = new Lexer('if x > 0\n  print "positive"\n');
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();
    
    assert.strictEqual(ast.body.length, 1);
    assert.strictEqual(ast.body[0].type, 'IfStatement');
  });

  test('parses for loops', () => {
    const lexer = new Lexer('for i 1..10\n  print i\n');
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();
    
    assert.strictEqual(ast.body.length, 1);
    assert.strictEqual(ast.body[0].type, 'ForStatement');
    assert.strictEqual(ast.body[0].variable, 'i');
  });

  test('parses struct declarations', () => {
    const lexer = new Lexer('Person { name String age Int }\n');
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();
    
    assert.strictEqual(ast.body.length, 1);
    assert.strictEqual(ast.body[0].type, 'StructDeclaration');
    assert.strictEqual(ast.body[0].name, 'Person');
    assert.strictEqual(ast.body[0].fields.length, 2);
  });
});

describe('Interpreter', () => {
  test('evaluates arithmetic expressions', async () => {
    const output = await runCode('print 2 + 3 * 4\n');
    assert.strictEqual(output[0], '14');
  });

  test('evaluates string concatenation', async () => {
    const output = await runCode('print "Hello, " + "World!"\n');
    assert.strictEqual(output[0], 'Hello, World!');
  });

  test('evaluates variables', async () => {
    const output = await runCode('x = 42\nprint x\n');
    assert.strictEqual(output[0], '42');
  });

  test('evaluates function calls', async () => {
    const output = await runCode('add(a b) = a + b\nprint add(3, 4)\n');
    assert.strictEqual(output[0], '7');
  });

  test('evaluates if-else statements', async () => {
    const output = await runCode(`
x = 10
if x > 5
  print "big"
else
  print "small"
`);
    assert.strictEqual(output[0], 'big');
  });

  test('evaluates for loops', async () => {
    const output = await runCode(`
for i 1..4
  print i
`);
    assert.deepStrictEqual(output, ['1', '2', '3']);
  });

  test('evaluates arrays', async () => {
    const output = await runCode(`
arr = [1, 2, 3]
print arr[0]
print len(arr)
`);
    assert.strictEqual(output[0], '1');
    assert.strictEqual(output[1], '3');
  });

  test('evaluates map function', async () => {
    const output = await runCode(`
arr = [1, 2, 3]
doubled = map(arr, (x) x * 2)
print doubled
`);
    assert.strictEqual(output[0], '[2, 4, 6]');
  });

  test('evaluates filter function', async () => {
    const output = await runCode(`
arr = [1, 2, 3, 4, 5]
evens = filter(arr, (x) x % 2 == 0)
print evens
`);
    assert.strictEqual(output[0], '[2, 4]');
  });

  test('evaluates reduce function', async () => {
    const output = await runCode(`
arr = [1, 2, 3, 4, 5]
sum = reduce(arr, (a b) a + b, 0)
print sum
`);
    assert.strictEqual(output[0], '15');
  });

  test('evaluates recursive functions', async () => {
    const output = await runCode(`
factorial(n) =
  if n <= 1
    return 1
  else
    return n * factorial(n - 1)
print factorial(5)
`);
    assert.strictEqual(output[0], '120');
  });

  test('evaluates structs and methods', async () => {
    const output = await runCode(`
Point { x Int y Int }
Point.sum(self) = self.x + self.y
p = Point { x 3 y 4 }
print p.sum
`);
    assert.strictEqual(output[0], '7');
  });

  test('evaluates string interpolation', async () => {
    const output = await runCode(`
name = "World"
print "Hello, {name}!"
`);
    assert.strictEqual(output[0], 'Hello, World!');
  });

  test('evaluates while loops', async () => {
    const output = await runCode(`
i = 0
while i < 3
  print i
  i = i + 1
`);
    assert.deepStrictEqual(output, ['0', '1', '2']);
  });

  test('evaluates do-while loops', async () => {
    const output = await runCode(`
i = 0
do
  print i
  i = i + 1
while i < 3
`);
    assert.deepStrictEqual(output, ['0', '1', '2']);
  });

  test('evaluates switch statements', async () => {
    const output = await runCode(`
x = 2
switch x
  case 1
    print "one"
  case 2
    print "two"
  case 3
    print "three"
  default
    print "unknown"
`);
    assert.strictEqual(output[0], 'two');
  });

  test('evaluates try-catch', async () => {
    const output = await runCode(`
try
  throw "error!"
catch e
  print e
`);
    assert.strictEqual(output[0], 'error!');
  });

  test('evaluates bitwise operators', async () => {
    const output = await runCode(`
print (5 & 3)
print (5 | 3)
print (5 ^ 3)
print (2 << 1)
print (8 >> 1)
print (~0)
`);
    assert.strictEqual(output[0], '1');
    assert.strictEqual(output[1], '7');
    assert.strictEqual(output[2], '6');
    assert.strictEqual(output[3], '4');
    assert.strictEqual(output[4], '4');
    assert.strictEqual(output[5], '-1');
  });

  test('evaluates null coalescing', async () => {
    const output = await runCode(`
x = null
y = 5
print x ?? 10
print y ?? 10
`);
    assert.strictEqual(output[0], '10');
    assert.strictEqual(output[1], '5');
  });

  test('evaluates class declarations', async () => {
    const output = await runCode(`
class Animal
  name String
  speak(self) = "..."

dog = Animal("Rex")
print dog.name
`);
    assert.strictEqual(output[0], 'Rex');
  });

  test('evaluates typeof expressions', async () => {
    const output = await runCode(`
print typeof 42
print typeof "hello"
print typeof true
print typeof [1, 2, 3]
print typeof null
`);
    assert.strictEqual(output[0], 'number');
    assert.strictEqual(output[1], 'string');
    assert.strictEqual(output[2], 'boolean');
    assert.strictEqual(output[3], 'array');
    assert.strictEqual(output[4], 'null');
  });
});
