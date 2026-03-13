// GucciLang AST Node Types

#[derive(Debug, Clone)]
pub enum ASTNode {
    Program(Program),
    Statement(Statement),
    Expression(Expression),
}

#[derive(Debug, Clone)]
pub struct Program {
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub enum Statement {
    VariableDeclaration(VariableDeclaration),
    FunctionDeclaration(FunctionDeclaration),
    StructDeclaration(StructDeclaration),
    MethodDeclaration(MethodDeclaration),
    ClassDeclaration(ClassDeclaration),
    EnumDeclaration(EnumDeclaration),
    IfStatement(IfStatement),
    ForStatement(ForStatement),
    WhileStatement(WhileStatement),
    DoWhileStatement(DoWhileStatement),
    LoopStatement(LoopStatement),
    SwitchStatement(SwitchStatement),
    TryStatement(TryStatement),
    ThrowStatement(ThrowStatement),
    MatchStatement(MatchStatement),
    ReturnStatement(ReturnStatement),
    BreakStatement(BreakStatement),
    ContinueStatement(ContinueStatement),
    ExpressionStatement(ExpressionStatement),
    ImportStatement(ImportStatement),
    PackageStatement(PackageStatement),
    FuseStatement(FuseStatement),
    // New statement types
    InterfaceDeclaration(InterfaceDeclaration),
    TraitDeclaration(TraitDeclaration),
    MixinDeclaration(MixinDeclaration),
    AbstractClassDeclaration(AbstractClassDeclaration),
    DestructuringDeclaration(DestructuringDeclaration),
    DecoratorStatement(DecoratorStatement),
    DeferStatement(DeferStatement),
    SpawnStatement(SpawnStatement),
    ChannelDeclaration(ChannelDeclaration),
    SelectStatement(SelectStatement),
    YieldStatement(YieldStatement),
    MacroDeclaration(MacroDeclaration),
    AssertStatement(AssertStatement),
}

// ============================================================
// Existing statement structs
// ============================================================

#[derive(Debug, Clone)]
pub struct VariableDeclaration {
    pub name: String,
    pub type_annotation: Option<String>,
    pub value: Expression,
    pub mutable: bool,
    pub decl_type: DeclType,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum DeclType {
    Inferred, // x = 5
    Const,    // const x = 5
    Let,      // let x = 5
}

#[derive(Debug, Clone)]
pub struct FunctionDeclaration {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<String>,
    pub body: FunctionBody,
    pub is_async: bool,
    pub generic_params: Vec<String>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum FunctionBody {
    Expression(Expression),
    Block(Vec<Statement>),
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub type_annotation: Option<String>,
    pub default_value: Option<Expression>,
    pub is_spread: bool,
}

#[derive(Debug, Clone)]
pub struct StructDeclaration {
    pub name: String,
    pub fields: Vec<StructField>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub field_type: String,
}

#[derive(Debug, Clone)]
pub struct MethodDeclaration {
    pub struct_name: String,
    pub method_name: String,
    pub params: Vec<Parameter>,
    pub body: FunctionBody,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct IfStatement {
    pub condition: Expression,
    pub consequent: Vec<Statement>,
    pub alternate: Option<Box<Alternate>>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum Alternate {
    Block(Vec<Statement>),
    IfStatement(IfStatement),
}

#[derive(Debug, Clone)]
pub struct ForStatement {
    pub variable: String,
    pub iterable: Expression,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct LoopStatement {
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct WhileStatement {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct DoWhileStatement {
    pub body: Vec<Statement>,
    pub condition: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SwitchStatement {
    pub value: Expression,
    pub cases: Vec<SwitchCase>,
    pub default: Option<Vec<Statement>>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SwitchCase {
    pub value: Expression,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct TryStatement {
    pub try_block: Vec<Statement>,
    pub catch_param: Option<String>,
    pub catch_block: Option<Vec<Statement>>,
    pub finally_block: Option<Vec<Statement>>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ThrowStatement {
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ClassDeclaration {
    pub name: String,
    pub parent: Option<String>,
    pub implements: Vec<String>,
    pub mixins: Vec<String>,
    pub fields: Vec<ClassField>,
    pub methods: Vec<ClassMethod>,
    pub static_methods: Vec<ClassMethod>,
    pub static_fields: Vec<ClassField>,
    pub constructor: Option<ClassMethod>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ClassField {
    pub name: String,
    pub field_type: String,
    pub visibility: Visibility,
    pub default_value: Option<Expression>,
}

#[derive(Debug, Clone)]
pub enum Visibility {
    Public,
    Private,
    Protected,
}

#[derive(Debug, Clone)]
pub struct ClassMethod {
    pub name: String,
    pub params: Vec<Parameter>,
    pub body: FunctionBody,
    pub visibility: Visibility,
    pub is_static: bool,
    pub is_async: bool,
}

#[derive(Debug, Clone)]
pub struct EnumDeclaration {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MatchStatement {
    pub value: Expression,
    pub cases: Vec<MatchCase>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub pattern: MatchPattern,
    pub guard: Option<Expression>,
    pub body: MatchCaseBody,
}

#[derive(Debug, Clone)]
pub enum MatchPattern {
    Expression(Expression),
    Wildcard,
    Destructure(Vec<String>),
}

#[derive(Debug, Clone)]
pub enum MatchCaseBody {
    Expression(Expression),
    Block(Vec<Statement>),
}

#[derive(Debug, Clone)]
pub struct ReturnStatement {
    pub value: Option<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct BreakStatement {
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ContinueStatement {
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ExpressionStatement {
    pub expression: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ImportStatement {
    pub module: String,
    pub alias: Option<String>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct PackageStatement {
    pub ecosystem: String,
    pub package_name: String,
    pub alias: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct FuseStatement {
    pub language: String,
    pub code: String,
    pub line: usize,
}

// ============================================================
// New statement structs
// ============================================================

#[derive(Debug, Clone)]
pub struct InterfaceDeclaration {
    pub name: String,
    pub generic_params: Vec<String>,
    pub extends: Vec<String>,
    pub methods: Vec<InterfaceMethod>,
    pub properties: Vec<InterfaceProperty>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct InterfaceMethod {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InterfaceProperty {
    pub name: String,
    pub prop_type: String,
}

#[derive(Debug, Clone)]
pub struct TraitDeclaration {
    pub name: String,
    pub generic_params: Vec<String>,
    pub methods: Vec<TraitMethod>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct TraitMethod {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<String>,
    pub default_body: Option<FunctionBody>,
}

#[derive(Debug, Clone)]
pub struct MixinDeclaration {
    pub name: String,
    pub methods: Vec<ClassMethod>,
    pub fields: Vec<ClassField>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct AbstractClassDeclaration {
    pub name: String,
    pub parent: Option<String>,
    pub fields: Vec<ClassField>,
    pub methods: Vec<ClassMethod>,
    pub abstract_methods: Vec<InterfaceMethod>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct DestructuringDeclaration {
    pub pattern: DestructurePattern,
    pub value: Expression,
    pub decl_type: DeclType,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum DestructurePattern {
    Array(Vec<String>),
    Object(Vec<ObjectPatternField>),
}

#[derive(Debug, Clone)]
pub struct ObjectPatternField {
    pub key: String,
    pub alias: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DecoratorStatement {
    pub name: String,
    pub arguments: Vec<Expression>,
    pub target: Box<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct DeferStatement {
    pub body: Box<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SpawnStatement {
    pub expression: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ChannelDeclaration {
    pub name: String,
    pub channel_type: Option<String>,
    pub buffer_size: Option<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SelectStatement {
    pub cases: Vec<SelectCase>,
    pub default: Option<Vec<Statement>>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SelectCase {
    pub channel: String,
    pub variable: Option<String>,
    pub is_send: bool,
    pub send_value: Option<Expression>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct YieldStatement {
    pub value: Option<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MacroDeclaration {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct AssertStatement {
    pub condition: Expression,
    pub message: Option<Expression>,
    pub line: usize,
}

// ============================================================
// Expressions
// ============================================================

#[derive(Debug, Clone)]
pub enum Expression {
    NumberLiteral(NumberLiteral),
    StringLiteral(StringLiteral),
    BooleanLiteral(BooleanLiteral),
    NullLiteral(NullLiteral),
    ArrayLiteral(ArrayLiteral),
    ObjectLiteral(ObjectLiteral),
    Identifier(Identifier),
    BinaryExpression(Box<BinaryExpression>),
    UnaryExpression(Box<UnaryExpression>),
    PostfixExpression(Box<PostfixExpression>),
    CallExpression(Box<CallExpression>),
    MemberExpression(Box<MemberExpression>),
    IndexExpression(Box<IndexExpression>),
    AssignmentExpression(Box<AssignmentExpression>),
    CompoundAssignmentExpression(Box<CompoundAssignmentExpression>),
    RangeExpression(Box<RangeExpression>),
    StructInstantiation(StructInstantiation),
    LambdaExpression(Box<LambdaExpression>),
    TernaryExpression(Box<TernaryExpression>),
    NullCoalescing(Box<NullCoalescing>),
    TypeofExpression(Box<TypeofExpression>),
    InstanceofExpression(Box<InstanceofExpression>),
    Wildcard(Wildcard),
    // New expression types
    PipeExpression(Box<PipeExpression>),
    SpreadExpression(Box<SpreadExpression>),
    TupleLiteral(TupleLiteral),
    SetLiteral(SetLiteral),
    MapLiteral(MapLiteral),
    ListComprehension(Box<ListComprehension>),
    OptionalChainExpression(Box<OptionalChainExpression>),
    AwaitExpression(Box<AwaitExpression>),
    IsExpression(Box<IsExpression>),
    MatchExpression(Box<MatchExpression>),
    WhenExpression(Box<WhenExpression>),
    NewExpression(Box<NewExpression>),
    InterpolatedString(InterpolatedString),
}

// ============================================================
// Existing expression structs
// ============================================================

#[derive(Debug, Clone)]
pub struct NumberLiteral {
    pub value: f64,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StringLiteral {
    pub value: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct BooleanLiteral {
    pub value: bool,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ArrayLiteral {
    pub elements: Vec<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ObjectLiteral {
    pub properties: Vec<ObjectProperty>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ObjectProperty {
    pub key: String,
    pub value: Expression,
}

#[derive(Debug, Clone)]
pub struct Identifier {
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct BinaryExpression {
    pub operator: String,
    pub left: Expression,
    pub right: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct UnaryExpression {
    pub operator: String,
    pub operand: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct PostfixExpression {
    pub operator: String,
    pub operand: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct CallExpression {
    pub callee: Expression,
    pub arguments: Vec<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MemberExpression {
    pub object: Expression,
    pub property: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct IndexExpression {
    pub object: Expression,
    pub index: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct AssignmentExpression {
    pub target: Box<Expression>,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct CompoundAssignmentExpression {
    pub target: Box<Expression>,
    pub operator: String,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct RangeExpression {
    pub start: Expression,
    pub end: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StructInstantiation {
    pub struct_name: String,
    pub fields: Vec<StructFieldValue>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StructFieldValue {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, Clone)]
pub struct LambdaExpression {
    pub params: Vec<Parameter>,
    pub body: FunctionBody,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct TernaryExpression {
    pub condition: Expression,
    pub consequent: Expression,
    pub alternate: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Wildcard {
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct NullLiteral {
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct NullCoalescing {
    pub left: Expression,
    pub right: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct TypeofExpression {
    pub operand: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct InstanceofExpression {
    pub left: Expression,
    pub right: String,
    pub line: usize,
}

// ============================================================
// New expression structs
// ============================================================

#[derive(Debug, Clone)]
pub struct PipeExpression {
    pub left: Expression,
    pub right: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SpreadExpression {
    pub expression: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct TupleLiteral {
    pub elements: Vec<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct SetLiteral {
    pub elements: Vec<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MapLiteral {
    pub entries: Vec<MapEntry>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MapEntry {
    pub key: Expression,
    pub value: Expression,
}

#[derive(Debug, Clone)]
pub struct ListComprehension {
    pub expression: Expression,
    pub variable: String,
    pub iterable: Expression,
    pub condition: Option<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct OptionalChainExpression {
    pub object: Expression,
    pub property: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct AwaitExpression {
    pub expression: Expression,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct IsExpression {
    pub left: Expression,
    pub type_name: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct MatchExpression {
    pub value: Expression,
    pub cases: Vec<MatchCase>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct WhenExpression {
    pub cases: Vec<WhenCase>,
    pub else_body: Option<Box<Expression>>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct WhenCase {
    pub condition: Expression,
    pub body: Expression,
}

#[derive(Debug, Clone)]
pub struct NewExpression {
    pub class_name: String,
    pub arguments: Vec<Expression>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct InterpolatedString {
    pub parts: Vec<InterpolatedPart>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum InterpolatedPart {
    Literal(String),
    Expression(Expression),
}
