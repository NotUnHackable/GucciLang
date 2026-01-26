// GucciLang AST Node Types
export type ASTNode =
  | Program
  | Statement
  | Expression;

export interface Program {
  type: 'Program';
  body: Statement[];
}

export type Statement =
  | VariableDeclaration
  | FunctionDeclaration
  | StructDeclaration
  | ClassDeclaration
  | MethodDeclaration
  | EnumDeclaration
  | IfStatement
  | ForStatement
  | WhileStatement
  | DoWhileStatement
  | LoopStatement
  | MatchStatement
  | SwitchStatement
  | TryStatement
  | ThrowStatement
  | ReturnStatement
  | BreakStatement
  | ContinueStatement
  | ExpressionStatement
  | ImportStatement
  | PackageStatement
  | FuseStatement;

export interface VariableDeclaration {
  type: 'VariableDeclaration';
  name: string;
  typeAnnotation?: string;
  value: Expression;
  line: number;
}

export interface FunctionDeclaration {
  type: 'FunctionDeclaration';
  name: string;
  params: Parameter[];
  returnType?: string;
  body: Expression | Statement[];
  line: number;
}

export interface Parameter {
  name: string;
  typeAnnotation?: string;
}

export interface StructDeclaration {
  type: 'StructDeclaration';
  name: string;
  fields: StructField[];
  line: number;
}

export interface StructField {
  name: string;
  fieldType: string;
}

export interface EnumDeclaration {
  type: 'EnumDeclaration';
  name: string;
  variants: EnumVariant[];
  line: number;
}

export interface EnumVariant {
  name: string;
  data?: string[]; // Optional data types for algebraic data types
}

export interface MethodDeclaration {
  type: 'MethodDeclaration';
  structName: string;
  methodName: string;
  params: Parameter[];
  body: Expression | Statement[];
  line: number;
}

export interface IfStatement {
  type: 'IfStatement';
  condition: Expression;
  consequent: Statement[];
  alternate?: Statement[] | IfStatement;
  line: number;
}

export interface ForStatement {
  type: 'ForStatement';
  variable: string;
  iterable: Expression;
  body: Statement[];
  line: number;
}

export interface LoopStatement {
  type: 'LoopStatement';
  body: Statement[];
  line: number;
}

export interface MatchStatement {
  type: 'MatchStatement';
  value: Expression;
  cases: MatchCase[];
  line: number;
}

export interface MatchCase {
  pattern: Expression;
  body: Expression | Statement[];
}

export interface WhileStatement {
  type: 'WhileStatement';
  condition: Expression;
  body: Statement[];
  line: number;
}

export interface DoWhileStatement {
  type: 'DoWhileStatement';
  body: Statement[];
  condition: Expression;
  line: number;
}

export interface SwitchStatement {
  type: 'SwitchStatement';
  value: Expression;
  cases: SwitchCase[];
  defaultCase?: Statement[];
  line: number;
}

export interface SwitchCase {
  value: Expression;
  body: Statement[];
  fallthrough: boolean;
}

export interface TryStatement {
  type: 'TryStatement';
  tryBlock: Statement[];
  catchParam?: string;
  catchBlock?: Statement[];
  finallyBlock?: Statement[];
  line: number;
}

export interface ThrowStatement {
  type: 'ThrowStatement';
  value: Expression;
  line: number;
}

export interface ClassDeclaration {
  type: 'ClassDeclaration';
  name: string;
  superClass?: string;
  fields: StructField[];
  methods: MethodDeclaration[];
  line: number;
}

export interface ReturnStatement {
  type: 'ReturnStatement';
  value?: Expression;
  line: number;
}

export interface BreakStatement {
  type: 'BreakStatement';
  line: number;
}

export interface ContinueStatement {
  type: 'ContinueStatement';
  line: number;
}

export interface ExpressionStatement {
  type: 'ExpressionStatement';
  expression: Expression;
  line: number;
}

export interface ImportStatement {
  type: 'ImportStatement';
  module: string;
  alias?: string;
  line: number;
}

export interface PackageStatement {
  type: 'PackageStatement';
  ecosystem: string;
  packageName: string;
  alias: string;
  line: number;
}

export interface FuseStatement {
  type: 'FuseStatement';
  language: string;
  code: string;
  line: number;
}

export type Expression =
  | NumberLiteral
  | StringLiteral
  | BooleanLiteral
  | NullLiteral
  | ArrayLiteral
  | ObjectLiteral
  | Identifier
  | BinaryExpression
  | UnaryExpression
  | UpdateExpression
  | CallExpression
  | NewExpression
  | MemberExpression
  | IndexExpression
  | AssignmentExpression
  | RangeExpression
  | StructInstantiation
  | LambdaExpression
  | TernaryExpression
  | NullCoalescing
  | TypeofExpression
  | InstanceofExpression;

export interface NumberLiteral {
  type: 'NumberLiteral';
  value: number;
  line: number;
}

export interface StringLiteral {
  type: 'StringLiteral';
  value: string;
  line: number;
}

export interface BooleanLiteral {
  type: 'BooleanLiteral';
  value: boolean;
  line: number;
}

export interface ArrayLiteral {
  type: 'ArrayLiteral';
  elements: Expression[];
  line: number;
}

export interface Identifier {
  type: 'Identifier';
  name: string;
  line: number;
}

export interface BinaryExpression {
  type: 'BinaryExpression';
  operator: string;
  left: Expression;
  right: Expression;
  line: number;
}

export interface UnaryExpression {
  type: 'UnaryExpression';
  operator: string;
  operand: Expression;
  line: number;
}

export interface CallExpression {
  type: 'CallExpression';
  callee: Expression;
  arguments: Expression[];
  line: number;
}

export interface MemberExpression {
  type: 'MemberExpression';
  object: Expression;
  property: string;
  line: number;
}

export interface IndexExpression {
  type: 'IndexExpression';
  object: Expression;
  index: Expression;
  line: number;
}

export interface AssignmentExpression {
  type: 'AssignmentExpression';
  name: string;
  operator: string;
  value: Expression;
  line: number;
}

export interface RangeExpression {
  type: 'RangeExpression';
  start: Expression;
  end: Expression;
  line: number;
}

export interface StructInstantiation {
  type: 'StructInstantiation';
  structName: string;
  fields: { name: string; value: Expression }[];
  line: number;
}

export interface LambdaExpression {
  type: 'LambdaExpression';
  params: Parameter[];
  body: Expression;
  line: number;
}

export interface TernaryExpression {
  type: 'TernaryExpression';
  condition: Expression;
  consequent: Expression;
  alternate: Expression;
  line: number;
}

export interface NullLiteral {
  type: 'NullLiteral';
  line: number;
}

export interface ObjectLiteral {
  type: 'ObjectLiteral';
  properties: { key: string; value: Expression }[];
  line: number;
}

export interface UpdateExpression {
  type: 'UpdateExpression';
  operator: '++' | '--';
  argument: Expression;
  prefix: boolean;
  line: number;
}

export interface NewExpression {
  type: 'NewExpression';
  callee: Expression;
  arguments: Expression[];
  line: number;
}

export interface NullCoalescing {
  type: 'NullCoalescing';
  left: Expression;
  right: Expression;
  line: number;
}

export interface TypeofExpression {
  type: 'TypeofExpression';
  argument: Expression;
  line: number;
}

export interface InstanceofExpression {
  type: 'InstanceofExpression';
  left: Expression;
  right: Expression;
  line: number;
}
