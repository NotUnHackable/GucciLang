// GucciLang Interpreter

use crate::ast::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum GucciValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Null,
    Array(Rc<RefCell<Vec<GucciValue>>>),
    Struct(GucciStruct),
    Class(GucciClassInstance),
    Function(GucciFunction),
    Builtin(GucciBuiltin),
    Range(GucciRange),
    EnumVariant(GucciEnumVariant),
    Tuple(Vec<GucciValue>),
    Set(Rc<RefCell<Vec<GucciValue>>>),
    Map(Rc<RefCell<Vec<(GucciValue, GucciValue)>>>),
    Object(Rc<RefCell<HashMap<String, GucciValue>>>),
    Channel(GucciChannel),
}

#[derive(Debug, Clone)]
pub struct GucciStruct {
    pub type_name: String,
    pub fields: HashMap<String, GucciValue>,
}

#[derive(Debug, Clone)]
pub struct GucciFunction {
    pub name: String,
    pub params: Vec<Parameter>,
    pub body: FunctionBody,
    pub closure: Rc<RefCell<Environment>>,
}

#[derive(Clone)]
pub struct GucciBuiltin {
    pub name: String,
    pub func: fn(&mut Interpreter, Vec<GucciValue>) -> Result<GucciValue, String>,
}

impl std::fmt::Debug for GucciBuiltin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GucciBuiltin({})", self.name)
    }
}

#[derive(Debug, Clone)]
pub struct GucciRange {
    pub start: i64,
    pub end: i64,
}

#[derive(Debug, Clone)]
pub struct GucciClassInstance {
    pub class_name: String,
    pub fields: HashMap<String, GucciValue>,
    pub parent_class: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GucciChannel {
    pub name: String,
    pub buffer: Rc<RefCell<Vec<GucciValue>>>,
}

#[derive(Debug, Clone)]
pub struct GucciEnumVariant {
    pub enum_name: String,
    pub variant_name: String,
    pub fields: HashMap<String, GucciValue>,
}

#[derive(Debug, Clone)]
pub struct GucciClassDef {
    pub name: String,
    pub parent: Option<String>,
    pub fields: Vec<ClassField>,
    pub methods: HashMap<String, GucciFunction>,
}

#[derive(Debug, Clone)]
pub struct GucciEnumDef {
    pub name: String,
    pub variants: HashMap<String, Vec<String>>,
}

#[derive(Debug)]
pub enum GucciException {
    Thrown(GucciValue),
}

#[derive(Debug)]
pub struct Environment {
    values: HashMap<String, GucciValue>,
    parent: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Rc<RefCell<Environment>>) -> Self {
        Environment {
            values: HashMap::new(),
            parent: Some(parent),
        }
    }

    pub fn define(&mut self, name: String, value: GucciValue) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Result<GucciValue, String> {
        if let Some(value) = self.values.get(name) {
            return Ok(value.clone());
        }
        if let Some(parent) = &self.parent {
            return parent.borrow().get(name);
        }
        Err(format!("Undefined variable: {}", name))
    }

    pub fn set(&mut self, name: &str, value: GucciValue) -> Result<(), String> {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return Ok(());
        }
        if let Some(parent) = &self.parent {
            return parent.borrow_mut().set(name, value);
        }
        Err(format!("Undefined variable: {}", name))
    }

    pub fn has(&self, name: &str) -> bool {
        if self.values.contains_key(name) {
            return true;
        }
        if let Some(parent) = &self.parent {
            return parent.borrow().has(name);
        }
        false
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

// Control flow exceptions
#[derive(Debug)]
pub enum ControlFlow {
    Return(GucciValue),
    Break,
    Continue,
}

pub struct Interpreter {
    global_env: Rc<RefCell<Environment>>,
    struct_defs: HashMap<String, StructDeclaration>,
    method_defs: HashMap<String, HashMap<String, MethodDeclaration>>,
    class_defs: HashMap<String, GucciClassDef>,
    enum_defs: HashMap<String, GucciEnumDef>,
    interface_defs: HashMap<String, InterfaceDeclaration>,
    trait_defs: HashMap<String, TraitDeclaration>,
    mixin_defs: HashMap<String, MixinDeclaration>,
    macro_defs: HashMap<String, MacroDeclaration>,
    decorator_defs: HashMap<String, GucciValue>,
    defer_stack: Vec<Statement>,
}

impl Interpreter {
    pub fn new() -> Self {
        let env = Rc::new(RefCell::new(Environment::new()));
        let mut interpreter = Interpreter {
            global_env: env,
            struct_defs: HashMap::new(),
            method_defs: HashMap::new(),
            class_defs: HashMap::new(),
            enum_defs: HashMap::new(),
            interface_defs: HashMap::new(),
            trait_defs: HashMap::new(),
            mixin_defs: HashMap::new(),
            macro_defs: HashMap::new(),
            decorator_defs: HashMap::new(),
            defer_stack: Vec::new(),
        };
        interpreter.setup_builtins();
        interpreter
    }

    fn setup_builtins(&mut self) {
        // Print function
        self.global_env.borrow_mut().define(
            "print".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "print".to_string(),
                func: |interp, args| {
                    let output: Vec<String> = args.iter().map(|a| interp.stringify(a)).collect();
                    println!("{}", output.join(" "));
                    Ok(GucciValue::Null)
                },
            }),
        );

        // Type function
        self.global_env.borrow_mut().define(
            "type".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "type".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("type() requires 1 argument".to_string());
                    }
                    let type_name = match &args[0] {
                        GucciValue::Number(_) => "Number",
                        GucciValue::String(_) => "String",
                        GucciValue::Boolean(_) => "Boolean",
                        GucciValue::Null => "null",
                        GucciValue::Array(_) => "Array",
                        GucciValue::Struct(s) => &s.type_name,
                        GucciValue::Class(c) => &c.class_name,
                        GucciValue::Function(_) => "Function",
                        GucciValue::Builtin(_) => "Function",
                        GucciValue::Range(_) => "Range",
                        GucciValue::EnumVariant(v) => &v.enum_name,
                        GucciValue::Tuple(_) => "Tuple",
                        GucciValue::Set(_) => "Set",
                        GucciValue::Map(_) => "Map",
                        GucciValue::Object(_) => "Object",
                        GucciValue::Channel(_) => "Channel",
                    };
                    Ok(GucciValue::String(type_name.to_string()))
                },
            }),
        );

        // Length function
        self.global_env.borrow_mut().define(
            "len".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "len".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("len() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(s) => Ok(GucciValue::Number(s.len() as f64)),
                        GucciValue::Array(arr) => Ok(GucciValue::Number(arr.borrow().len() as f64)),
                        GucciValue::Tuple(t) => Ok(GucciValue::Number(t.len() as f64)),
                        GucciValue::Set(s) => Ok(GucciValue::Number(s.borrow().len() as f64)),
                        GucciValue::Map(m) => Ok(GucciValue::Number(m.borrow().len() as f64)),
                        GucciValue::Object(o) => Ok(GucciValue::Number(o.borrow().len() as f64)),
                        _ => Err("len() requires a string, array, tuple, set, map, or object".to_string()),
                    }
                },
            }),
        );

        // Range function
        self.global_env.borrow_mut().define(
            "range".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "range".to_string(),
                func: |_, args| match args.len() {
                    1 => match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Range(GucciRange {
                            start: 0,
                            end: *n as i64,
                        })),
                        _ => Err("range() requires numbers".to_string()),
                    },
                    2 => match (&args[0], &args[1]) {
                        (GucciValue::Number(start), GucciValue::Number(end)) => {
                            Ok(GucciValue::Range(GucciRange {
                                start: *start as i64,
                                end: *end as i64,
                            }))
                        }
                        _ => Err("range() requires numbers".to_string()),
                    },
                    _ => Err("range() requires 1 or 2 arguments".to_string()),
                },
            }),
        );

        // Push function
        self.global_env.borrow_mut().define(
            "push".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "push".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("push() requires 2 arguments".to_string());
                    }
                    match &args[0] {
                        GucciValue::Array(arr) => {
                            arr.borrow_mut().push(args[1].clone());
                            Ok(args[0].clone())
                        }
                        _ => Err("push() requires an array".to_string()),
                    }
                },
            }),
        );

        // Pop function
        self.global_env.borrow_mut().define(
            "pop".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "pop".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("pop() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Array(arr) => {
                            Ok(arr.borrow_mut().pop().unwrap_or(GucciValue::Null))
                        }
                        _ => Err("pop() requires an array".to_string()),
                    }
                },
            }),
        );

        // Set function - set array element at index: set(arr, index, value)
        self.global_env.borrow_mut().define(
            "set".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "set".to_string(),
                func: |_, args| {
                    if args.len() != 3 {
                        return Err("set() requires 3 arguments: array, index, value".to_string());
                    }
                    let index = match &args[1] {
                        GucciValue::Number(n) => *n as usize,
                        _ => return Err("set() index must be a number".to_string()),
                    };
                    match &args[0] {
                        GucciValue::Array(arr) => {
                            let mut arr_mut = arr.borrow_mut();
                            if index >= arr_mut.len() {
                                return Err(format!(
                                    "Index {} out of bounds for array of length {}",
                                    index,
                                    arr_mut.len()
                                ));
                            }
                            arr_mut[index] = args[2].clone();
                            Ok(args[2].clone())
                        }
                        _ => Err("set() requires an array".to_string()),
                    }
                },
            }),
        );

        // Slice function
        self.global_env.borrow_mut().define(
            "slice".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "slice".to_string(),
                func: |_, args| {
                    if args.len() < 2 {
                        return Err("slice() requires at least 2 arguments".to_string());
                    }
                    let start = match &args[1] {
                        GucciValue::Number(n) => *n as usize,
                        _ => return Err("slice() start must be a number".to_string()),
                    };
                    let end = if args.len() > 2 {
                        match &args[2] {
                            GucciValue::Number(n) => Some(*n as usize),
                            _ => return Err("slice() end must be a number".to_string()),
                        }
                    } else {
                        None
                    };

                    match &args[0] {
                        GucciValue::Array(arr) => {
                            let arr = arr.borrow();
                            let end = end.unwrap_or(arr.len());
                            let sliced: Vec<GucciValue> = arr[start..end].to_vec();
                            Ok(GucciValue::Array(Rc::new(RefCell::new(sliced))))
                        }
                        GucciValue::String(s) => {
                            let end = end.unwrap_or(s.len());
                            Ok(GucciValue::String(s[start..end].to_string()))
                        }
                        _ => Err("slice() requires an array or string".to_string()),
                    }
                },
            }),
        );

        // Map function
        self.global_env.borrow_mut().define(
            "map".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "map".to_string(),
                func: |interp, args| {
                    if args.len() != 2 {
                        return Err("map() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::Array(arr), func) => {
                            let arr = arr.borrow();
                            let mut result = Vec::new();
                            for item in arr.iter() {
                                result
                                    .push(interp.call_function(func.clone(), vec![item.clone()])?);
                            }
                            Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
                        }
                        _ => Err("map() requires an array and a function".to_string()),
                    }
                },
            }),
        );

        // Filter function
        self.global_env.borrow_mut().define(
            "filter".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "filter".to_string(),
                func: |interp, args| {
                    if args.len() != 2 {
                        return Err("filter() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::Array(arr), func) => {
                            let arr = arr.borrow();
                            let mut result = Vec::new();
                            for item in arr.iter() {
                                let predicate =
                                    interp.call_function(func.clone(), vec![item.clone()])?;
                                if interp.is_truthy(&predicate) {
                                    result.push(item.clone());
                                }
                            }
                            Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
                        }
                        _ => Err("filter() requires an array and a function".to_string()),
                    }
                },
            }),
        );

        // Reduce function
        self.global_env.borrow_mut().define(
            "reduce".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "reduce".to_string(),
                func: |interp, args| {
                    if args.len() != 3 {
                        return Err("reduce() requires 3 arguments".to_string());
                    }
                    match (&args[0], &args[1], &args[2]) {
                        (GucciValue::Array(arr), func, initial) => {
                            let arr = arr.borrow();
                            let mut acc = initial.clone();
                            for item in arr.iter() {
                                acc =
                                    interp.call_function(func.clone(), vec![acc, item.clone()])?;
                            }
                            Ok(acc)
                        }
                        _ => Err(
                            "reduce() requires an array, a function, and an initial value"
                                .to_string(),
                        ),
                    }
                },
            }),
        );

        // Contains function
        self.global_env.borrow_mut().define(
            "contains".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "contains".to_string(),
                func: |interp, args| {
                    if args.len() != 2 {
                        return Err("contains() requires 2 arguments".to_string());
                    }
                    match &args[0] {
                        GucciValue::Array(arr) => {
                            let arr = arr.borrow();
                            for item in arr.iter() {
                                if interp.values_equal(item, &args[1]) {
                                    return Ok(GucciValue::Boolean(true));
                                }
                            }
                            Ok(GucciValue::Boolean(false))
                        }
                        GucciValue::String(s) => match &args[1] {
                            GucciValue::String(needle) => {
                                Ok(GucciValue::Boolean(s.contains(needle)))
                            }
                            _ => Err("contains() with string requires string needle".to_string()),
                        },
                        _ => Err("contains() requires an array or string".to_string()),
                    }
                },
            }),
        );

        // str function
        self.global_env.borrow_mut().define(
            "str".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "str".to_string(),
                func: |interp, args| {
                    if args.is_empty() {
                        return Err("str() requires 1 argument".to_string());
                    }
                    Ok(GucciValue::String(interp.stringify(&args[0])))
                },
            }),
        );

        // num function
        self.global_env.borrow_mut().define(
            "num".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "num".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("num() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(*n)),
                        GucciValue::String(s) => {
                            let trimmed = s.trim();
                            if trimmed.is_empty() {
                                return Ok(GucciValue::Number(0.0));
                            }
                            trimmed
                                .parse::<f64>()
                                .map(GucciValue::Number)
                                .map_err(|_| format!("Cannot convert '{}' to number", s))
                        }
                        GucciValue::Boolean(b) => {
                            Ok(GucciValue::Number(if *b { 1.0 } else { 0.0 }))
                        }
                        GucciValue::Null => Ok(GucciValue::Number(0.0)),
                        _ => Err("Cannot convert to number".to_string()),
                    }
                },
            }),
        );

        // Math functions
        self.global_env.borrow_mut().define(
            "abs".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "abs".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("abs() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(n.abs())),
                        _ => Err("abs() requires a number".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "min".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "min".to_string(),
                func: |_, args| {
                    let mut nums: Vec<f64> = Vec::new();
                    for arg in &args {
                        match arg {
                            GucciValue::Number(n) => nums.push(*n),
                            GucciValue::Array(arr) => {
                                for item in arr.borrow().iter() {
                                    if let GucciValue::Number(n) = item {
                                        nums.push(*n);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if nums.is_empty() {
                        return Err("min() requires at least 1 number".to_string());
                    }
                    Ok(GucciValue::Number(
                        nums.iter().cloned().fold(f64::INFINITY, f64::min),
                    ))
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "max".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "max".to_string(),
                func: |_, args| {
                    let mut nums: Vec<f64> = Vec::new();
                    for arg in &args {
                        match arg {
                            GucciValue::Number(n) => nums.push(*n),
                            GucciValue::Array(arr) => {
                                for item in arr.borrow().iter() {
                                    if let GucciValue::Number(n) = item {
                                        nums.push(*n);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if nums.is_empty() {
                        return Err("max() requires at least 1 number".to_string());
                    }
                    Ok(GucciValue::Number(
                        nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    ))
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "floor".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "floor".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("floor() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(n.floor())),
                        _ => Err("floor() requires a number".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "ceil".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "ceil".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("ceil() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(n.ceil())),
                        _ => Err("ceil() requires a number".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "round".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "round".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("round() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(n.round())),
                        _ => Err("round() requires a number".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "sqrt".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "sqrt".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("sqrt() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::Number(n) => Ok(GucciValue::Number(n.sqrt())),
                        _ => Err("sqrt() requires a number".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "pow".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "pow".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("pow() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::Number(base), GucciValue::Number(exp)) => {
                            Ok(GucciValue::Number(base.powf(*exp)))
                        }
                        _ => Err("pow() requires numbers".to_string()),
                    }
                },
            }),
        );

        // String functions
        self.global_env.borrow_mut().define(
            "split".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "split".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("split() requires at least 1 argument".to_string());
                    }
                    let sep = if args.len() > 1 {
                        match &args[1] {
                            GucciValue::String(s) => s.clone(),
                            _ => " ".to_string(),
                        }
                    } else {
                        " ".to_string()
                    };
                    match &args[0] {
                        GucciValue::String(s) => {
                            let parts: Vec<GucciValue> = s
                                .split(&sep)
                                .map(|p| GucciValue::String(p.to_string()))
                                .collect();
                            Ok(GucciValue::Array(Rc::new(RefCell::new(parts))))
                        }
                        _ => Err("split() requires a string".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "join".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "join".to_string(),
                func: |interp, args| {
                    if args.is_empty() {
                        return Err("join() requires at least 1 argument".to_string());
                    }
                    let sep = if args.len() > 1 {
                        match &args[1] {
                            GucciValue::String(s) => s.clone(),
                            _ => "".to_string(),
                        }
                    } else {
                        "".to_string()
                    };
                    match &args[0] {
                        GucciValue::Array(arr) => {
                            let parts: Vec<String> =
                                arr.borrow().iter().map(|v| interp.stringify(v)).collect();
                            Ok(GucciValue::String(parts.join(&sep)))
                        }
                        _ => Err("join() requires an array".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "upper".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "upper".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("upper() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(s) => Ok(GucciValue::String(s.to_uppercase())),
                        _ => Err("upper() requires a string".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "lower".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "lower".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("lower() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(s) => Ok(GucciValue::String(s.to_lowercase())),
                        _ => Err("lower() requires a string".to_string()),
                    }
                },
            }),
        );

        // Substring function (alias for slice on strings)
        self.global_env.borrow_mut().define(
            "substring".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "substring".to_string(),
                func: |_, args| {
                    if args.len() < 2 {
                        return Err("substring() requires at least 2 arguments".to_string());
                    }
                    let start = match &args[1] {
                        GucciValue::Number(n) => *n as usize,
                        _ => return Err("substring() start must be a number".to_string()),
                    };
                    let end = if args.len() > 2 {
                        match &args[2] {
                            GucciValue::Number(n) => Some(*n as usize),
                            _ => return Err("substring() end must be a number".to_string()),
                        }
                    } else {
                        None
                    };
                    match &args[0] {
                        GucciValue::String(s) => {
                            let end = end.unwrap_or(s.len());
                            let start = start.min(s.len());
                            let end = end.min(s.len());
                            Ok(GucciValue::String(s[start..end].to_string()))
                        }
                        _ => Err("substring() requires a string".to_string()),
                    }
                },
            }),
        );

        // charAt function
        self.global_env.borrow_mut().define(
            "charAt".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "charAt".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("charAt() requires 2 arguments: string and index".to_string());
                    }
                    let index = match &args[1] {
                        GucciValue::Number(n) => *n as usize,
                        _ => return Err("charAt() index must be a number".to_string()),
                    };
                    match &args[0] {
                        GucciValue::String(s) => {
                            if index >= s.len() {
                                return Err(format!(
                                    "Index {} out of bounds for string of length {}",
                                    index,
                                    s.len()
                                ));
                            }
                            Ok(GucciValue::String(
                                s.chars().nth(index).unwrap().to_string(),
                            ))
                        }
                        _ => Err("charAt() requires a string".to_string()),
                    }
                },
            }),
        );

        // indexOf function
        self.global_env.borrow_mut().define(
            "indexOf".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "indexOf".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("indexOf() requires 2 arguments: string and search".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::String(s), GucciValue::String(search)) => {
                            match s.find(search.as_str()) {
                                Some(index) => Ok(GucciValue::Number(index as f64)),
                                None => Ok(GucciValue::Number(-1.0)),
                            }
                        }
                        _ => Err("indexOf() requires strings".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "trim".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "trim".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("trim() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(s) => Ok(GucciValue::String(s.trim().to_string())),
                        _ => Err("trim() requires a string".to_string()),
                    }
                },
            }),
        );

        // Time function
        self.global_env.borrow_mut().define(
            "time".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "time".to_string(),
                func: |_, _| {
                    use std::time::{SystemTime, UNIX_EPOCH};
                    let duration = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default();
                    Ok(GucciValue::Number(duration.as_millis() as f64))
                },
            }),
        );

        // Input function
        self.global_env.borrow_mut().define(
            "input".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "input".to_string(),
                func: |interp, args| {
                    if !args.is_empty() {
                        print!("{}", interp.stringify(&args[0]));
                        use std::io::Write;
                        std::io::stdout().flush().ok();
                    }
                    let mut input = String::new();
                    use std::io::BufRead;
                    let stdin = std::io::stdin();
                    let mut handle = stdin.lock();
                    match handle.read_line(&mut input) {
                        Ok(0) => Err("Unexpected end of input (EOF)".to_string()),
                        Ok(_) => Ok(GucciValue::String(input.trim().to_string())),
                        Err(e) => Err(format!("Failed to read input: {}", e)),
                    }
                },
            }),
        );

        // File I/O functions
        self.global_env.borrow_mut().define(
            "read_file".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "read_file".to_string(),
                func: |_interp, args| {
                    if args.is_empty() {
                        return Err("read_file() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(path) => std::fs::read_to_string(path)
                            .map(GucciValue::String)
                            .map_err(|e| format!("Failed to read file: {}", e)),
                        _ => Err("read_file() requires a string path".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "write_file".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "write_file".to_string(),
                func: |_interp, args| {
                    if args.len() != 2 {
                        return Err("write_file() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::String(path), GucciValue::String(content)) => {
                            std::fs::write(path, content)
                                .map(|_| GucciValue::Boolean(true))
                                .map_err(|e| format!("Failed to write file: {}", e))
                        }
                        _ => Err("write_file() requires string path and content".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "append_file".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "append_file".to_string(),
                func: |_interp, args| {
                    if args.len() != 2 {
                        return Err("append_file() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::String(path), GucciValue::String(content)) => {
                            use std::fs::OpenOptions;
                            use std::io::Write;
                            let mut file = OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(path)
                                .map_err(|e| format!("Failed to open file: {}", e))?;
                            file.write_all(content.as_bytes())
                                .map(|_| GucciValue::Boolean(true))
                                .map_err(|e| format!("Failed to append to file: {}", e))
                        }
                        _ => Err("append_file() requires string path and content".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "file_exists".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "file_exists".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("file_exists() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(path) => {
                            Ok(GucciValue::Boolean(std::path::Path::new(path).exists()))
                        }
                        _ => Err("file_exists() requires a string path".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "delete_file".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "delete_file".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("delete_file() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(path) => std::fs::remove_file(path)
                            .map(|_| GucciValue::Boolean(true))
                            .map_err(|e| format!("Failed to delete file: {}", e)),
                        _ => Err("delete_file() requires a string path".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "list_dir".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "list_dir".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("list_dir() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(path) => {
                            let entries: Result<Vec<GucciValue>, _> = std::fs::read_dir(path)
                                .map_err(|e| format!("Failed to read directory: {}", e))?
                                .map(|entry| {
                                    entry
                                        .map(|e| {
                                            GucciValue::String(
                                                e.file_name().to_string_lossy().to_string(),
                                            )
                                        })
                                        .map_err(|e| format!("Failed to read entry: {}", e))
                                })
                                .collect();
                            entries.map(|v| GucciValue::Array(Rc::new(RefCell::new(v))))
                        }
                        _ => Err("list_dir() requires a string path".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "make_dir".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "make_dir".to_string(),
                func: |_, args| {
                    if args.is_empty() {
                        return Err("make_dir() requires 1 argument".to_string());
                    }
                    match &args[0] {
                        GucciValue::String(path) => std::fs::create_dir_all(path)
                            .map(|_| GucciValue::Boolean(true))
                            .map_err(|e| format!("Failed to create directory: {}", e)),
                        _ => Err("make_dir() requires a string path".to_string()),
                    }
                },
            }),
        );

        // String helper functions
        self.global_env.borrow_mut().define(
            "endsWith".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "endsWith".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("endsWith() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::String(s), GucciValue::String(suffix)) => {
                            Ok(GucciValue::Boolean(s.ends_with(suffix)))
                        }
                        _ => Err("endsWith() requires strings".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "startsWith".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "startsWith".to_string(),
                func: |_, args| {
                    if args.len() != 2 {
                        return Err("startsWith() requires 2 arguments".to_string());
                    }
                    match (&args[0], &args[1]) {
                        (GucciValue::String(s), GucciValue::String(prefix)) => {
                            Ok(GucciValue::Boolean(s.starts_with(prefix)))
                        }
                        _ => Err("startsWith() requires strings".to_string()),
                    }
                },
            }),
        );

        self.global_env.borrow_mut().define(
            "replace".to_string(),
            GucciValue::Builtin(GucciBuiltin {
                name: "replace".to_string(),
                func: |_, args| {
                    if args.len() != 3 {
                        return Err("replace() requires 3 arguments".to_string());
                    }
                    match (&args[0], &args[1], &args[2]) {
                        (
                            GucciValue::String(s),
                            GucciValue::String(search),
                            GucciValue::String(replacement),
                        ) => Ok(GucciValue::String(s.replace(search, replacement))),
                        _ => Err("replace() requires strings".to_string()),
                    }
                },
            }),
        );

        // Trig / math functions
        macro_rules! register_math_fn {
            ($name:expr, $f:path) => {
                self.global_env.borrow_mut().define(
                    $name.to_string(),
                    GucciValue::Builtin(GucciBuiltin {
                        name: $name.to_string(),
                        func: |_, args| {
                            if args.is_empty() { return Err(concat!($name, "() requires 1 argument").to_string()); }
                            match &args[0] {
                                GucciValue::Number(n) => Ok(GucciValue::Number($f(*n))),
                                _ => Err(concat!($name, "() requires a number").to_string()),
                            }
                        },
                    }),
                );
            };
        }
        register_math_fn!("sin", f64::sin);
        register_math_fn!("cos", f64::cos);
        register_math_fn!("tan", f64::tan);
        register_math_fn!("asin", f64::asin);
        register_math_fn!("acos", f64::acos);
        register_math_fn!("atan", f64::atan);
        register_math_fn!("log", f64::ln);
        register_math_fn!("log2", f64::log2);
        register_math_fn!("log10", f64::log10);
        register_math_fn!("exp", f64::exp);

        // Math constants
        self.global_env.borrow_mut().define("PI".to_string(), GucciValue::Number(std::f64::consts::PI));
        self.global_env.borrow_mut().define("E".to_string(), GucciValue::Number(std::f64::consts::E));
        self.global_env.borrow_mut().define("INF".to_string(), GucciValue::Number(f64::INFINITY));
        self.global_env.borrow_mut().define("NAN".to_string(), GucciValue::Number(f64::NAN));

        // Sort
        self.global_env.borrow_mut().define("sort".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "sort".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("sort() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Array(arr) => {
                        let mut sorted = arr.borrow().clone();
                        sorted.sort_by(|a, b| {
                            match (a, b) {
                                (GucciValue::Number(x), GucciValue::Number(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
                                (GucciValue::String(x), GucciValue::String(y)) => x.cmp(y),
                                _ => std::cmp::Ordering::Equal,
                            }
                        });
                        Ok(GucciValue::Array(Rc::new(RefCell::new(sorted))))
                    }
                    _ => Err("sort() requires an array".to_string()),
                }
            },
        }));

        // Reverse
        self.global_env.borrow_mut().define("reverse".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "reverse".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("reverse() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Array(arr) => {
                        let mut reversed = arr.borrow().clone();
                        reversed.reverse();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(reversed))))
                    }
                    GucciValue::String(s) => Ok(GucciValue::String(s.chars().rev().collect())),
                    _ => Err("reverse() requires an array or string".to_string()),
                }
            },
        }));

        // Find
        self.global_env.borrow_mut().define("find".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "find".to_string(),
            func: |interp, args| {
                if args.len() != 2 { return Err("find() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(arr), func) => {
                        for item in arr.borrow().iter() {
                            let result = interp.call_function(func.clone(), vec![item.clone()])?;
                            if interp.is_truthy(&result) { return Ok(item.clone()); }
                        }
                        Ok(GucciValue::Null)
                    }
                    _ => Err("find() requires an array and a function".to_string()),
                }
            },
        }));

        // findIndex
        self.global_env.borrow_mut().define("findIndex".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "findIndex".to_string(),
            func: |interp, args| {
                if args.len() != 2 { return Err("findIndex() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(arr), func) => {
                        for (i, item) in arr.borrow().iter().enumerate() {
                            let result = interp.call_function(func.clone(), vec![item.clone()])?;
                            if interp.is_truthy(&result) { return Ok(GucciValue::Number(i as f64)); }
                        }
                        Ok(GucciValue::Number(-1.0))
                    }
                    _ => Err("findIndex() requires an array and a function".to_string()),
                }
            },
        }));

        // every
        self.global_env.borrow_mut().define("every".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "every".to_string(),
            func: |interp, args| {
                if args.len() != 2 { return Err("every() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(arr), func) => {
                        for item in arr.borrow().iter() {
                            let result = interp.call_function(func.clone(), vec![item.clone()])?;
                            if !interp.is_truthy(&result) { return Ok(GucciValue::Boolean(false)); }
                        }
                        Ok(GucciValue::Boolean(true))
                    }
                    _ => Err("every() requires an array and a function".to_string()),
                }
            },
        }));

        // some
        self.global_env.borrow_mut().define("some".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "some".to_string(),
            func: |interp, args| {
                if args.len() != 2 { return Err("some() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(arr), func) => {
                        for item in arr.borrow().iter() {
                            let result = interp.call_function(func.clone(), vec![item.clone()])?;
                            if interp.is_truthy(&result) { return Ok(GucciValue::Boolean(true)); }
                        }
                        Ok(GucciValue::Boolean(false))
                    }
                    _ => Err("some() requires an array and a function".to_string()),
                }
            },
        }));

        // flat
        self.global_env.borrow_mut().define("flat".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "flat".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("flat() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Array(arr) => {
                        let mut result = Vec::new();
                        for item in arr.borrow().iter() {
                            match item {
                                GucciValue::Array(inner) => result.extend(inner.borrow().clone()),
                                other => result.push(other.clone()),
                            }
                        }
                        Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
                    }
                    _ => Err("flat() requires an array".to_string()),
                }
            },
        }));

        // keys / values / entries
        self.global_env.borrow_mut().define("keys".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "keys".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("keys() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Object(obj) => {
                        let keys: Vec<GucciValue> = obj.borrow().keys().map(|k| GucciValue::String(k.clone())).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(keys))))
                    }
                    GucciValue::Map(m) => {
                        let keys: Vec<GucciValue> = m.borrow().iter().map(|(k, _)| k.clone()).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(keys))))
                    }
                    GucciValue::Struct(s) => {
                        let keys: Vec<GucciValue> = s.fields.keys().filter(|k| !k.starts_with("__")).map(|k| GucciValue::String(k.clone())).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(keys))))
                    }
                    _ => Err("keys() requires an object, map, or struct".to_string()),
                }
            },
        }));

        self.global_env.borrow_mut().define("values".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "values".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("values() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Object(obj) => {
                        let vals: Vec<GucciValue> = obj.borrow().values().cloned().collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(vals))))
                    }
                    GucciValue::Map(m) => {
                        let vals: Vec<GucciValue> = m.borrow().iter().map(|(_, v)| v.clone()).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(vals))))
                    }
                    _ => Err("values() requires an object or map".to_string()),
                }
            },
        }));

        self.global_env.borrow_mut().define("entries".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "entries".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("entries() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Object(obj) => {
                        let entries: Vec<GucciValue> = obj.borrow().iter()
                            .map(|(k, v)| GucciValue::Tuple(vec![GucciValue::String(k.clone()), v.clone()])).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(entries))))
                    }
                    GucciValue::Map(m) => {
                        let entries: Vec<GucciValue> = m.borrow().iter()
                            .map(|(k, v)| GucciValue::Tuple(vec![k.clone(), v.clone()])).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(entries))))
                    }
                    _ => Err("entries() requires an object or map".to_string()),
                }
            },
        }));

        // hasKey
        self.global_env.borrow_mut().define("hasKey".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "hasKey".to_string(),
            func: |_, args| {
                if args.len() != 2 { return Err("hasKey() requires 2 arguments".to_string()); }
                let key = match &args[1] { GucciValue::String(s) => s.clone(), _ => return Err("hasKey() key must be a string".to_string()) };
                match &args[0] {
                    GucciValue::Object(obj) => Ok(GucciValue::Boolean(obj.borrow().contains_key(&key))),
                    GucciValue::Struct(s) => Ok(GucciValue::Boolean(s.fields.contains_key(&key))),
                    _ => Err("hasKey() requires an object or struct".to_string()),
                }
            },
        }));

        // random / randint
        self.global_env.borrow_mut().define("random".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "random".to_string(),
            func: |_, _| {
                use std::time::{SystemTime, UNIX_EPOCH};
                let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
                let val = ((seed as f64) / (u32::MAX as f64)).fract().abs();
                Ok(GucciValue::Number(val))
            },
        }));

        self.global_env.borrow_mut().define("randint".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "randint".to_string(),
            func: |_, args| {
                if args.len() != 2 { return Err("randint() requires 2 arguments: min, max".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Number(min), GucciValue::Number(max)) => {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
                        let range = (*max as i64 - *min as i64 + 1) as u32;
                        let val = *min as i64 + (seed % range) as i64;
                        Ok(GucciValue::Number(val as f64))
                    }
                    _ => Err("randint() requires numbers".to_string()),
                }
            },
        }));

        // repeat / padStart / padEnd
        self.global_env.borrow_mut().define("repeat".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "repeat".to_string(),
            func: |_, args| {
                if args.len() != 2 { return Err("repeat() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::String(s), GucciValue::Number(n)) => Ok(GucciValue::String(s.repeat(*n as usize))),
                    _ => Err("repeat() requires a string and a number".to_string()),
                }
            },
        }));

        self.global_env.borrow_mut().define("padStart".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "padStart".to_string(),
            func: |_, args| {
                if args.len() < 2 { return Err("padStart() requires at least 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::String(s), GucciValue::Number(n)) => {
                        let pad_char = if args.len() > 2 { match &args[2] { GucciValue::String(c) => c.chars().next().unwrap_or(' '), _ => ' ' } } else { ' ' };
                        let target_len = *n as usize;
                        if s.len() >= target_len { Ok(GucciValue::String(s.clone())) }
                        else { Ok(GucciValue::String(format!("{}{}", std::iter::repeat(pad_char).take(target_len - s.len()).collect::<String>(), s))) }
                    }
                    _ => Err("padStart() requires a string and a number".to_string()),
                }
            },
        }));

        self.global_env.borrow_mut().define("padEnd".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "padEnd".to_string(),
            func: |_, args| {
                if args.len() < 2 { return Err("padEnd() requires at least 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::String(s), GucciValue::Number(n)) => {
                        let pad_char = if args.len() > 2 { match &args[2] { GucciValue::String(c) => c.chars().next().unwrap_or(' '), _ => ' ' } } else { ' ' };
                        let target_len = *n as usize;
                        if s.len() >= target_len { Ok(GucciValue::String(s.clone())) }
                        else { Ok(GucciValue::String(format!("{}{}", s, std::iter::repeat(pad_char).take(target_len - s.len()).collect::<String>()))) }
                    }
                    _ => Err("padEnd() requires a string and a number".to_string()),
                }
            },
        }));

        // assert
        self.global_env.borrow_mut().define("assert".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "assert".to_string(),
            func: |interp, args| {
                if args.is_empty() { return Err("assert() requires at least 1 argument".to_string()); }
                if !interp.is_truthy(&args[0]) {
                    let msg = if args.len() > 1 { interp.stringify(&args[1]) } else { "Assertion failed".to_string() };
                    Err(msg)
                } else {
                    Ok(GucciValue::Boolean(true))
                }
            },
        }));

        // forEach
        self.global_env.borrow_mut().define("forEach".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "forEach".to_string(),
            func: |interp, args| {
                if args.len() != 2 { return Err("forEach() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(arr), func) => {
                        for item in arr.borrow().iter() {
                            interp.call_function(func.clone(), vec![item.clone()])?;
                        }
                        Ok(GucciValue::Null)
                    }
                    _ => Err("forEach() requires an array and a function".to_string()),
                }
            },
        }));

        // enumerate
        self.global_env.borrow_mut().define("enumerate".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "enumerate".to_string(),
            func: |_, args| {
                if args.is_empty() { return Err("enumerate() requires 1 argument".to_string()); }
                match &args[0] {
                    GucciValue::Array(arr) => {
                        let result: Vec<GucciValue> = arr.borrow().iter().enumerate()
                            .map(|(i, v)| GucciValue::Tuple(vec![GucciValue::Number(i as f64), v.clone()])).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
                    }
                    _ => Err("enumerate() requires an array".to_string()),
                }
            },
        }));

        // zip
        self.global_env.borrow_mut().define("zip".to_string(), GucciValue::Builtin(GucciBuiltin {
            name: "zip".to_string(),
            func: |_, args| {
                if args.len() != 2 { return Err("zip() requires 2 arguments".to_string()); }
                match (&args[0], &args[1]) {
                    (GucciValue::Array(a), GucciValue::Array(b)) => {
                        let a = a.borrow(); let b = b.borrow();
                        let result: Vec<GucciValue> = a.iter().zip(b.iter())
                            .map(|(x, y)| GucciValue::Tuple(vec![x.clone(), y.clone()])).collect();
                        Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
                    }
                    _ => Err("zip() requires two arrays".to_string()),
                }
            },
        }));
    }

    pub fn execute(&mut self, program: &Program) -> Result<GucciValue, String> {
        let mut result = GucciValue::Null;

        for stmt in &program.body {
            match self.execute_statement(stmt, Rc::clone(&self.global_env)) {
                Ok(val) => result = val,
                Err(ControlFlow::Return(val)) => return Ok(val),
                Err(ControlFlow::Break) => return Err("Break outside of loop".to_string()),
                Err(ControlFlow::Continue) => return Err("Continue outside of loop".to_string()),
            }
        }

        Ok(result)
    }

    fn execute_statement(
        &mut self,
        stmt: &Statement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        match stmt {
            Statement::VariableDeclaration(decl) => {
                let value = self.evaluate_expression(&decl.value, Rc::clone(&env))?;
                if env.borrow().has(&decl.name) {
                    env.borrow_mut()
                        .set(&decl.name, value.clone())
                        .map_err(|e| ControlFlow::Return(GucciValue::String(e)))?;
                } else {
                    env.borrow_mut().define(decl.name.clone(), value.clone());
                }
                Ok(value)
            }
            Statement::FunctionDeclaration(decl) => {
                let func = GucciValue::Function(GucciFunction {
                    name: decl.name.clone(),
                    params: decl.params.clone(),
                    body: decl.body.clone(),
                    closure: Rc::clone(&env),
                });
                env.borrow_mut().define(decl.name.clone(), func);
                Ok(GucciValue::Null)
            }
            Statement::StructDeclaration(decl) => {
                self.struct_defs.insert(decl.name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::MethodDeclaration(decl) => {
                let methods = self.method_defs.entry(decl.struct_name.clone()).or_default();
                methods.insert(decl.method_name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::IfStatement(stmt) => self.execute_if_statement(stmt, env),
            Statement::ForStatement(stmt) => self.execute_for_statement(stmt, env),
            Statement::WhileStatement(stmt) => self.execute_while_statement(stmt, env),
            Statement::DoWhileStatement(stmt) => self.execute_do_while_statement(stmt, env),
            Statement::LoopStatement(stmt) => self.execute_loop_statement(stmt, env),
            Statement::SwitchStatement(stmt) => self.execute_switch_statement(stmt, env),
            Statement::TryStatement(stmt) => self.execute_try_statement(stmt, env),
            Statement::ThrowStatement(stmt) => self.execute_throw_statement(stmt, env),
            Statement::MatchStatement(stmt) => self.execute_match_statement(stmt, env),
            Statement::ClassDeclaration(decl) => self.execute_class_declaration(decl, env),
            Statement::EnumDeclaration(decl) => self.execute_enum_declaration(decl, env),
            Statement::ReturnStatement(stmt) => {
                let value = if let Some(expr) = &stmt.value {
                    self.evaluate_expression(expr, env)?
                } else {
                    GucciValue::Null
                };
                Err(ControlFlow::Return(value))
            }
            Statement::BreakStatement(_) => Err(ControlFlow::Break),
            Statement::ContinueStatement(_) => Err(ControlFlow::Continue),
            Statement::ExpressionStatement(stmt) => self.evaluate_expression(&stmt.expression, env),
            Statement::ImportStatement(_) => Ok(GucciValue::Null),
            Statement::PackageStatement(_) => Ok(GucciValue::Null),
            Statement::FuseStatement(_) => Ok(GucciValue::Null),
            // New statement types
            Statement::InterfaceDeclaration(decl) => {
                self.interface_defs.insert(decl.name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::TraitDeclaration(decl) => {
                self.trait_defs.insert(decl.name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::MixinDeclaration(decl) => {
                self.mixin_defs.insert(decl.name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::AbstractClassDeclaration(decl) => {
                // Store as a regular class def for now
                let mut methods: HashMap<String, GucciFunction> = HashMap::new();
                for method in &decl.methods {
                    methods.insert(method.name.clone(), GucciFunction {
                        name: method.name.clone(),
                        params: method.params.clone(),
                        body: method.body.clone(),
                        closure: Rc::clone(&self.global_env),
                    });
                }
                self.class_defs.insert(decl.name.clone(), GucciClassDef {
                    name: decl.name.clone(),
                    parent: decl.parent.clone(),
                    fields: decl.fields.clone(),
                    methods,
                });
                Ok(GucciValue::Null)
            }
            Statement::DestructuringDeclaration(decl) => {
                let value = self.evaluate_expression(&decl.value, Rc::clone(&env))?;
                match &decl.pattern {
                    DestructurePattern::Array(names) => {
                        let items = self.get_iterable_items(&value)?;
                        for (i, name) in names.iter().enumerate() {
                            let val = items.get(i).cloned().unwrap_or(GucciValue::Null);
                            env.borrow_mut().define(name.clone(), val);
                        }
                    }
                    DestructurePattern::Object(fields) => {
                        match &value {
                            GucciValue::Object(obj) => {
                                let obj = obj.borrow();
                                for field in fields {
                                    let val = obj.get(&field.key).cloned().unwrap_or(GucciValue::Null);
                                    let name = field.alias.as_ref().unwrap_or(&field.key);
                                    env.borrow_mut().define(name.clone(), val);
                                }
                            }
                            GucciValue::Struct(s) => {
                                for field in fields {
                                    let val = s.fields.get(&field.key).cloned().unwrap_or(GucciValue::Null);
                                    let name = field.alias.as_ref().unwrap_or(&field.key);
                                    env.borrow_mut().define(name.clone(), val);
                                }
                            }
                            GucciValue::Class(c) => {
                                for field in fields {
                                    let val = c.fields.get(&field.key).cloned().unwrap_or(GucciValue::Null);
                                    let name = field.alias.as_ref().unwrap_or(&field.key);
                                    env.borrow_mut().define(name.clone(), val);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Ok(GucciValue::Null)
            }
            Statement::DecoratorStatement(decl) => {
                // Evaluate the target, then apply decorator
                let target_result = self.execute_statement(&decl.target, Rc::clone(&env))?;
                // Try to call decorator function on the result
                if let Ok(decorator_fn) = env.borrow().get(&decl.name) {
                    let mut args = vec![target_result];
                    for arg_expr in &decl.arguments {
                        args.push(self.evaluate_expression(arg_expr, Rc::clone(&env))?);
                    }
                    match self.call_function(decorator_fn, args) {
                        Ok(val) => Ok(val),
                        Err(_) => Ok(GucciValue::Null),
                    }
                } else {
                    Ok(GucciValue::Null)
                }
            }
            Statement::DeferStatement(decl) => {
                self.defer_stack.push(*decl.body.clone());
                Ok(GucciValue::Null)
            }
            Statement::SpawnStatement(decl) => {
                // Evaluate the expression (no real concurrency, just execute it)
                self.evaluate_expression(&decl.expression, env)
            }
            Statement::ChannelDeclaration(decl) => {
                let channel = GucciValue::Channel(GucciChannel {
                    name: decl.name.clone(),
                    buffer: Rc::new(RefCell::new(Vec::new())),
                });
                env.borrow_mut().define(decl.name.clone(), channel);
                Ok(GucciValue::Null)
            }
            Statement::SelectStatement(stmt) => {
                // Simple select: try each case
                for case in &stmt.cases {
                    if let Ok(ch_val) = env.borrow().get(&case.channel) {
                        if let GucciValue::Channel(ch) = &ch_val {
                            if !case.is_send && !ch.buffer.borrow().is_empty() {
                                let val = ch.buffer.borrow_mut().remove(0);
                                let case_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
                                if let Some(var) = &case.variable {
                                    case_env.borrow_mut().define(var.clone(), val);
                                }
                                return self.execute_block(&case.body, case_env);
                            }
                        }
                    }
                }
                if let Some(default) = &stmt.default {
                    return self.execute_block(default, env);
                }
                Ok(GucciValue::Null)
            }
            Statement::YieldStatement(stmt) => {
                let value = if let Some(expr) = &stmt.value {
                    self.evaluate_expression(expr, env)?
                } else {
                    GucciValue::Null
                };
                // Yield acts like return for now
                Err(ControlFlow::Return(value))
            }
            Statement::MacroDeclaration(decl) => {
                self.macro_defs.insert(decl.name.clone(), decl.clone());
                Ok(GucciValue::Null)
            }
            Statement::AssertStatement(stmt) => {
                let condition = self.evaluate_expression(&stmt.condition, Rc::clone(&env))?;
                if !self.is_truthy(&condition) {
                    let msg = if let Some(msg_expr) = &stmt.message {
                        let msg_val = self.evaluate_expression(msg_expr, env)?;
                        self.stringify(&msg_val)
                    } else {
                        "Assertion failed".to_string()
                    };
                    Err(ControlFlow::Return(GucciValue::String(msg)))
                } else {
                    Ok(GucciValue::Boolean(true))
                }
            }
        }
    }

    fn execute_if_statement(
        &mut self,
        stmt: &IfStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let condition = self.evaluate_expression(&stmt.condition, Rc::clone(&env))?;

        if self.is_truthy(&condition) {
            self.execute_block(&stmt.consequent, Rc::clone(&env))
        } else if let Some(alternate) = &stmt.alternate {
            match alternate.as_ref() {
                Alternate::Block(stmts) => self.execute_block(stmts, env),
                Alternate::IfStatement(else_if) => self.execute_if_statement(else_if, env),
            }
        } else {
            Ok(GucciValue::Null)
        }
    }

    fn execute_for_statement(
        &mut self,
        stmt: &ForStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let iterable = self.evaluate_expression(&stmt.iterable, Rc::clone(&env))?;
        let mut result = GucciValue::Null;

        let items = self.get_iterable_items(&iterable)?;

        for item in items {
            let loop_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
            loop_env
                .borrow_mut()
                .define(stmt.variable.clone(), item.clone());

            match self.execute_block(&stmt.body, loop_env) {
                Ok(val) => result = val,
                Err(ControlFlow::Break) => break,
                Err(ControlFlow::Continue) => continue,
                Err(e) => return Err(e),
            }
        }

        Ok(result)
    }

    fn execute_loop_statement(
        &mut self,
        stmt: &LoopStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut result = GucciValue::Null;

        loop {
            let loop_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
            match self.execute_block(&stmt.body, loop_env) {
                Ok(val) => result = val,
                Err(ControlFlow::Break) => break,
                Err(ControlFlow::Continue) => continue,
                Err(e) => return Err(e),
            }
        }

        Ok(result)
    }

    fn execute_while_statement(
        &mut self,
        stmt: &WhileStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut result = GucciValue::Null;

        loop {
            let condition = self.evaluate_expression(&stmt.condition, Rc::clone(&env))?;
            if !self.is_truthy(&condition) {
                break;
            }

            let loop_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
            match self.execute_block(&stmt.body, loop_env) {
                Ok(val) => result = val,
                Err(ControlFlow::Break) => break,
                Err(ControlFlow::Continue) => continue,
                Err(e) => return Err(e),
            }
        }

        Ok(result)
    }

    fn execute_do_while_statement(
        &mut self,
        stmt: &DoWhileStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut result = GucciValue::Null;

        loop {
            let loop_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
            match self.execute_block(&stmt.body, loop_env) {
                Ok(val) => result = val,
                Err(ControlFlow::Break) => break,
                Err(ControlFlow::Continue) => {}
                Err(e) => return Err(e),
            }

            let condition = self.evaluate_expression(&stmt.condition, Rc::clone(&env))?;
            if !self.is_truthy(&condition) {
                break;
            }
        }

        Ok(result)
    }

    fn execute_switch_statement(
        &mut self,
        stmt: &SwitchStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let value = self.evaluate_expression(&stmt.value, Rc::clone(&env))?;

        for case in &stmt.cases {
            let case_value = self.evaluate_expression(&case.value, Rc::clone(&env))?;
            if self.values_equal(&value, &case_value) {
                return self.execute_block(&case.body, Rc::clone(&env));
            }
        }

        if let Some(default) = &stmt.default {
            return self.execute_block(default, env);
        }

        Ok(GucciValue::Null)
    }

    fn execute_try_statement(
        &mut self,
        stmt: &TryStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let try_result = self.execute_block(&stmt.try_block, Rc::clone(&env));

        let result = match try_result {
            Ok(val) => Ok(val),
            Err(ControlFlow::Return(thrown_value)) => {
                if let Some(catch_block) = &stmt.catch_block {
                    let catch_env =
                        Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
                    if let Some(param) = &stmt.catch_param {
                        catch_env.borrow_mut().define(param.clone(), thrown_value);
                    }
                    self.execute_block(catch_block, catch_env)
                } else {
                    Ok(GucciValue::Null)
                }
            }
            Err(e) => Err(e),
        };

        if let Some(finally_block) = &stmt.finally_block {
            self.execute_block(finally_block, env)?;
        }

        result
    }

    fn execute_throw_statement(
        &mut self,
        stmt: &ThrowStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let value = self.evaluate_expression(&stmt.value, env)?;
        Err(ControlFlow::Return(value))
    }

    fn execute_class_declaration(
        &mut self,
        decl: &ClassDeclaration,
        _env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut methods: HashMap<String, GucciFunction> = HashMap::new();

        for method in &decl.methods {
            methods.insert(method.name.clone(), GucciFunction {
                name: method.name.clone(),
                params: method.params.clone(),
                body: method.body.clone(),
                closure: Rc::clone(&self.global_env),
            });
        }
        for method in &decl.static_methods {
            methods.insert(format!("static:{}", method.name), GucciFunction {
                name: method.name.clone(),
                params: method.params.clone(),
                body: method.body.clone(),
                closure: Rc::clone(&self.global_env),
            });
        }
        if let Some(ctor) = &decl.constructor {
            methods.insert("init".to_string(), GucciFunction {
                name: "init".to_string(),
                params: ctor.params.clone(),
                body: ctor.body.clone(),
                closure: Rc::clone(&self.global_env),
            });
        }

        // Merge mixin methods
        for mixin_name in &decl.mixins {
            if let Some(mixin) = self.mixin_defs.get(mixin_name).cloned() {
                for method in &mixin.methods {
                    methods.entry(method.name.clone()).or_insert_with(|| GucciFunction {
                        name: method.name.clone(),
                        params: method.params.clone(),
                        body: method.body.clone(),
                        closure: Rc::clone(&self.global_env),
                    });
                }
            }
        }

        self.class_defs.insert(decl.name.clone(), GucciClassDef {
            name: decl.name.clone(),
            parent: decl.parent.clone(),
            fields: decl.fields.clone(),
            methods,
        });

        Ok(GucciValue::Null)
    }

    fn execute_enum_declaration(
        &mut self,
        decl: &EnumDeclaration,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut variants: HashMap<String, Vec<String>> = HashMap::new();

        for variant in &decl.variants {
            variants.insert(variant.name.clone(), variant.fields.clone());
        }

        self.enum_defs.insert(
            decl.name.clone(),
            GucciEnumDef {
                name: decl.name.clone(),
                variants: variants.clone(),
            },
        );

        // Create a struct-like object for accessing enum variants
        let mut enum_fields: HashMap<String, GucciValue> = HashMap::new();
        for variant in &decl.variants {
            if variant.fields.is_empty() {
                // Unit variant
                enum_fields.insert(
                    variant.name.clone(),
                    GucciValue::EnumVariant(GucciEnumVariant {
                        enum_name: decl.name.clone(),
                        variant_name: variant.name.clone(),
                        fields: HashMap::new(),
                    }),
                );
            } else {
                // Variant with fields - create a constructor function
                let variant_name = variant.name.clone();
                let enum_name = decl.name.clone();
                let field_names = variant.fields.clone();

                // Store variant constructor info
                enum_fields.insert(
                    variant.name.clone(),
                    GucciValue::Struct(GucciStruct {
                        type_name: format!("{}::{}", decl.name, variant.name),
                        fields: {
                            let mut f = HashMap::new();
                            f.insert("__enum_name__".to_string(), GucciValue::String(enum_name));
                            f.insert(
                                "__variant_name__".to_string(),
                                GucciValue::String(variant_name),
                            );
                            f.insert(
                                "__field_names__".to_string(),
                                GucciValue::Array(Rc::new(RefCell::new(
                                    field_names
                                        .iter()
                                        .map(|s| GucciValue::String(s.clone()))
                                        .collect(),
                                ))),
                            );
                            f
                        },
                    }),
                );
            }
        }

        env.borrow_mut().define(
            decl.name.clone(),
            GucciValue::Struct(GucciStruct {
                type_name: decl.name.clone(),
                fields: enum_fields,
            }),
        );

        Ok(GucciValue::Null)
    }

    fn execute_match_statement(
        &mut self,
        stmt: &MatchStatement,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let value = self.evaluate_expression(&stmt.value, Rc::clone(&env))?;

        for case in &stmt.cases {
            let matched = match &case.pattern {
                MatchPattern::Wildcard => true,
                MatchPattern::Expression(pat_expr) => {
                    let pattern = self.evaluate_expression(pat_expr, Rc::clone(&env))?;
                    self.values_equal(&value, &pattern)
                }
                MatchPattern::Destructure(_names) => {
                    // For destructuring patterns, always match and bind
                    true
                }
            };

            if matched {
                // Check guard
                if let Some(guard) = &case.guard {
                    let guard_val = self.evaluate_expression(guard, Rc::clone(&env))?;
                    if !self.is_truthy(&guard_val) {
                        continue;
                    }
                }

                // Bind destructured names if needed
                if let MatchPattern::Destructure(names) = &case.pattern {
                    let items = self.get_iterable_items(&value).unwrap_or_default();
                    for (i, name) in names.iter().enumerate() {
                        let val = items.get(i).cloned().unwrap_or(GucciValue::Null);
                        env.borrow_mut().define(name.clone(), val);
                    }
                }

                return match &case.body {
                    MatchCaseBody::Expression(expr) => self.evaluate_expression(expr, Rc::clone(&env)),
                    MatchCaseBody::Block(stmts) => self.execute_block(stmts, Rc::clone(&env)),
                };
            }
        }

        Ok(GucciValue::Null)
    }

    fn execute_block(
        &mut self,
        stmts: &[Statement],
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let mut result = GucciValue::Null;

        for stmt in stmts {
            result = self.execute_statement(stmt, Rc::clone(&env))?;
        }

        Ok(result)
    }

    fn evaluate_expression(
        &mut self,
        expr: &Expression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        match expr {
            Expression::NumberLiteral(lit) => Ok(GucciValue::Number(lit.value)),
            Expression::StringLiteral(lit) => {
                Ok(GucciValue::String(self.interpolate_string(&lit.value, Rc::clone(&env))?))
            }
            Expression::BooleanLiteral(lit) => Ok(GucciValue::Boolean(lit.value)),
            Expression::NullLiteral(_) => Ok(GucciValue::Null),
            Expression::ArrayLiteral(lit) => {
                let elements: Result<Vec<GucciValue>, ControlFlow> = lit.elements.iter()
                    .map(|e| self.evaluate_expression(e, Rc::clone(&env))).collect();
                Ok(GucciValue::Array(Rc::new(RefCell::new(elements?))))
            }
            Expression::ObjectLiteral(lit) => {
                let mut map = HashMap::new();
                for prop in &lit.properties {
                    let val = self.evaluate_expression(&prop.value, Rc::clone(&env))?;
                    map.insert(prop.key.clone(), val);
                }
                Ok(GucciValue::Object(Rc::new(RefCell::new(map))))
            }
            Expression::Identifier(id) => env.borrow().get(&id.name)
                .map_err(|e| ControlFlow::Return(GucciValue::String(e))),
            Expression::BinaryExpression(expr) => self.evaluate_binary_expression(expr, env),
            Expression::UnaryExpression(expr) => self.evaluate_unary_expression(expr, env),
            Expression::PostfixExpression(expr) => self.evaluate_postfix_expression(expr, env),
            Expression::CallExpression(expr) => self.evaluate_call_expression(expr, env),
            Expression::MemberExpression(expr) => self.evaluate_member_expression(expr, env),
            Expression::IndexExpression(expr) => self.evaluate_index_expression(expr, env),
            Expression::AssignmentExpression(expr) => {
                let value = self.evaluate_expression(&expr.value, Rc::clone(&env))?;
                self.assign_to_target(&expr.target, value.clone(), Rc::clone(&env))?;
                Ok(value)
            }
            Expression::CompoundAssignmentExpression(expr) => {
                let current = self.evaluate_expression_from_target(&expr.target, Rc::clone(&env))?;
                let rhs = self.evaluate_expression(&expr.value, Rc::clone(&env))?;
                let new_value = match expr.operator.as_str() {
                    "+=" => self.add_values(&current, &rhs)?,
                    "-=" => self.subtract_values(&current, &rhs)?,
                    "*=" => self.multiply_values(&current, &rhs)?,
                    "/=" => self.divide_values(&current, &rhs)?,
                    "%=" => self.modulo_values(&current, &rhs)?,
                    "**=" => self.power_values(&current, &rhs)?,
                    _ => return Err(ControlFlow::Return(GucciValue::String(format!("Unknown operator: {}", expr.operator)))),
                };
                self.assign_to_target(&expr.target, new_value.clone(), Rc::clone(&env))?;
                Ok(new_value)
            }
            Expression::RangeExpression(expr) => {
                let start = self.evaluate_expression(&expr.start, Rc::clone(&env))?;
                let end = self.evaluate_expression(&expr.end, env)?;
                match (start, end) {
                    (GucciValue::Number(s), GucciValue::Number(e)) => Ok(GucciValue::Range(GucciRange { start: s as i64, end: e as i64 })),
                    _ => Err(ControlFlow::Return(GucciValue::String("Range requires numbers".to_string()))),
                }
            }
            Expression::StructInstantiation(inst) => {
                let mut fields = HashMap::new();
                for field in &inst.fields {
                    let value = self.evaluate_expression(&field.value, Rc::clone(&env))?;
                    fields.insert(field.name.clone(), value);
                }
                Ok(GucciValue::Struct(GucciStruct { type_name: inst.struct_name.clone(), fields }))
            }
            Expression::LambdaExpression(lambda) => {
                Ok(GucciValue::Function(GucciFunction {
                    name: "<lambda>".to_string(),
                    params: lambda.params.clone(),
                    body: lambda.body.clone(),
                    closure: Rc::clone(&env),
                }))
            }
            Expression::TernaryExpression(expr) => {
                let condition = self.evaluate_expression(&expr.condition, Rc::clone(&env))?;
                if self.is_truthy(&condition) {
                    self.evaluate_expression(&expr.consequent, env)
                } else {
                    self.evaluate_expression(&expr.alternate, env)
                }
            }
            Expression::NullCoalescing(expr) => {
                let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
                if matches!(left, GucciValue::Null) { self.evaluate_expression(&expr.right, env) }
                else { Ok(left) }
            }
            Expression::TypeofExpression(expr) => {
                let value = self.evaluate_expression(&expr.operand, env)?;
                let type_name = match value {
                    GucciValue::Number(_) => "number", GucciValue::String(_) => "string",
                    GucciValue::Boolean(_) => "boolean", GucciValue::Null => "null",
                    GucciValue::Array(_) => "array", GucciValue::Struct(_) => "struct",
                    GucciValue::Class(_) => "object", GucciValue::Function(_) => "function",
                    GucciValue::Builtin(_) => "function", GucciValue::Range(_) => "range",
                    GucciValue::EnumVariant(_) => "enum", GucciValue::Tuple(_) => "tuple",
                    GucciValue::Set(_) => "set", GucciValue::Map(_) => "map",
                    GucciValue::Object(_) => "object", GucciValue::Channel(_) => "channel",
                };
                Ok(GucciValue::String(type_name.to_string()))
            }
            Expression::InstanceofExpression(expr) => {
                let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
                let result = match &left {
                    GucciValue::Class(instance) => {
                        let mut current_class = Some(instance.class_name.clone());
                        let mut is_instance = false;
                        while let Some(class_name) = current_class {
                            if class_name == expr.right { is_instance = true; break; }
                            current_class = self.class_defs.get(&class_name).and_then(|c| c.parent.clone());
                        }
                        is_instance
                    }
                    GucciValue::Struct(s) => s.type_name == expr.right,
                    GucciValue::EnumVariant(v) => v.enum_name == expr.right,
                    _ => false,
                };
                Ok(GucciValue::Boolean(result))
            }
            Expression::Wildcard(_) => Ok(GucciValue::Null),
            // New expression types
            Expression::PipeExpression(expr) => {
                let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
                let right = self.evaluate_expression(&expr.right, Rc::clone(&env))?;
                self.call_function(right, vec![left])
                    .map_err(|e| ControlFlow::Return(GucciValue::String(e)))
            }
            Expression::SpreadExpression(expr) => {
                self.evaluate_expression(&expr.expression, env)
            }
            Expression::TupleLiteral(lit) => {
                let elements: Result<Vec<GucciValue>, ControlFlow> = lit.elements.iter()
                    .map(|e| self.evaluate_expression(e, Rc::clone(&env))).collect();
                Ok(GucciValue::Tuple(elements?))
            }
            Expression::SetLiteral(lit) => {
                let elements: Result<Vec<GucciValue>, ControlFlow> = lit.elements.iter()
                    .map(|e| self.evaluate_expression(e, Rc::clone(&env))).collect();
                Ok(GucciValue::Set(Rc::new(RefCell::new(elements?))))
            }
            Expression::MapLiteral(lit) => {
                let mut entries = Vec::new();
                for entry in &lit.entries {
                    let key = self.evaluate_expression(&entry.key, Rc::clone(&env))?;
                    let value = self.evaluate_expression(&entry.value, Rc::clone(&env))?;
                    entries.push((key, value));
                }
                Ok(GucciValue::Map(Rc::new(RefCell::new(entries))))
            }
            Expression::ListComprehension(comp) => {
                let iterable = self.evaluate_expression(&comp.iterable, Rc::clone(&env))?;
                let items = self.get_iterable_items(&iterable)?;
                let mut result = Vec::new();
                for item in items {
                    let comp_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&env))));
                    comp_env.borrow_mut().define(comp.variable.clone(), item);
                    if let Some(cond) = &comp.condition {
                        let cond_val = self.evaluate_expression(cond, Rc::clone(&comp_env))?;
                        if !self.is_truthy(&cond_val) { continue; }
                    }
                    result.push(self.evaluate_expression(&comp.expression, comp_env)?);
                }
                Ok(GucciValue::Array(Rc::new(RefCell::new(result))))
            }
            Expression::OptionalChainExpression(expr) => {
                let object = self.evaluate_expression(&expr.object, Rc::clone(&env))?;
                match &object {
                    GucciValue::Null => Ok(GucciValue::Null),
                    GucciValue::Struct(s) => Ok(s.fields.get(&expr.property).cloned().unwrap_or(GucciValue::Null)),
                    GucciValue::Class(c) => Ok(c.fields.get(&expr.property).cloned().unwrap_or(GucciValue::Null)),
                    GucciValue::Object(obj) => Ok(obj.borrow().get(&expr.property).cloned().unwrap_or(GucciValue::Null)),
                    _ => Ok(GucciValue::Null),
                }
            }
            Expression::AwaitExpression(expr) => {
                // No real async, just evaluate
                self.evaluate_expression(&expr.expression, env)
            }
            Expression::IsExpression(expr) => {
                let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
                let result = match expr.type_name.as_str() {
                    "Number" | "number" => matches!(left, GucciValue::Number(_)),
                    "String" | "string" => matches!(left, GucciValue::String(_)),
                    "Boolean" | "boolean" | "bool" => matches!(left, GucciValue::Boolean(_)),
                    "Array" | "array" | "list" => matches!(left, GucciValue::Array(_)),
                    "Null" | "null" | "nil" => matches!(left, GucciValue::Null),
                    "Function" | "function" | "fn" => matches!(left, GucciValue::Function(_) | GucciValue::Builtin(_)),
                    "Tuple" | "tuple" => matches!(left, GucciValue::Tuple(_)),
                    "Set" | "set" => matches!(left, GucciValue::Set(_)),
                    "Map" | "map" => matches!(left, GucciValue::Map(_)),
                    "Object" | "object" => matches!(left, GucciValue::Object(_) | GucciValue::Class(_)),
                    other => match &left {
                        GucciValue::Class(c) => {
                            let mut current = Some(c.class_name.clone());
                            let mut found = false;
                            while let Some(cn) = current {
                                if cn == other { found = true; break; }
                                current = self.class_defs.get(&cn).and_then(|cd| cd.parent.clone());
                            }
                            found
                        }
                        GucciValue::Struct(s) => s.type_name == other,
                        GucciValue::EnumVariant(v) => v.enum_name == other || v.variant_name == other,
                        _ => false,
                    }
                };
                Ok(GucciValue::Boolean(result))
            }
            Expression::MatchExpression(expr) => {
                let value = self.evaluate_expression(&expr.value, Rc::clone(&env))?;
                for case in &expr.cases {
                    let matched = match &case.pattern {
                        MatchPattern::Wildcard => true,
                        MatchPattern::Expression(pat_expr) => {
                            let pattern = self.evaluate_expression(pat_expr, Rc::clone(&env))?;
                            self.values_equal(&value, &pattern)
                        }
                        MatchPattern::Destructure(_) => true,
                    };
                    if matched {
                        if let Some(guard) = &case.guard {
                            let guard_val = self.evaluate_expression(guard, Rc::clone(&env))?;
                            if !self.is_truthy(&guard_val) { continue; }
                        }
                        return match &case.body {
                            MatchCaseBody::Expression(e) => self.evaluate_expression(e, Rc::clone(&env)),
                            MatchCaseBody::Block(stmts) => self.execute_block(stmts, Rc::clone(&env)),
                        };
                    }
                }
                Ok(GucciValue::Null)
            }
            Expression::WhenExpression(expr) => {
                for case in &expr.cases {
                    let cond = self.evaluate_expression(&case.condition, Rc::clone(&env))?;
                    if self.is_truthy(&cond) {
                        return self.evaluate_expression(&case.body, Rc::clone(&env));
                    }
                }
                if let Some(else_body) = &expr.else_body {
                    self.evaluate_expression(else_body, env)
                } else {
                    Ok(GucciValue::Null)
                }
            }
            Expression::NewExpression(expr) => {
                let args: Result<Vec<GucciValue>, ControlFlow> = expr.arguments.iter()
                    .map(|arg| self.evaluate_expression(arg, Rc::clone(&env))).collect();
                let args = args?;
                if let Some(class_def) = self.class_defs.get(&expr.class_name).cloned() {
                    let mut all_fields: Vec<ClassField> = Vec::new();
                    let mut current_class = Some(class_def.clone());
                    while let Some(cls) = current_class {
                        let mut parent_fields = cls.fields.clone();
                        parent_fields.append(&mut all_fields);
                        all_fields = parent_fields;
                        current_class = cls.parent.as_ref().and_then(|p| self.class_defs.get(p).cloned());
                    }
                    let mut fields: HashMap<String, GucciValue> = HashMap::new();
                    for (i, field) in all_fields.iter().enumerate() {
                        fields.insert(field.name.clone(), args.get(i).cloned().unwrap_or(GucciValue::Null));
                    }
                    // Run constructor if exists
                    let instance = GucciValue::Class(GucciClassInstance {
                        class_name: expr.class_name.clone(),
                        fields,
                        parent_class: class_def.parent.clone(),
                    });
                    if let Some(constructor) = class_def.methods.get("init").or(class_def.methods.get("constructor")) {
                        let ctor_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&self.global_env))));
                        ctor_env.borrow_mut().define("self".to_string(), instance.clone());
                        for (i, param) in constructor.params.iter().enumerate() {
                            if param.name != "self" {
                                ctor_env.borrow_mut().define(param.name.clone(), args.get(i).cloned().unwrap_or(GucciValue::Null));
                            }
                        }
                        match &constructor.body {
                            FunctionBody::Expression(e) => { self.evaluate_expression(e, ctor_env)?; }
                            FunctionBody::Block(stmts) => { let _ = self.execute_block(stmts, ctor_env); }
                        }
                    }
                    Ok(instance)
                } else {
                    Err(ControlFlow::Return(GucciValue::String(format!("Unknown class: {}", expr.class_name))))
                }
            }
            Expression::InterpolatedString(expr) => {
                let mut result = String::new();
                for part in &expr.parts {
                    match part {
                        InterpolatedPart::Literal(s) => result.push_str(s),
                        InterpolatedPart::Expression(e) => {
                            let val = self.evaluate_expression(e, Rc::clone(&env))?;
                            result.push_str(&self.stringify(&val));
                        }
                    }
                }
                Ok(GucciValue::String(result))
            }
        }
    }

    fn evaluate_binary_expression(
        &mut self,
        expr: &BinaryExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
        let right = self.evaluate_expression(&expr.right, env)?;

        match expr.operator.as_str() {
            "+" => self.add_values(&left, &right),
            "-" => self.subtract_values(&left, &right),
            "*" => self.multiply_values(&left, &right),
            "/" => self.divide_values(&left, &right),
            "%" => self.modulo_values(&left, &right),
            "**" => self.power_values(&left, &right),
            "==" => Ok(GucciValue::Boolean(self.values_equal(&left, &right))),
            "!=" => Ok(GucciValue::Boolean(!self.values_equal(&left, &right))),
            "<" => self.compare_values(&left, &right, |a, b| a < b),
            "<=" => self.compare_values(&left, &right, |a, b| a <= b),
            ">" => self.compare_values(&left, &right, |a, b| a > b),
            ">=" => self.compare_values(&left, &right, |a, b| a >= b),
            "and" => Ok(GucciValue::Boolean(
                self.is_truthy(&left) && self.is_truthy(&right),
            )),
            "or" => Ok(GucciValue::Boolean(
                self.is_truthy(&left) || self.is_truthy(&right),
            )),
            // Bitwise operators
            "&" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    Ok(GucciValue::Number(((*a as i64) & (*b as i64)) as f64))
                }
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Bitwise AND requires numbers".to_string(),
                ))),
            },
            "|" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    Ok(GucciValue::Number(((*a as i64) | (*b as i64)) as f64))
                }
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Bitwise OR requires numbers".to_string(),
                ))),
            },
            "^" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    Ok(GucciValue::Number(((*a as i64) ^ (*b as i64)) as f64))
                }
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Bitwise XOR requires numbers".to_string(),
                ))),
            },
            "<<" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    Ok(GucciValue::Number(((*a as i64) << (*b as i64)) as f64))
                }
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Left shift requires numbers".to_string(),
                ))),
            },
            ">>" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    Ok(GucciValue::Number(((*a as i64) >> (*b as i64)) as f64))
                }
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Right shift requires numbers".to_string(),
                ))),
            },
            "//" => match (&left, &right) {
                (GucciValue::Number(a), GucciValue::Number(b)) => {
                    if *b == 0.0 { Err(ControlFlow::Return(GucciValue::String("Division by zero".to_string()))) }
                    else { Ok(GucciValue::Number((*a / *b).floor())) }
                }
                _ => Err(ControlFlow::Return(GucciValue::String("Integer division requires numbers".to_string()))),
            },
            _ => Err(ControlFlow::Return(GucciValue::String(format!(
                "Unknown operator: {}",
                expr.operator
            )))),
        }
    }

    fn evaluate_unary_expression(
        &mut self,
        expr: &UnaryExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let operand = self.evaluate_expression(&expr.operand, env)?;

        match expr.operator.as_str() {
            "-" => match operand {
                GucciValue::Number(n) => Ok(GucciValue::Number(-n)),
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Unary minus requires a number".to_string(),
                ))),
            },
            "not" | "!" => Ok(GucciValue::Boolean(!self.is_truthy(&operand))),
            "~" => match operand {
                GucciValue::Number(n) => Ok(GucciValue::Number(!(n as i64) as f64)),
                _ => Err(ControlFlow::Return(GucciValue::String(
                    "Bitwise NOT requires a number".to_string(),
                ))),
            },
            _ => Err(ControlFlow::Return(GucciValue::String(format!(
                "Unknown unary operator: {}",
                expr.operator
            )))),
        }
    }

    fn evaluate_call_expression(
        &mut self,
        expr: &CallExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        // Check if callee is an identifier that refers to a class
        if let Expression::Identifier(id) = &expr.callee {
            // Check if it's a class constructor
            if let Some(class_def) = self.class_defs.get(&id.name).cloned() {
                let args: Result<Vec<GucciValue>, ControlFlow> = expr
                    .arguments
                    .iter()
                    .map(|arg| self.evaluate_expression(arg, Rc::clone(&env)))
                    .collect();
                let args = args?;

                // Collect all fields from parent classes
                let mut all_fields: Vec<ClassField> = Vec::new();
                let mut current_class = Some(class_def.clone());
                while let Some(cls) = current_class {
                    // Prepend parent fields (parent fields come first)
                    let mut parent_fields = cls.fields.clone();
                    parent_fields.append(&mut all_fields);
                    all_fields = parent_fields;

                    current_class = cls
                        .parent
                        .as_ref()
                        .and_then(|p| self.class_defs.get(p).cloned());
                }

                // Create instance with fields
                let mut fields: HashMap<String, GucciValue> = HashMap::new();
                for (i, field) in all_fields.iter().enumerate() {
                    let value = args.get(i).cloned().unwrap_or(GucciValue::Null);
                    fields.insert(field.name.clone(), value);
                }

                return Ok(GucciValue::Class(GucciClassInstance {
                    class_name: id.name.clone(),
                    fields,
                    parent_class: class_def.parent.clone(),
                }));
            }
        }

        let callee = self.evaluate_expression(&expr.callee, Rc::clone(&env))?;

        let args: Result<Vec<GucciValue>, ControlFlow> = expr
            .arguments
            .iter()
            .map(|arg| self.evaluate_expression(arg, Rc::clone(&env)))
            .collect();

        self.call_function(callee, args?)
            .map_err(|e| ControlFlow::Return(GucciValue::String(e)))
    }

    fn evaluate_member_expression(
        &mut self,
        expr: &MemberExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let object = self.evaluate_expression(&expr.object, Rc::clone(&env))?;

        match &object {
            GucciValue::Struct(s) => {
                // Check for field
                if let Some(value) = s.fields.get(&expr.property) {
                    return Ok(value.clone());
                }

                // Check for method - clone method body to avoid borrow issues
                let method_body = self
                    .method_defs
                    .get(&s.type_name)
                    .and_then(|methods| methods.get(&expr.property))
                    .map(|m| m.body.clone());

                if let Some(body) = method_body {
                    // Call the method with self
                    let method_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(
                        &self.global_env,
                    ))));
                    method_env.borrow_mut().define("self".to_string(), object);

                    return match body {
                        FunctionBody::Expression(ref body_expr) => {
                            self.evaluate_expression(body_expr, method_env)
                        }
                        FunctionBody::Block(ref stmts) => {
                            match self.execute_block(stmts, method_env) {
                                Ok(val) => Ok(val),
                                Err(ControlFlow::Return(val)) => Ok(val),
                                Err(e) => Err(e),
                            }
                        }
                    };
                }

                Err(ControlFlow::Return(GucciValue::String(format!(
                    "Unknown property: {}",
                    expr.property
                ))))
            }
            GucciValue::Class(instance) => {
                // Check for field
                if let Some(value) = instance.fields.get(&expr.property) {
                    return Ok(value.clone());
                }

                // Check for method in the class definition or parent classes
                let mut current_class = Some(instance.class_name.clone());
                while let Some(class_name) = current_class {
                    if let Some(class_def) = self.class_defs.get(&class_name).cloned() {
                        if let Some(method) = class_def.methods.get(&expr.property).cloned() {
                            // Call the method with self
                            let method_env = Rc::new(RefCell::new(Environment::with_parent(
                                Rc::clone(&self.global_env),
                            )));
                            method_env
                                .borrow_mut()
                                .define("self".to_string(), object.clone());

                            return match &method.body {
                                FunctionBody::Expression(body_expr) => {
                                    self.evaluate_expression(body_expr, method_env)
                                }
                                FunctionBody::Block(stmts) => {
                                    match self.execute_block(stmts, method_env) {
                                        Ok(val) => Ok(val),
                                        Err(ControlFlow::Return(val)) => Ok(val),
                                        Err(e) => Err(e),
                                    }
                                }
                            };
                        }
                        current_class = class_def.parent;
                    } else {
                        break;
                    }
                }

                Err(ControlFlow::Return(GucciValue::String(format!(
                    "Unknown property: {}",
                    expr.property
                ))))
            }
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot access property on non-struct".to_string(),
            ))),
        }
    }

    fn evaluate_index_expression(
        &mut self,
        expr: &IndexExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let object = self.evaluate_expression(&expr.object, Rc::clone(&env))?;
        let index = self.evaluate_expression(&expr.index, env)?;

        match (&object, &index) {
            (GucciValue::Array(arr), GucciValue::Number(i)) => {
                let idx = *i as usize;
                let arr = arr.borrow();
                if idx < arr.len() {
                    Ok(arr[idx].clone())
                } else {
                    Err(ControlFlow::Return(GucciValue::String(
                        "Array index out of bounds".to_string(),
                    )))
                }
            }
            (GucciValue::String(s), GucciValue::Number(i)) => {
                let idx = *i as usize;
                if idx < s.len() {
                    Ok(GucciValue::String(s.chars().nth(idx).unwrap().to_string()))
                } else {
                    Err(ControlFlow::Return(GucciValue::String(
                        "String index out of bounds".to_string(),
                    )))
                }
            }
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Invalid index operation".to_string(),
            ))),
        }
    }

    fn assign_to_target(&mut self, target: &Expression, value: GucciValue, env: Rc<RefCell<Environment>>) -> Result<(), ControlFlow> {
        match target {
            Expression::Identifier(id) => {
                if env.borrow().has(&id.name) {
                    env.borrow_mut().set(&id.name, value).map_err(|e| ControlFlow::Return(GucciValue::String(e)))?;
                } else {
                    env.borrow_mut().define(id.name.clone(), value);
                }
                Ok(())
            }
            Expression::MemberExpression(mem) => {
                let obj = self.evaluate_expression(&mem.object, Rc::clone(&env))?;
                match obj {
                    GucciValue::Object(map) => { map.borrow_mut().insert(mem.property.clone(), value); Ok(()) }
                    _ => Err(ControlFlow::Return(GucciValue::String("Cannot assign to member of non-object".to_string())))
                }
            }
            Expression::IndexExpression(idx) => {
                let obj = self.evaluate_expression(&idx.object, Rc::clone(&env))?;
                let index = self.evaluate_expression(&idx.index, Rc::clone(&env))?;
                match (&obj, &index) {
                    (GucciValue::Array(arr), GucciValue::Number(i)) => {
                        let i = *i as usize;
                        let mut arr = arr.borrow_mut();
                        if i < arr.len() { arr[i] = value; Ok(()) }
                        else { Err(ControlFlow::Return(GucciValue::String("Index out of bounds".to_string()))) }
                    }
                    _ => Err(ControlFlow::Return(GucciValue::String("Invalid index assignment".to_string())))
                }
            }
            _ => Err(ControlFlow::Return(GucciValue::String("Invalid assignment target".to_string())))
        }
    }

    fn evaluate_expression_from_target(&mut self, target: &Expression, env: Rc<RefCell<Environment>>) -> Result<GucciValue, ControlFlow> {
        self.evaluate_expression(target, env)
    }

    fn evaluate_postfix_expression(&mut self, expr: &PostfixExpression, env: Rc<RefCell<Environment>>) -> Result<GucciValue, ControlFlow> {
        let current = self.evaluate_expression(&expr.operand, Rc::clone(&env))?;
        match (&current, expr.operator.as_str()) {
            (GucciValue::Number(n), "++") => {
                let new_val = GucciValue::Number(n + 1.0);
                self.assign_to_target(&expr.operand, new_val, Rc::clone(&env))?;
                Ok(current) // postfix returns old value
            }
            (GucciValue::Number(n), "--") => {
                let new_val = GucciValue::Number(n - 1.0);
                self.assign_to_target(&expr.operand, new_val, Rc::clone(&env))?;
                Ok(current)
            }
            _ => Err(ControlFlow::Return(GucciValue::String(format!("Cannot apply {} to non-number", expr.operator))))
        }
    }

    // Helper methods
    fn call_function(
        &mut self,
        func: GucciValue,
        args: Vec<GucciValue>,
    ) -> Result<GucciValue, String> {
        match func {
            GucciValue::Function(f) => {
                let func_env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(
                    &f.closure,
                ))));

                // Bind parameters
                for (i, param) in f.params.iter().enumerate() {
                    let value = args.get(i).cloned().unwrap_or(GucciValue::Null);
                    func_env.borrow_mut().define(param.name.clone(), value);
                }

                // Execute body
                match &f.body {
                    FunctionBody::Expression(expr) => self
                        .evaluate_expression(expr, func_env)
                        .map_err(|cf| match cf {
                            ControlFlow::Return(val) => self.stringify(&val),
                            _ => "Unexpected control flow".to_string(),
                        }),
                    FunctionBody::Block(stmts) => match self.execute_block(stmts, func_env) {
                        Ok(val) => Ok(val),
                        Err(ControlFlow::Return(val)) => Ok(val),
                        Err(_) => Err("Unexpected control flow".to_string()),
                    },
                }
            }
            GucciValue::Builtin(b) => (b.func)(self, args),
            _ => Err("Not a callable".to_string()),
        }
    }

    fn interpolate_string(
        &mut self,
        s: &str,
        env: Rc<RefCell<Environment>>,
    ) -> Result<String, ControlFlow> {
        let mut result = String::new();
        let mut chars = s.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '{' {
                let mut expr_str = String::new();
                let mut brace_depth = 1;
                while let Some(&next) = chars.peek() {
                    if next == '}' {
                        brace_depth -= 1;
                        if brace_depth == 0 {
                            chars.next();
                            break;
                        }
                    } else if next == '{' {
                        brace_depth += 1;
                    }
                    expr_str.push(chars.next().unwrap());
                }

                // Parse and evaluate the expression
                // First try simple variable lookup
                if !expr_str.contains('.') && !expr_str.contains('[') && !expr_str.contains('(') {
                    let value = env.borrow().get(&expr_str);
                    match value {
                        Ok(val) => result.push_str(&self.stringify(&val)),
                        Err(_) => result.push_str(&expr_str),
                    }
                } else {
                    // Parse as expression for member access like self.name
                    use crate::lexer::Lexer;
                    use crate::parser::Parser;

                    let mut lexer = Lexer::new(&expr_str);
                    let tokens = lexer.tokenize();
                    let mut parser = Parser::new(tokens);

                    match parser.parse() {
                        Ok(program) => {
                            if let Some(stmt) = program.body.first() {
                                if let Statement::ExpressionStatement(expr_stmt) = stmt {
                                    match self
                                        .evaluate_expression(&expr_stmt.expression, Rc::clone(&env))
                                    {
                                        Ok(val) => result.push_str(&self.stringify(&val)),
                                        Err(_) => result.push_str(&expr_str),
                                    }
                                } else {
                                    result.push_str(&expr_str);
                                }
                            } else {
                                result.push_str(&expr_str);
                            }
                        }
                        Err(_) => result.push_str(&expr_str),
                    }
                }
            } else {
                result.push(c);
            }
        }

        Ok(result)
    }

    fn get_iterable_items(&self, value: &GucciValue) -> Result<Vec<GucciValue>, ControlFlow> {
        match value {
            GucciValue::Array(arr) => Ok(arr.borrow().clone()),
            GucciValue::Range(r) => Ok((r.start..r.end).map(|i| GucciValue::Number(i as f64)).collect()),
            GucciValue::String(s) => Ok(s.chars().map(|c| GucciValue::String(c.to_string())).collect()),
            GucciValue::Tuple(elements) => Ok(elements.clone()),
            GucciValue::Set(elements) => Ok(elements.borrow().clone()),
            GucciValue::Map(entries) => Ok(entries.borrow().iter().map(|(k, v)| {
                GucciValue::Tuple(vec![k.clone(), v.clone()])
            }).collect()),
            _ => Err(ControlFlow::Return(GucciValue::String("Value is not iterable".to_string()))),
        }
    }

    fn is_truthy(&self, value: &GucciValue) -> bool {
        match value {
            GucciValue::Boolean(b) => *b,
            GucciValue::Null => false,
            GucciValue::Number(n) => *n != 0.0,
            GucciValue::String(s) => !s.is_empty(),
            GucciValue::Array(arr) => !arr.borrow().is_empty(),
            _ => true,
        }
    }

    fn values_equal(&self, a: &GucciValue, b: &GucciValue) -> bool {
        match (a, b) {
            (GucciValue::Number(x), GucciValue::Number(y)) => (x - y).abs() < f64::EPSILON,
            (GucciValue::String(x), GucciValue::String(y)) => x == y,
            (GucciValue::Boolean(x), GucciValue::Boolean(y)) => x == y,
            (GucciValue::Null, GucciValue::Null) => true,
            _ => false,
        }
    }

    fn add_values(&self, left: &GucciValue, right: &GucciValue) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Number(a + b)),
            (GucciValue::String(a), GucciValue::String(b)) => {
                Ok(GucciValue::String(format!("{}{}", a, b)))
            }
            (GucciValue::String(a), b) => {
                Ok(GucciValue::String(format!("{}{}", a, self.stringify(b))))
            }
            (a, GucciValue::String(b)) => {
                Ok(GucciValue::String(format!("{}{}", self.stringify(a), b)))
            }
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot add these values".to_string(),
            ))),
        }
    }

    fn subtract_values(
        &self,
        left: &GucciValue,
        right: &GucciValue,
    ) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Number(a - b)),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot subtract these values".to_string(),
            ))),
        }
    }

    fn multiply_values(
        &self,
        left: &GucciValue,
        right: &GucciValue,
    ) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Number(a * b)),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot multiply these values".to_string(),
            ))),
        }
    }

    fn divide_values(
        &self,
        left: &GucciValue,
        right: &GucciValue,
    ) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => {
                if *b == 0.0 {
                    Err(ControlFlow::Return(GucciValue::String(
                        "Division by zero".to_string(),
                    )))
                } else {
                    Ok(GucciValue::Number(a / b))
                }
            }
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot divide these values".to_string(),
            ))),
        }
    }

    fn modulo_values(
        &self,
        left: &GucciValue,
        right: &GucciValue,
    ) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Number(a % b)),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot modulo these values".to_string(),
            ))),
        }
    }

    fn power_values(
        &self,
        left: &GucciValue,
        right: &GucciValue,
    ) -> Result<GucciValue, ControlFlow> {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Number(a.powf(*b))),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot power these values".to_string(),
            ))),
        }
    }

    fn compare_values<F>(
        &self,
        left: &GucciValue,
        right: &GucciValue,
        cmp: F,
    ) -> Result<GucciValue, ControlFlow>
    where
        F: Fn(f64, f64) -> bool,
    {
        match (left, right) {
            (GucciValue::Number(a), GucciValue::Number(b)) => Ok(GucciValue::Boolean(cmp(*a, *b))),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Cannot compare these values".to_string(),
            ))),
        }
    }

    pub fn stringify(&self, value: &GucciValue) -> String {
        match value {
            GucciValue::Number(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{}", n) }
            }
            GucciValue::String(s) => s.clone(),
            GucciValue::Boolean(b) => b.to_string(),
            GucciValue::Null => "null".to_string(),
            GucciValue::Array(arr) => {
                let items: Vec<String> = arr.borrow().iter().map(|v| self.stringify(v)).collect();
                format!("[{}]", items.join(", "))
            }
            GucciValue::Struct(s) => {
                let fields: Vec<String> = s.fields.iter()
                    .filter(|(k, _)| !k.starts_with("__"))
                    .map(|(k, v)| format!("{}: {}", k, self.stringify(v))).collect();
                format!("{} {{ {} }}", s.type_name, fields.join(", "))
            }
            GucciValue::Class(c) => {
                let fields: Vec<String> = c.fields.iter()
                    .map(|(k, v)| format!("{}: {}", k, self.stringify(v))).collect();
                format!("{} {{ {} }}", c.class_name, fields.join(", "))
            }
            GucciValue::Function(f) => format!("<function {}>", f.name),
            GucciValue::Builtin(b) => format!("<builtin {}>", b.name),
            GucciValue::Range(r) => format!("{}..{}", r.start, r.end),
            GucciValue::EnumVariant(v) => {
                if v.fields.is_empty() { format!("{}.{}", v.enum_name, v.variant_name) }
                else {
                    let fields: Vec<String> = v.fields.iter()
                        .map(|(k, val)| format!("{}: {}", k, self.stringify(val))).collect();
                    format!("{}.{}({})", v.enum_name, v.variant_name, fields.join(", "))
                }
            }
            GucciValue::Tuple(elements) => {
                let items: Vec<String> = elements.iter().map(|v| self.stringify(v)).collect();
                format!("({})", items.join(", "))
            }
            GucciValue::Set(elements) => {
                let items: Vec<String> = elements.borrow().iter().map(|v| self.stringify(v)).collect();
                format!("{{{}}}", items.join(", "))
            }
            GucciValue::Map(entries) => {
                let items: Vec<String> = entries.borrow().iter()
                    .map(|(k, v)| format!("{} => {}", self.stringify(k), self.stringify(v))).collect();
                format!("{{{}}}", items.join(", "))
            }
            GucciValue::Object(obj) => {
                let fields: Vec<String> = obj.borrow().iter()
                    .map(|(k, v)| format!("{}: {}", k, self.stringify(v))).collect();
                format!("{{{}}}", fields.join(", "))
            }
            GucciValue::Channel(ch) => format!("<channel {}>", ch.name),
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn run_code(source: &str) -> Result<GucciValue, String> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().map_err(|e| e)?;
        let mut interpreter = Interpreter::new();
        interpreter.execute(&ast)
    }

    #[test]
    fn test_arithmetic() {
        let result = run_code("x = 2 + 3 * 4\n").unwrap();
        match result {
            GucciValue::Number(n) => assert_eq!(n, 14.0),
            _ => panic!("Expected number"),
        }
    }

    #[test]
    fn test_variables() {
        let result = run_code("x = 42\ny = x\n").unwrap();
        match result {
            GucciValue::Number(n) => assert_eq!(n, 42.0),
            _ => panic!("Expected number"),
        }
    }

    #[test]
    fn test_function_call() {
        let result = run_code("add(a b) = a + b\nresult = add(3, 4)\n").unwrap();
        match result {
            GucciValue::Number(n) => assert_eq!(n, 7.0),
            _ => panic!("Expected number"),
        }
    }
}
