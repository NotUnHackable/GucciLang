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
                        _ => Err("len() requires a string or array".to_string()),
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
                func: |interp, args| {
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
                func: |interp, args| {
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
                func: |interp, args| {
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
                // If variable already exists in scope chain, update it instead of creating a new one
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
                let methods = self
                    .method_defs
                    .entry(decl.struct_name.clone())
                    .or_default();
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
            Statement::ImportStatement(_) => Ok(GucciValue::Null), // Not implemented
            Statement::PackageStatement(_) => Ok(GucciValue::Null), // Not implemented
            Statement::FuseStatement(_) => Ok(GucciValue::Null),   // Not implemented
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
            methods.insert(
                method.name.clone(),
                GucciFunction {
                    name: method.name.clone(),
                    params: method.params.clone(),
                    body: method.body.clone(),
                    closure: Rc::clone(&self.global_env),
                },
            );
        }

        self.class_defs.insert(
            decl.name.clone(),
            GucciClassDef {
                name: decl.name.clone(),
                parent: decl.parent.clone(),
                fields: decl.fields.clone(),
                methods,
            },
        );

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
            // Check for wildcard
            if let Expression::Wildcard(_) = &case.pattern {
                return match &case.body {
                    MatchCaseBody::Expression(expr) => {
                        self.evaluate_expression(expr, Rc::clone(&env))
                    }
                    MatchCaseBody::Block(stmts) => self.execute_block(stmts, Rc::clone(&env)),
                };
            }

            let pattern = self.evaluate_expression(&case.pattern, Rc::clone(&env))?;
            if self.values_equal(&value, &pattern) {
                return match &case.body {
                    MatchCaseBody::Expression(expr) => {
                        self.evaluate_expression(expr, Rc::clone(&env))
                    }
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
                // Handle string interpolation
                Ok(GucciValue::String(
                    self.interpolate_string(&lit.value, Rc::clone(&env))?,
                ))
            }
            Expression::BooleanLiteral(lit) => Ok(GucciValue::Boolean(lit.value)),
            Expression::ArrayLiteral(lit) => {
                let elements: Result<Vec<GucciValue>, ControlFlow> = lit
                    .elements
                    .iter()
                    .map(|e| self.evaluate_expression(e, Rc::clone(&env)))
                    .collect();
                Ok(GucciValue::Array(Rc::new(RefCell::new(elements?))))
            }
            Expression::Identifier(id) => env
                .borrow()
                .get(&id.name)
                .map_err(|e| ControlFlow::Return(GucciValue::String(e))),
            Expression::BinaryExpression(expr) => self.evaluate_binary_expression(expr, env),
            Expression::UnaryExpression(expr) => self.evaluate_unary_expression(expr, env),
            Expression::CallExpression(expr) => self.evaluate_call_expression(expr, env),
            Expression::MemberExpression(expr) => self.evaluate_member_expression(expr, env),
            Expression::IndexExpression(expr) => self.evaluate_index_expression(expr, env),
            Expression::AssignmentExpression(expr) => {
                self.evaluate_assignment_expression(expr, env)
            }
            Expression::RangeExpression(expr) => {
                let start = self.evaluate_expression(&expr.start, Rc::clone(&env))?;
                let end = self.evaluate_expression(&expr.end, env)?;
                match (start, end) {
                    (GucciValue::Number(s), GucciValue::Number(e)) => {
                        Ok(GucciValue::Range(GucciRange {
                            start: s as i64,
                            end: e as i64,
                        }))
                    }
                    _ => Err(ControlFlow::Return(GucciValue::String(
                        "Range requires numbers".to_string(),
                    ))),
                }
            }
            Expression::StructInstantiation(inst) => {
                let mut fields = HashMap::new();
                for field in &inst.fields {
                    let value = self.evaluate_expression(&field.value, Rc::clone(&env))?;
                    fields.insert(field.name.clone(), value);
                }
                Ok(GucciValue::Struct(GucciStruct {
                    type_name: inst.struct_name.clone(),
                    fields,
                }))
            }
            Expression::LambdaExpression(lambda) => Ok(GucciValue::Function(GucciFunction {
                name: "<lambda>".to_string(),
                params: lambda.params.clone(),
                body: FunctionBody::Expression(lambda.body.clone()),
                closure: Rc::clone(&env),
            })),
            Expression::TernaryExpression(expr) => {
                let condition = self.evaluate_expression(&expr.condition, Rc::clone(&env))?;
                if self.is_truthy(&condition) {
                    self.evaluate_expression(&expr.consequent, env)
                } else {
                    self.evaluate_expression(&expr.alternate, env)
                }
            }
            Expression::NullLiteral(_) => Ok(GucciValue::Null),
            Expression::NullCoalescing(expr) => {
                let left = self.evaluate_expression(&expr.left, Rc::clone(&env))?;
                if matches!(left, GucciValue::Null) {
                    self.evaluate_expression(&expr.right, env)
                } else {
                    Ok(left)
                }
            }
            Expression::TypeofExpression(expr) => {
                let value = self.evaluate_expression(&expr.operand, env)?;
                let type_name = match value {
                    GucciValue::Number(_) => "number",
                    GucciValue::String(_) => "string",
                    GucciValue::Boolean(_) => "boolean",
                    GucciValue::Null => "null",
                    GucciValue::Array(_) => "array",
                    GucciValue::Struct(_) => "struct",
                    GucciValue::Class(_) => "object",
                    GucciValue::Function(_) => "function",
                    GucciValue::Builtin(_) => "function",
                    GucciValue::Range(_) => "range",
                    GucciValue::EnumVariant(_) => "enum",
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
                            if class_name == expr.right {
                                is_instance = true;
                                break;
                            }
                            current_class = self
                                .class_defs
                                .get(&class_name)
                                .and_then(|c| c.parent.clone());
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

    fn evaluate_assignment_expression(
        &mut self,
        expr: &AssignmentExpression,
        env: Rc<RefCell<Environment>>,
    ) -> Result<GucciValue, ControlFlow> {
        let value = self.evaluate_expression(&expr.value, Rc::clone(&env))?;

        let new_value = match expr.operator.as_str() {
            "=" => value,
            "+=" => {
                let current = env
                    .borrow()
                    .get(&expr.name)
                    .map_err(|e| ControlFlow::Return(GucciValue::String(e)))?;
                self.add_values(&current, &value)?
            }
            "-=" => {
                let current = env
                    .borrow()
                    .get(&expr.name)
                    .map_err(|e| ControlFlow::Return(GucciValue::String(e)))?;
                self.subtract_values(&current, &value)?
            }
            _ => {
                return Err(ControlFlow::Return(GucciValue::String(format!(
                    "Unknown assignment operator: {}",
                    expr.operator
                ))))
            }
        };

        if env.borrow().has(&expr.name) {
            env.borrow_mut()
                .set(&expr.name, new_value.clone())
                .map_err(|e| ControlFlow::Return(GucciValue::String(e)))?;
        } else {
            env.borrow_mut()
                .define(expr.name.clone(), new_value.clone());
        }

        Ok(new_value)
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
            GucciValue::Range(r) => Ok((r.start..r.end)
                .map(|i| GucciValue::Number(i as f64))
                .collect()),
            GucciValue::String(s) => Ok(s
                .chars()
                .map(|c| GucciValue::String(c.to_string()))
                .collect()),
            _ => Err(ControlFlow::Return(GucciValue::String(
                "Value is not iterable".to_string(),
            ))),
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
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            GucciValue::String(s) => s.clone(),
            GucciValue::Boolean(b) => b.to_string(),
            GucciValue::Null => "null".to_string(),
            GucciValue::Array(arr) => {
                let items: Vec<String> = arr.borrow().iter().map(|v| self.stringify(v)).collect();
                format!("[{}]", items.join(", "))
            }
            GucciValue::Struct(s) => {
                let fields: Vec<String> = s
                    .fields
                    .iter()
                    .filter(|(k, _)| !k.starts_with("__"))
                    .map(|(k, v)| format!("{}: {}", k, self.stringify(v)))
                    .collect();
                format!("{} {{ {} }}", s.type_name, fields.join(", "))
            }
            GucciValue::Class(c) => {
                let fields: Vec<String> = c
                    .fields
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, self.stringify(v)))
                    .collect();
                format!("{} {{ {} }}", c.class_name, fields.join(", "))
            }
            GucciValue::Function(f) => format!("<function {}>", f.name),
            GucciValue::Builtin(b) => format!("<builtin {}>", b.name),
            GucciValue::Range(r) => format!("{}..{}", r.start, r.end),
            GucciValue::EnumVariant(v) => {
                if v.fields.is_empty() {
                    format!("{}.{}", v.enum_name, v.variant_name)
                } else {
                    let fields: Vec<String> = v
                        .fields
                        .iter()
                        .map(|(k, val)| format!("{}: {}", k, self.stringify(val)))
                        .collect();
                    format!("{}.{}({})", v.enum_name, v.variant_name, fields.join(", "))
                }
            }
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
