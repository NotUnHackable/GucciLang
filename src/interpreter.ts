// GucciLang Interpreter
import * as AST from "./ast.js";
import { Lexer } from "./lexer.js";
import { Parser } from "./parser.js";
import * as fs from "fs";
import * as path from "path";

export type GucciValue =
  | number
  | string
  | boolean
  | null
  | GucciValue[]
  | GucciStruct
  | GucciFunction
  | GucciBuiltin
  | GucciRange
  | GucciModule;

export interface GucciStruct {
  __type: string;
  [key: string]: GucciValue;
}

export interface GucciModule {
  __type: "module";
  name: string;
  exports: Map<string, GucciValue>;
}

export interface GucciFunction {
  __callable: "function";
  name: string;
  params: AST.Parameter[];
  body: AST.Expression | AST.Statement[];
  closure: Environment;
}

export interface GucciBuiltin {
  __callable: "builtin";
  name: string;
  fn: (...args: GucciValue[]) => GucciValue | Promise<GucciValue>;
}

export interface GucciRange {
  __type: "range";
  start: number;
  end: number;
}

export class Environment {
  public values: Map<string, GucciValue> = new Map();
  private parent?: Environment;

  constructor(parent?: Environment) {
    this.parent = parent;
  }

  define(name: string, value: GucciValue): void {
    this.values.set(name, value);
  }

  get(name: string): GucciValue {
    if (this.values.has(name)) {
      return this.values.get(name)!;
    }
    if (this.parent) {
      return this.parent.get(name);
    }
    throw new Error(`Undefined variable: ${name}`);
  }

  set(name: string, value: GucciValue): void {
    if (this.values.has(name)) {
      this.values.set(name, value);
      return;
    }
    if (this.parent) {
      this.parent.set(name, value);
      return;
    }
    throw new Error(`Undefined variable: ${name}`);
  }

  has(name: string): boolean {
    if (this.values.has(name)) return true;
    if (this.parent) return this.parent.has(name);
    return false;
  }
}

// Control flow exceptions
class ReturnValue extends Error {
  constructor(public value: GucciValue) {
    super("Return");
  }
}

class BreakException extends Error {
  constructor() {
    super("Break");
  }
}

class ContinueException extends Error {
  constructor() {
    super("Continue");
  }
}

class GucciException extends Error {
  constructor(public value: GucciValue) {
    super("GucciException");
  }
}

export class Interpreter {
  private globalEnv: Environment;
  private structDefs: Map<string, AST.StructDeclaration> = new Map();
  private classDefs: Map<string, AST.ClassDeclaration> = new Map();
  private methodDefs: Map<string, Map<string, AST.MethodDeclaration>> =
    new Map();
  private enumDefs: Map<string, AST.EnumDeclaration> = new Map();
  private moduleCache: Map<string, GucciModule> = new Map();
  private currentFilePath: string = process.cwd();

  constructor(filePath?: string) {
    this.globalEnv = new Environment();
    if (filePath) {
      this.currentFilePath = path.dirname(path.resolve(filePath));
    }
    this.setupBuiltins();
  }

  setFilePath(filePath: string): void {
    this.currentFilePath = path.dirname(path.resolve(filePath));
  }

  private setupBuiltins(): void {
    // Print function
    this.globalEnv.define("print", {
      __callable: "builtin",
      name: "print",
      fn: (...args: GucciValue[]) => {
        console.log(...args.map((a) => this.stringify(a)));
        return null;
      },
    });

    // Input function
    // Input function
    this.globalEnv.define("input", {
      __callable: "builtin",
      name: "input",
      fn: (prompt: GucciValue = "") => {
        const promptStr = this.stringify(prompt);
        if (process.stdout.write) {
          process.stdout.write(promptStr);
        } else {
          console.log(promptStr);
        }

        try {
          const buffer = Buffer.alloc(1024);
          const fd = 0; // standard input
          let input = "";

          try {
            const bytesRead = fs.readSync(fd, buffer, 0, 1024, null);
            if (bytesRead > 0) {
              input = buffer.toString("utf8", 0, bytesRead).trim();
            }
          } catch (readError) {
            // Fallback for environments where sync read from stdin might fail or is not supported
            // but strictly speaking fs.readSync(0) works in Node/Bun.
          }
          return input;
        } catch (e) {
          return "";
        }
      },
    });

    // Type checking
    this.globalEnv.define("type", {
      __callable: "builtin",
      name: "type",
      fn: (value: GucciValue) => {
        if (value === null) return "null";
        if (typeof value === "number") return "Number";
        if (typeof value === "string") return "String";
        if (typeof value === "boolean") return "Boolean";
        if (Array.isArray(value)) return "Array";
        if (typeof value === "object" && "__type" in value)
          return (value as GucciStruct).__type;
        if (
          typeof value === "object" &&
          "__callable" in value &&
          (value as GucciFunction).__callable === "function"
        )
          return "Function";
        return "Unknown";
      },
    });

    // Length
    this.globalEnv.define("len", {
      __callable: "builtin",
      name: "len",
      fn: (value: GucciValue) => {
        if (typeof value === "string") return value.length;
        if (Array.isArray(value)) return value.length;
        throw new Error("len() requires a string or array");
      },
    });

    // Range
    this.globalEnv.define("range", {
      __callable: "builtin",
      name: "range",
      fn: (start: GucciValue, end?: GucciValue) => {
        if (typeof start !== "number")
          throw new Error("range() requires numbers");
        if (end === undefined) {
          return { __type: "range" as const, start: 0, end: start };
        }
        if (typeof end !== "number")
          throw new Error("range() requires numbers");
        return { __type: "range" as const, start, end };
      },
    });

    // Array operations
    this.globalEnv.define("push", {
      __callable: "builtin",
      name: "push",
      fn: (arr: GucciValue, item: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("push() requires an array");
        arr.push(item);
        return arr;
      },
    });

    this.globalEnv.define("pop", {
      __callable: "builtin",
      name: "pop",
      fn: (arr: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("pop() requires an array");
        return arr.pop() ?? null;
      },
    });

    this.globalEnv.define("slice", {
      __callable: "builtin",
      name: "slice",
      fn: (arr: GucciValue, start: GucciValue, end?: GucciValue) => {
        if (!Array.isArray(arr) && typeof arr !== "string") {
          throw new Error("slice() requires an array or string");
        }
        if (typeof start !== "number")
          throw new Error("slice() start must be a number");
        if (end !== undefined && typeof end !== "number")
          throw new Error("slice() end must be a number");
        return arr.slice(start, end);
      },
    });

    this.globalEnv.define("map", {
      __callable: "builtin",
      name: "map",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("map() requires an array");
        if (!this.isCallable(fn)) throw new Error("map() requires a function");
        return arr.map((item) => this.callFunction(fn, [item], this.globalEnv));
      },
    });

    this.globalEnv.define("filter", {
      __callable: "builtin",
      name: "filter",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("filter() requires an array");
        if (!this.isCallable(fn))
          throw new Error("filter() requires a function");
        return arr.filter((item) =>
          this.isTruthy(this.callFunction(fn, [item], this.globalEnv)),
        );
      },
    });

    this.globalEnv.define("reduce", {
      __callable: "builtin",
      name: "reduce",
      fn: (arr: GucciValue, fn: GucciValue, initial: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("reduce() requires an array");
        if (!this.isCallable(fn))
          throw new Error("reduce() requires a function");
        return arr.reduce(
          (acc, item) => this.callFunction(fn, [acc, item], this.globalEnv),
          initial,
        );
      },
    });

    // Math functions
    this.globalEnv.define("abs", {
      __callable: "builtin",
      name: "abs",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("abs() requires a number");
        return Math.abs(x);
      },
    });

    this.globalEnv.define("min", {
      __callable: "builtin",
      name: "min",
      fn: (...args: GucciValue[]) => {
        const nums = args
          .flat()
          .filter((x): x is number => typeof x === "number");
        if (nums.length === 0) throw new Error("min() requires numbers");
        return Math.min(...nums);
      },
    });

    this.globalEnv.define("max", {
      __callable: "builtin",
      name: "max",
      fn: (...args: GucciValue[]) => {
        const nums = args
          .flat()
          .filter((x): x is number => typeof x === "number");
        if (nums.length === 0) throw new Error("max() requires numbers");
        return Math.max(...nums);
      },
    });

    this.globalEnv.define("floor", {
      __callable: "builtin",
      name: "floor",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("floor() requires a number");
        return Math.floor(x);
      },
    });

    this.globalEnv.define("ceil", {
      __callable: "builtin",
      name: "ceil",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("ceil() requires a number");
        return Math.ceil(x);
      },
    });

    this.globalEnv.define("round", {
      __callable: "builtin",
      name: "round",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("round() requires a number");
        return Math.round(x);
      },
    });

    this.globalEnv.define("sqrt", {
      __callable: "builtin",
      name: "sqrt",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("sqrt() requires a number");
        return Math.sqrt(x);
      },
    });

    this.globalEnv.define("pow", {
      __callable: "builtin",
      name: "pow",
      fn: (base: GucciValue, exp: GucciValue) => {
        if (typeof base !== "number" || typeof exp !== "number") {
          throw new Error("pow() requires numbers");
        }
        return Math.pow(base, exp);
      },
    });

    // String functions
    this.globalEnv.define("str", {
      __callable: "builtin",
      name: "str",
      fn: (value: GucciValue) => this.stringify(value),
    });

    this.globalEnv.define("num", {
      __callable: "builtin",
      name: "num",
      fn: (value: GucciValue) => {
        if (typeof value === "number") return value;
        if (typeof value === "string") {
          const n = parseFloat(value);
          if (isNaN(n)) throw new Error(`Cannot convert '${value}' to number`);
          return n;
        }
        throw new Error("num() requires a string or number");
      },
    });

    this.globalEnv.define("split", {
      __callable: "builtin",
      name: "split",
      fn: (str: GucciValue, sep: GucciValue = " ") => {
        if (typeof str !== "string")
          throw new Error("split() requires a string");
        if (typeof sep !== "string")
          throw new Error("split() separator must be a string");
        return str.split(sep);
      },
    });

    this.globalEnv.define("join", {
      __callable: "builtin",
      name: "join",
      fn: (arr: GucciValue, sep: GucciValue = "") => {
        if (!Array.isArray(arr)) throw new Error("join() requires an array");
        if (typeof sep !== "string")
          throw new Error("join() separator must be a string");
        return arr.map((x) => this.stringify(x)).join(sep);
      },
    });

    this.globalEnv.define("upper", {
      __callable: "builtin",
      name: "upper",
      fn: (str: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("upper() requires a string");
        return str.toUpperCase();
      },
    });

    this.globalEnv.define("lower", {
      __callable: "builtin",
      name: "lower",
      fn: (str: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("lower() requires a string");
        return str.toLowerCase();
      },
    });

    this.globalEnv.define("trim", {
      __callable: "builtin",
      name: "trim",
      fn: (str: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("trim() requires a string");
        return str.trim();
      },
    });

    this.globalEnv.define("contains", {
      __callable: "builtin",
      name: "contains",
      fn: (haystack: GucciValue, needle: GucciValue) => {
        if (typeof haystack === "string" && typeof needle === "string") {
          return haystack.includes(needle);
        }
        if (Array.isArray(haystack)) {
          return haystack.some((item) => this.equals(item, needle));
        }
        throw new Error("contains() requires a string or array");
      },
    });

    // Utility
    this.globalEnv.define("sleep", {
      __callable: "builtin",
      name: "sleep",
      fn: async (ms: GucciValue) => {
        if (typeof ms !== "number")
          throw new Error("sleep() requires a number");
        await new Promise((resolve) => setTimeout(resolve, ms));
        return null;
      },
    });

    this.globalEnv.define("time", {
      __callable: "builtin",
      name: "time",
      fn: () => Date.now(),
    });

    // Random functions
    this.globalEnv.define("random", {
      __callable: "builtin",
      name: "random",
      fn: () => Math.random(),
    });

    this.globalEnv.define("randint", {
      __callable: "builtin",
      name: "randint",
      fn: (min: GucciValue, max: GucciValue) => {
        if (typeof min !== "number" || typeof max !== "number") {
          throw new Error("randint() requires two numbers");
        }
        return Math.floor(Math.random() * (max - min + 1)) + min;
      },
    });

    // Extended math functions
    this.globalEnv.define("sin", {
      __callable: "builtin",
      name: "sin",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("sin() requires a number");
        return Math.sin(x);
      },
    });

    this.globalEnv.define("cos", {
      __callable: "builtin",
      name: "cos",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("cos() requires a number");
        return Math.cos(x);
      },
    });

    this.globalEnv.define("tan", {
      __callable: "builtin",
      name: "tan",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("tan() requires a number");
        return Math.tan(x);
      },
    });

    this.globalEnv.define("asin", {
      __callable: "builtin",
      name: "asin",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("asin() requires a number");
        return Math.asin(x);
      },
    });

    this.globalEnv.define("acos", {
      __callable: "builtin",
      name: "acos",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("acos() requires a number");
        return Math.acos(x);
      },
    });

    this.globalEnv.define("atan", {
      __callable: "builtin",
      name: "atan",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("atan() requires a number");
        return Math.atan(x);
      },
    });

    this.globalEnv.define("atan2", {
      __callable: "builtin",
      name: "atan2",
      fn: (y: GucciValue, x: GucciValue) => {
        if (typeof y !== "number" || typeof x !== "number") {
          throw new Error("atan2() requires two numbers");
        }
        return Math.atan2(y, x);
      },
    });

    this.globalEnv.define("log", {
      __callable: "builtin",
      name: "log",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("log() requires a number");
        return Math.log(x);
      },
    });

    this.globalEnv.define("log10", {
      __callable: "builtin",
      name: "log10",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("log10() requires a number");
        return Math.log10(x);
      },
    });

    this.globalEnv.define("exp", {
      __callable: "builtin",
      name: "exp",
      fn: (x: GucciValue) => {
        if (typeof x !== "number") throw new Error("exp() requires a number");
        return Math.exp(x);
      },
    });

    // Math constants
    this.globalEnv.define("PI", Math.PI);
    this.globalEnv.define("E", Math.E);

    // JSON functions
    this.globalEnv.define("json_parse", {
      __callable: "builtin",
      name: "json_parse",
      fn: (str: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("json_parse() requires a string");
        try {
          const parsed = JSON.parse(str);
          return this.jsToGucci(parsed);
        } catch (e) {
          throw new Error(`json_parse() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("json_stringify", {
      __callable: "builtin",
      name: "json_stringify",
      fn: (value: GucciValue) => {
        return JSON.stringify(this.gucciToJs(value));
      },
    });

    // Assertion
    this.globalEnv.define("assert", {
      __callable: "builtin",
      name: "assert",
      fn: (condition: GucciValue, message: GucciValue = "Assertion failed") => {
        if (!this.isTruthy(condition)) {
          throw new Error(
            typeof message === "string" ? message : this.stringify(message),
          );
        }
        return true;
      },
    });

    // Date/Time functions
    this.globalEnv.define("now", {
      __callable: "builtin",
      name: "now",
      fn: () => Date.now(),
    });

    this.globalEnv.define("date", {
      __callable: "builtin",
      name: "date",
      fn: () => {
        const d = new Date();
        return {
          __type: "Date",
          year: d.getFullYear(),
          month: d.getMonth() + 1,
          day: d.getDate(),
          hours: d.getHours(),
          minutes: d.getMinutes(),
          seconds: d.getSeconds(),
          timestamp: d.getTime(),
        };
      },
    });

    this.globalEnv.define("date_format", {
      __callable: "builtin",
      name: "date_format",
      fn: (timestamp: GucciValue, format: GucciValue = "ISO") => {
        if (typeof timestamp !== "number")
          throw new Error("date_format() requires a timestamp");
        const d = new Date(timestamp);
        if (format === "ISO") {
          return d.toISOString();
        }
        // Default format: YYYY-MM-DD HH:MM:SS
        return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")} ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}:${String(d.getSeconds()).padStart(2, "0")}`;
      },
    });

    // Array utilities
    this.globalEnv.define("reverse", {
      __callable: "builtin",
      name: "reverse",
      fn: (arr: GucciValue) => {
        if (Array.isArray(arr)) return [...arr].reverse();
        if (typeof arr === "string") return arr.split("").reverse().join("");
        throw new Error("reverse() requires an array or string");
      },
    });

    this.globalEnv.define("sort", {
      __callable: "builtin",
      name: "sort",
      fn: (arr: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("sort() requires an array");
        return [...arr].sort((a, b) => {
          if (typeof a === "number" && typeof b === "number") return a - b;
          return String(a).localeCompare(String(b));
        });
      },
    });

    this.globalEnv.define("find", {
      __callable: "builtin",
      name: "find",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("find() requires an array");
        if (!this.isCallable(fn)) throw new Error("find() requires a function");
        for (const item of arr) {
          if (this.isTruthy(this.callFunction(fn, [item], this.globalEnv))) {
            return item;
          }
        }
        return null;
      },
    });

    this.globalEnv.define("findIndex", {
      __callable: "builtin",
      name: "findIndex",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr))
          throw new Error("findIndex() requires an array");
        if (!this.isCallable(fn))
          throw new Error("findIndex() requires a function");
        for (let i = 0; i < arr.length; i++) {
          if (this.isTruthy(this.callFunction(fn, [arr[i]], this.globalEnv))) {
            return i;
          }
        }
        return -1;
      },
    });

    this.globalEnv.define("every", {
      __callable: "builtin",
      name: "every",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("every() requires an array");
        if (!this.isCallable(fn))
          throw new Error("every() requires a function");
        return arr.every((item) =>
          this.isTruthy(this.callFunction(fn, [item], this.globalEnv)),
        );
      },
    });

    this.globalEnv.define("some", {
      __callable: "builtin",
      name: "some",
      fn: (arr: GucciValue, fn: GucciValue) => {
        if (!Array.isArray(arr)) throw new Error("some() requires an array");
        if (!this.isCallable(fn)) throw new Error("some() requires a function");
        return arr.some((item) =>
          this.isTruthy(this.callFunction(fn, [item], this.globalEnv)),
        );
      },
    });

    this.globalEnv.define("flat", {
      __callable: "builtin",
      name: "flat",
      fn: (arr: GucciValue, depth: GucciValue = 1) => {
        if (!Array.isArray(arr)) throw new Error("flat() requires an array");
        if (typeof depth !== "number")
          throw new Error("flat() depth must be a number");
        return (arr as unknown[]).flat(depth) as GucciValue[];
      },
    });

    // String utilities
    this.globalEnv.define("replace", {
      __callable: "builtin",
      name: "replace",
      fn: (str: GucciValue, search: GucciValue, replacement: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("replace() requires a string");
        if (typeof search !== "string" || typeof replacement !== "string") {
          throw new Error("replace() search and replacement must be strings");
        }
        return str.replace(
          new RegExp(search.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "g"),
          replacement,
        );
      },
    });

    this.globalEnv.define("startsWith", {
      __callable: "builtin",
      name: "startsWith",
      fn: (str: GucciValue, prefix: GucciValue) => {
        if (typeof str !== "string" || typeof prefix !== "string") {
          throw new Error("startsWith() requires strings");
        }
        return str.startsWith(prefix);
      },
    });

    this.globalEnv.define("endsWith", {
      __callable: "builtin",
      name: "endsWith",
      fn: (str: GucciValue, suffix: GucciValue) => {
        if (typeof str !== "string" || typeof suffix !== "string") {
          throw new Error("endsWith() requires strings");
        }
        return str.endsWith(suffix);
      },
    });

    this.globalEnv.define("charAt", {
      __callable: "builtin",
      name: "charAt",
      fn: (str: GucciValue, index: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("charAt() requires a string");
        if (typeof index !== "number")
          throw new Error("charAt() index must be a number");
        return str.charAt(index) || null;
      },
    });

    this.globalEnv.define("repeat", {
      __callable: "builtin",
      name: "repeat",
      fn: (str: GucciValue, times: GucciValue) => {
        if (typeof str !== "string")
          throw new Error("repeat() requires a string");
        if (typeof times !== "number")
          throw new Error("repeat() times must be a number");
        return str.repeat(times);
      },
    });

    this.globalEnv.define("padStart", {
      __callable: "builtin",
      name: "padStart",
      fn: (str: GucciValue, length: GucciValue, padChar: GucciValue = " ") => {
        if (typeof str !== "string")
          throw new Error("padStart() requires a string");
        if (typeof length !== "number")
          throw new Error("padStart() length must be a number");
        if (typeof padChar !== "string")
          throw new Error("padStart() padChar must be a string");
        return str.padStart(length, padChar);
      },
    });

    this.globalEnv.define("padEnd", {
      __callable: "builtin",
      name: "padEnd",
      fn: (str: GucciValue, length: GucciValue, padChar: GucciValue = " ") => {
        if (typeof str !== "string")
          throw new Error("padEnd() requires a string");
        if (typeof length !== "number")
          throw new Error("padEnd() length must be a number");
        if (typeof padChar !== "string")
          throw new Error("padEnd() padChar must be a string");
        return str.padEnd(length, padChar);
      },
    });

    // Object/Struct utilities
    this.globalEnv.define("keys", {
      __callable: "builtin",
      name: "keys",
      fn: (obj: GucciValue) => {
        if (typeof obj !== "object" || obj === null || Array.isArray(obj)) {
          throw new Error("keys() requires an object");
        }
        return Object.keys(obj).filter((k) => k !== "__type");
      },
    });

    this.globalEnv.define("values", {
      __callable: "builtin",
      name: "values",
      fn: (obj: GucciValue) => {
        if (typeof obj !== "object" || obj === null || Array.isArray(obj)) {
          throw new Error("values() requires an object");
        }
        return Object.entries(obj)
          .filter(([k]) => k !== "__type")
          .map(([, v]) => v);
      },
    });

    this.globalEnv.define("entries", {
      __callable: "builtin",
      name: "entries",
      fn: (obj: GucciValue) => {
        if (typeof obj !== "object" || obj === null || Array.isArray(obj)) {
          throw new Error("entries() requires an object");
        }
        return Object.entries(obj)
          .filter(([k]) => k !== "__type")
          .map(([k, v]) => [k, v]);
      },
    });

    this.globalEnv.define("hasKey", {
      __callable: "builtin",
      name: "hasKey",
      fn: (obj: GucciValue, key: GucciValue) => {
        if (typeof obj !== "object" || obj === null || Array.isArray(obj)) {
          throw new Error("hasKey() requires an object");
        }
        if (typeof key !== "string")
          throw new Error("hasKey() key must be a string");
        return key in obj && key !== "__type";
      },
    });

    // File I/O functions
    this.globalEnv.define("read_file", {
      __callable: "builtin",
      name: "read_file",
      fn: (filePath: GucciValue) => {
        if (typeof filePath !== "string")
          throw new Error("read_file() requires a string path");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, filePath);
          return fs.readFileSync(resolvedPath, "utf-8");
        } catch (e) {
          throw new Error(`read_file() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("write_file", {
      __callable: "builtin",
      name: "write_file",
      fn: (filePath: GucciValue, content: GucciValue) => {
        if (typeof filePath !== "string")
          throw new Error("write_file() requires a string path");
        if (typeof content !== "string")
          throw new Error("write_file() content must be a string");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, filePath);
          fs.writeFileSync(resolvedPath, content, "utf-8");
          return true;
        } catch (e) {
          throw new Error(`write_file() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("append_file", {
      __callable: "builtin",
      name: "append_file",
      fn: (filePath: GucciValue, content: GucciValue) => {
        if (typeof filePath !== "string")
          throw new Error("append_file() requires a string path");
        if (typeof content !== "string")
          throw new Error("append_file() content must be a string");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, filePath);
          fs.appendFileSync(resolvedPath, content, "utf-8");
          return true;
        } catch (e) {
          throw new Error(`append_file() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("file_exists", {
      __callable: "builtin",
      name: "file_exists",
      fn: (filePath: GucciValue) => {
        if (typeof filePath !== "string")
          throw new Error("file_exists() requires a string path");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, filePath);
          return fs.existsSync(resolvedPath);
        } catch {
          return false;
        }
      },
    });

    this.globalEnv.define("delete_file", {
      __callable: "builtin",
      name: "delete_file",
      fn: (filePath: GucciValue) => {
        if (typeof filePath !== "string")
          throw new Error("delete_file() requires a string path");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, filePath);
          fs.unlinkSync(resolvedPath);
          return true;
        } catch (e) {
          throw new Error(`delete_file() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("list_dir", {
      __callable: "builtin",
      name: "list_dir",
      fn: (dirPath: GucciValue = ".") => {
        if (typeof dirPath !== "string")
          throw new Error("list_dir() requires a string path");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, dirPath);
          return fs.readdirSync(resolvedPath);
        } catch (e) {
          throw new Error(`list_dir() error: ${(e as Error).message}`);
        }
      },
    });

    this.globalEnv.define("make_dir", {
      __callable: "builtin",
      name: "make_dir",
      fn: (dirPath: GucciValue) => {
        if (typeof dirPath !== "string")
          throw new Error("make_dir() requires a string path");
        try {
          const resolvedPath = path.resolve(this.currentFilePath, dirPath);
          fs.mkdirSync(resolvedPath, { recursive: true });
          return true;
        } catch (e) {
          throw new Error(`make_dir() error: ${(e as Error).message}`);
        }
      },
    });
  }

  // Helper to convert JS values to Gucci values (for JSON parsing)
  private jsToGucci(value: unknown): GucciValue {
    if (value === null) return null;
    if (typeof value === "number") return value;
    if (typeof value === "string") return value;
    if (typeof value === "boolean") return value;
    if (Array.isArray(value)) return value.map((v) => this.jsToGucci(v));
    if (typeof value === "object") {
      const obj: GucciStruct = { __type: "Object" };
      for (const [k, v] of Object.entries(value)) {
        obj[k] = this.jsToGucci(v);
      }
      return obj;
    }
    return null;
  }

  // Helper to convert Gucci values to JS values (for JSON stringify)
  private gucciToJs(value: GucciValue): unknown {
    if (value === null) return null;
    if (typeof value === "number") return value;
    if (typeof value === "string") return value;
    if (typeof value === "boolean") return value;
    if (Array.isArray(value)) return value.map((v) => this.gucciToJs(v));
    if (typeof value === "object") {
      if ("__callable" in value) return "<function>";
      const result: Record<string, unknown> = {};
      for (const [k, v] of Object.entries(value)) {
        if (k !== "__type") {
          result[k] = this.gucciToJs(v as GucciValue);
        }
      }
      return result;
    }
    return null;
  }

  async execute(program: AST.Program): Promise<GucciValue> {
    let result: GucciValue = null;

    for (const stmt of program.body) {
      result = await this.executeStatement(stmt, this.globalEnv);
    }

    return result;
  }

  private async executeStatement(
    stmt: AST.Statement,
    env: Environment,
  ): Promise<GucciValue> {
    switch (stmt.type) {
      case "VariableDeclaration":
        return this.executeVariableDeclaration(stmt, env);
      case "FunctionDeclaration":
        return this.executeFunctionDeclaration(stmt, env);
      case "StructDeclaration":
        return this.executeStructDeclaration(stmt);
      case "ClassDeclaration":
        return this.executeClassDeclaration(stmt, env);
      case "MethodDeclaration":
        return this.executeMethodDeclaration(stmt);
      case "IfStatement":
        return this.executeIfStatement(stmt, env);
      case "ForStatement":
        return this.executeForStatement(stmt, env);
      case "WhileStatement":
        return this.executeWhileStatement(stmt, env);
      case "DoWhileStatement":
        return this.executeDoWhileStatement(stmt, env);
      case "LoopStatement":
        return this.executeLoopStatement(stmt, env);
      case "MatchStatement":
        return this.executeMatchStatement(stmt, env);
      case "SwitchStatement":
        return this.executeSwitchStatement(stmt, env);
      case "TryStatement":
        return this.executeTryStatement(stmt, env);
      case "ThrowStatement":
        throw new GucciException(await this.evaluate(stmt.value, env));
      case "ReturnStatement":
        throw new ReturnValue(
          stmt.value ? await this.evaluate(stmt.value, env) : null,
        );
      case "BreakStatement":
        throw new BreakException();
      case "ContinueStatement":
        throw new ContinueException();
      case "ExpressionStatement":
        return this.evaluate(stmt.expression, env);
      case "ImportStatement":
        return this.executeImportStatement(stmt, env);
      case "PackageStatement":
        return this.executePackageStatement(stmt, env);
      case "FuseStatement":
        return this.executeFuseStatement(stmt, env);
      case "EnumDeclaration":
        return this.executeEnumDeclaration(stmt, env);
      default:
        throw new Error(
          `Unknown statement type: ${(stmt as AST.Statement).type}`,
        );
    }
  }

  private async executeVariableDeclaration(
    stmt: AST.VariableDeclaration,
    env: Environment,
  ): Promise<GucciValue> {
    const value = await this.evaluate(stmt.value, env);
    // If variable already exists in scope, update it instead of creating a new one
    if (env.has(stmt.name)) {
      env.set(stmt.name, value);
    } else {
      env.define(stmt.name, value);
    }
    return value;
  }

  private executeFunctionDeclaration(
    stmt: AST.FunctionDeclaration,
    env: Environment,
  ): GucciValue {
    const fn: GucciFunction = {
      __callable: "function",
      name: stmt.name,
      params: stmt.params,
      body: stmt.body,
      closure: env,
    };
    env.define(stmt.name, fn);
    return fn;
  }

  private executeStructDeclaration(stmt: AST.StructDeclaration): GucciValue {
    this.structDefs.set(stmt.name, stmt);
    return null;
  }

  private executeMethodDeclaration(stmt: AST.MethodDeclaration): GucciValue {
    if (!this.methodDefs.has(stmt.structName)) {
      this.methodDefs.set(stmt.structName, new Map());
    }
    this.methodDefs.get(stmt.structName)!.set(stmt.methodName, stmt);
    return null;
  }

  private async executeIfStatement(
    stmt: AST.IfStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const condition = await this.evaluate(stmt.condition, env);

    if (this.isTruthy(condition)) {
      return this.executeBlock(stmt.consequent, env);
    } else if (stmt.alternate) {
      if (Array.isArray(stmt.alternate)) {
        return this.executeBlock(stmt.alternate, env);
      } else {
        return this.executeIfStatement(stmt.alternate, env);
      }
    }

    return null;
  }

  private async executeForStatement(
    stmt: AST.ForStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const iterable = await this.evaluate(stmt.iterable, env);
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    const items = this.getIterableItems(iterable);

    for (const item of items) {
      localEnv.define(stmt.variable, item);

      try {
        result = await this.executeBlock(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    }

    return result;
  }

  private async executeLoopStatement(
    stmt: AST.LoopStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    while (true) {
      try {
        result = await this.executeBlock(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    }

    return result;
  }

  private async executeMatchStatement(
    stmt: AST.MatchStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const value = await this.evaluate(stmt.value, env);

    for (const matchCase of stmt.cases) {
      const pattern = await this.evaluate(matchCase.pattern, env);

      // Wildcard pattern
      if (
        matchCase.pattern.type === "Identifier" &&
        (matchCase.pattern as AST.Identifier).name === "_"
      ) {
        if (Array.isArray(matchCase.body)) {
          return this.executeBlock(matchCase.body, env);
        }
        return this.evaluate(matchCase.body, env);
      }

      // Match the pattern
      if (this.equals(value, pattern)) {
        if (Array.isArray(matchCase.body)) {
          return this.executeBlock(matchCase.body, env);
        }
        return this.evaluate(matchCase.body, env);
      }
    }

    return null;
  }

  private async executeWhileStatement(
    stmt: AST.WhileStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    while (this.isTruthy(await this.evaluate(stmt.condition, localEnv))) {
      try {
        result = await this.executeBlock(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    }

    return result;
  }

  private async executeDoWhileStatement(
    stmt: AST.DoWhileStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    do {
      try {
        result = await this.executeBlock(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    } while (this.isTruthy(await this.evaluate(stmt.condition, localEnv)));

    return result;
  }

  private async executeSwitchStatement(
    stmt: AST.SwitchStatement,
    env: Environment,
  ): Promise<GucciValue> {
    const value = await this.evaluate(stmt.value, env);
    let matched = false;
    let result: GucciValue = null;

    for (const switchCase of stmt.cases) {
      const caseValue = await this.evaluate(switchCase.value, env);

      if (matched || this.equals(value, caseValue)) {
        matched = true;
        try {
          result = await this.executeBlock(switchCase.body, env);
        } catch (e) {
          if (e instanceof BreakException) return result;
          throw e;
        }

        if (!switchCase.fallthrough) {
          break;
        }
      }
    }

    if (!matched && stmt.defaultCase) {
      try {
        result = await this.executeBlock(stmt.defaultCase, env);
      } catch (e) {
        if (e instanceof BreakException) return result;
        throw e;
      }
    }

    return result;
  }

  private async executeTryStatement(
    stmt: AST.TryStatement,
    env: Environment,
  ): Promise<GucciValue> {
    let result: GucciValue = null;

    try {
      result = await this.executeBlock(stmt.tryBlock, env);
    } catch (e) {
      if (e instanceof GucciException && stmt.catchBlock) {
        const catchEnv = new Environment(env);
        if (stmt.catchParam) {
          catchEnv.define(stmt.catchParam, e.value);
        }
        result = await this.executeBlock(stmt.catchBlock, catchEnv);
      } else if (
        e instanceof ReturnValue ||
        e instanceof BreakException ||
        e instanceof ContinueException
      ) {
        if (stmt.finallyBlock) {
          await this.executeBlock(stmt.finallyBlock, env);
        }
        throw e;
      } else if (stmt.catchBlock) {
        // Catch regular JS errors
        const catchEnv = new Environment(env);
        if (stmt.catchParam) {
          catchEnv.define(
            stmt.catchParam,
            e instanceof Error ? e.message : String(e),
          );
        }
        result = await this.executeBlock(stmt.catchBlock, catchEnv);
      } else {
        throw e;
      }
    }

    if (stmt.finallyBlock) {
      await this.executeBlock(stmt.finallyBlock, env);
    }

    return result;
  }

  private executeClassDeclaration(
    stmt: AST.ClassDeclaration,
    env: Environment,
  ): GucciValue {
    this.classDefs.set(stmt.name, stmt);

    // Also register it as a struct for compatibility
    const structDecl: AST.StructDeclaration = {
      type: "StructDeclaration",
      name: stmt.name,
      fields: stmt.fields,
      line: stmt.line,
    };
    this.structDefs.set(stmt.name, structDecl);

    // Register methods
    if (!this.methodDefs.has(stmt.name)) {
      this.methodDefs.set(stmt.name, new Map());
    }

    for (const method of stmt.methods) {
      this.methodDefs.get(stmt.name)!.set(method.methodName, method);
    }

    // Create constructor function
    const constructor: GucciBuiltin = {
      __callable: "builtin",
      name: stmt.name,
      fn: (...args: GucciValue[]) => {
        const instance: GucciStruct = { __type: stmt.name };

        // Collect all fields from inheritance chain
        const allFields: AST.StructField[] = [];
        let currentClass: AST.ClassDeclaration | undefined = stmt;
        while (currentClass) {
          // Add fields from current class (prepend to maintain inheritance order)
          allFields.unshift(...currentClass.fields);

          // Move to superclass
          if (
            currentClass.superClass &&
            this.classDefs.has(currentClass.superClass)
          ) {
            currentClass = this.classDefs.get(currentClass.superClass);
          } else {
            currentClass = undefined;
          }
        }

        // Initialize all fields from inheritance chain
        for (let i = 0; i < allFields.length && i < args.length; i++) {
          instance[allFields[i].name] = args[i];
        }

        // Register inherited methods if superclass exists
        if (stmt.superClass && this.classDefs.has(stmt.superClass)) {
          const superClass = this.classDefs.get(stmt.superClass)!;
          for (const method of superClass.methods) {
            if (!this.methodDefs.get(stmt.name)!.has(method.methodName)) {
              this.methodDefs.get(stmt.name)!.set(method.methodName, method);
            }
          }
        }

        return instance;
      },
    };

    env.define(stmt.name, constructor);
    return null;
  }

  private executeEnumDeclaration(
    stmt: AST.EnumDeclaration,
    env: Environment,
  ): GucciValue {
    // Store the enum definition
    this.enumDefs.set(stmt.name, stmt);

    // Create a namespace object for the enum
    const enumNamespace: GucciStruct = { __type: `Enum<${stmt.name}>` };

    // Create a constructor/matcher for each variant
    for (const variant of stmt.variants) {
      if (variant.data && variant.data.length > 0) {
        // Variant with associated data (algebraic data type)
        const variantConstructor: GucciBuiltin = {
          __callable: "builtin",
          name: `${stmt.name}.${variant.name}`,
          fn: (...args: GucciValue[]) => {
            const instance: GucciStruct = {
              __type: stmt.name,
              __variant: variant.name as unknown as GucciValue,
            };
            // Store each data field with numbered keys
            for (let i = 0; i < args.length; i++) {
              instance[`_${i}`] = args[i];
            }
            // Also provide a 'value' field for single-value variants
            if (args.length === 1) {
              instance.value = args[0];
            }
            // Provide a 'data' array containing all values
            instance.data = args as GucciValue[];
            return instance;
          },
        };
        enumNamespace[variant.name] = variantConstructor;
      } else {
        // Simple unit variant (no associated data)
        const unitVariant: GucciStruct = {
          __type: stmt.name,
          __variant: variant.name as unknown as GucciValue,
        };
        enumNamespace[variant.name] = unitVariant;
      }
    }

    // Define the enum namespace in the environment
    env.define(stmt.name, enumNamespace);

    return null;
  }

  private async executeImportStatement(
    stmt: AST.ImportStatement,
    env: Environment,
  ): Promise<GucciValue> {
    // Resolve the module path
    const moduleName = stmt.module;
    let modulePath: string;

    // Check if it's a relative or absolute path
    if (
      moduleName.startsWith("./") ||
      moduleName.startsWith("../") ||
      moduleName.startsWith("/")
    ) {
      modulePath = path.resolve(this.currentFilePath, moduleName);
    } else {
      // Look for module in current directory
      modulePath = path.resolve(this.currentFilePath, moduleName);
    }

    // Add .gucci extension if not present
    if (!modulePath.endsWith(".gucci")) {
      modulePath += ".gucci";
    }

    // Check cache first
    if (this.moduleCache.has(modulePath)) {
      const cachedModule = this.moduleCache.get(modulePath)!;
      const alias =
        stmt.alias ||
        moduleName
          .replace(/\.gucci$/, "")
          .split("/")
          .pop() ||
        moduleName;
      this.defineModuleExports(env, cachedModule, alias);
      return null;
    }

    // Read the file
    let source: string;
    try {
      source = fs.readFileSync(modulePath, "utf-8");
    } catch (e) {
      throw new Error(
        `Cannot import module '${moduleName}': File not found at ${modulePath}`,
      );
    }

    // Parse the file
    const lexer = new Lexer(source);
    const tokens = lexer.tokenize();
    const parser = new Parser(tokens);
    const ast = parser.parse();

    // Create a new environment for the module
    const moduleEnv = new Environment();

    // Copy builtins to module environment
    this.copyBuiltins(moduleEnv);

    // Save current file path and update for the module
    const previousFilePath = this.currentFilePath;
    this.currentFilePath = path.dirname(modulePath);

    // Execute the module
    for (const statement of ast.body) {
      await this.executeStatement(statement, moduleEnv);
    }

    // Restore current file path
    this.currentFilePath = previousFilePath;

    // Create module exports
    const moduleExports = new Map<string, GucciValue>();

    // Export all top-level definitions from the module environment
    for (const [name, value] of moduleEnv.values.entries()) {
      // Skip builtins
      if (!this.isBuiltinName(name)) {
        moduleExports.set(name, value);
      }
    }

    // Also export struct and class definitions
    for (const [name, def] of this.structDefs.entries()) {
      if (!moduleExports.has(name)) {
        // Create a constructor function for the struct
        moduleExports.set(name, this.createStructConstructor(name, def));
      }
    }

    const module: GucciModule = {
      __type: "module",
      name: moduleName,
      exports: moduleExports,
    };

    // Cache the module
    this.moduleCache.set(modulePath, module);

    // Define in calling environment
    const alias =
      stmt.alias ||
      moduleName
        .replace(/\.gucci$/, "")
        .split("/")
        .pop() ||
      moduleName;
    this.defineModuleExports(env, module, alias);

    return null;
  }

  private defineModuleExports(
    env: Environment,
    module: GucciModule,
    alias: string,
  ): void {
    // Create a struct-like object containing all exports
    const moduleObj: GucciStruct = { __type: "module" };
    for (const [name, value] of module.exports.entries()) {
      moduleObj[name] = value;
    }
    env.define(alias, moduleObj);
  }

  private copyBuiltins(env: Environment): void {
    const builtinNames = [
      "print",
      "input",
      "type",
      "len",
      "range",
      "push",
      "pop",
      "slice",
      "map",
      "filter",
      "reduce",
      "abs",
      "min",
      "max",
      "floor",
      "ceil",
      "round",
      "sqrt",
      "pow",
      "str",
      "num",
      "split",
      "join",
      "upper",
      "lower",
      "trim",
      "contains",
      "sleep",
      "time",
      "random",
      "randint",
      "sin",
      "cos",
      "tan",
      "asin",
      "acos",
      "atan",
      "atan2",
      "log",
      "log10",
      "exp",
      "PI",
      "E",
      "json_parse",
      "json_stringify",
      "assert",
      "now",
      "date",
      "date_format",
      "reverse",
      "sort",
      "find",
      "findIndex",
      "every",
      "some",
      "flat",
      "replace",
      "startsWith",
      "endsWith",
      "charAt",
      "repeat",
      "padStart",
      "padEnd",
      "keys",
      "values",
      "entries",
      "hasKey",
      "read_file",
      "write_file",
      "append_file",
      "file_exists",
      "delete_file",
      "list_dir",
      "make_dir",
    ];

    for (const name of builtinNames) {
      try {
        env.define(name, this.globalEnv.get(name));
      } catch {
        // Builtin not found, skip
      }
    }
  }

  private isBuiltinName(name: string): boolean {
    const builtinNames = new Set([
      "print",
      "input",
      "type",
      "len",
      "range",
      "push",
      "pop",
      "slice",
      "map",
      "filter",
      "reduce",
      "abs",
      "min",
      "max",
      "floor",
      "ceil",
      "round",
      "sqrt",
      "pow",
      "str",
      "num",
      "split",
      "join",
      "upper",
      "lower",
      "trim",
      "contains",
      "sleep",
      "time",
      "random",
      "randint",
      "sin",
      "cos",
      "tan",
      "asin",
      "acos",
      "atan",
      "atan2",
      "log",
      "log10",
      "exp",
      "PI",
      "E",
      "json_parse",
      "json_stringify",
      "assert",
      "now",
      "date",
      "date_format",
      "reverse",
      "sort",
      "find",
      "findIndex",
      "every",
      "some",
      "flat",
      "replace",
      "startsWith",
      "endsWith",
      "charAt",
      "repeat",
      "padStart",
      "padEnd",
      "keys",
      "values",
      "entries",
      "hasKey",
      "read_file",
      "write_file",
      "append_file",
      "file_exists",
      "delete_file",
      "list_dir",
      "make_dir",
    ]);
    return builtinNames.has(name);
  }

  private createStructConstructor(
    name: string,
    def: AST.StructDeclaration,
  ): GucciBuiltin {
    return {
      __callable: "builtin",
      name,
      fn: (...args: GucciValue[]) => {
        const instance: GucciStruct = { __type: name };
        for (let i = 0; i < def.fields.length && i < args.length; i++) {
          instance[def.fields[i].name] = args[i];
        }
        return instance;
      },
    };
  }

  private executePackageStatement(
    stmt: AST.PackageStatement,
    env: Environment,
  ): GucciValue {
    // Package management is simulated - in full implementation would fetch packages
    console.log(
      `[Package] ${stmt.ecosystem}:${stmt.packageName} as ${stmt.alias}`,
    );

    // Create a mock object for the package
    const mockPackage: GucciStruct = {
      __type: `${stmt.ecosystem}:${stmt.packageName}`,
    };

    env.define(stmt.alias, mockPackage);
    return null;
  }

  private executeFuseStatement(
    stmt: AST.FuseStatement,
    env: Environment,
  ): GucciValue {
    // Fusion is simulated - in full implementation would execute foreign code
    console.log(`[Fuse ${stmt.language}] ${stmt.code.substring(0, 50)}...`);
    return null;
  }

  private async executeBlock(
    statements: AST.Statement[],
    env: Environment,
  ): Promise<GucciValue> {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    for (const stmt of statements) {
      result = await this.executeStatement(stmt, localEnv);
    }

    return result;
  }

  private async evaluate(
    expr: AST.Expression,
    env: Environment,
  ): Promise<GucciValue> {
    switch (expr.type) {
      case "NumberLiteral":
        return expr.value;
      case "StringLiteral":
        return this.interpolateString(expr.value, env);
      case "BooleanLiteral":
        return expr.value;
      case "NullLiteral":
        return null;
      case "ArrayLiteral":
        return Promise.all(expr.elements.map((e) => this.evaluate(e, env)));
      case "ObjectLiteral":
        return this.evaluateObjectLiteral(expr, env);
      case "Identifier":
        return env.get(expr.name);
      case "BinaryExpression":
        return this.evaluateBinaryExpression(expr, env);
      case "UnaryExpression":
        return this.evaluateUnaryExpression(expr, env);
      case "UpdateExpression":
        return this.evaluateUpdateExpression(expr, env);
      case "CallExpression":
        return this.evaluateCallExpression(expr, env);
      case "NewExpression":
        return this.evaluateNewExpression(expr, env);
      case "MemberExpression":
        return this.evaluateMemberExpression(expr, env);
      case "IndexExpression":
        return this.evaluateIndexExpression(expr, env);
      case "AssignmentExpression":
        return this.evaluateAssignmentExpression(expr, env);
      case "RangeExpression":
        return this.evaluateRangeExpression(expr, env);
      case "StructInstantiation":
        return this.evaluateStructInstantiation(expr, env);
      case "LambdaExpression":
        return this.evaluateLambdaExpression(expr, env);
      case "TernaryExpression":
        return this.evaluateTernaryExpression(expr, env);
      case "NullCoalescing":
        return this.evaluateNullCoalescing(expr, env);
      case "TypeofExpression":
        return this.evaluateTypeofExpression(expr, env);
      case "InstanceofExpression":
        return this.evaluateInstanceofExpression(expr, env);
      default:
        throw new Error(
          `Unknown expression type: ${(expr as AST.Expression).type}`,
        );
    }
  }

  private async interpolateString(
    str: string,
    env: Environment,
  ): Promise<string> {
    // Handle string interpolation: "Hello {name}" or "Hello {self.name}"
    const regex = /\{([^}]+)\}/g;
    let result = str;
    let match;

    while ((match = regex.exec(str)) !== null) {
      const expression = match[1].trim();
      try {
        // Handle member access like self.name
        if (expression.includes(".")) {
          const parts = expression.split(".");
          let value: GucciValue = env.get(parts[0]);
          for (let i = 1; i < parts.length; i++) {
            if (
              typeof value === "object" &&
              value !== null &&
              !Array.isArray(value)
            ) {
              value = (value as GucciStruct)[parts[i]];
            } else {
              throw new Error(`Cannot access property ${parts[i]}`);
            }
          }
          result = result.replace(match[0], this.stringify(value));
        } else {
          const value = env.get(expression);
          result = result.replace(match[0], this.stringify(value));
        }
      } catch {
        // If variable not found, leave placeholder
      }
    }

    return result;
  }

  private async evaluateBinaryExpression(
    expr: AST.BinaryExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const left = await this.evaluate(expr.left, env);

    // Short-circuit evaluation for logical operators
    if (expr.operator === "and" || expr.operator === "&&") {
      if (!this.isTruthy(left)) return left;
      return this.evaluate(expr.right, env);
    }

    if (expr.operator === "or" || expr.operator === "||") {
      if (this.isTruthy(left)) return left;
      return this.evaluate(expr.right, env);
    }

    const right = await this.evaluate(expr.right, env);

    switch (expr.operator) {
      case "+":
        if (typeof left === "string" || typeof right === "string") {
          return this.stringify(left) + this.stringify(right);
        }
        if (typeof left === "number" && typeof right === "number") {
          return left + right;
        }
        throw new Error("Cannot add these types");
      case "-":
        if (typeof left === "number" && typeof right === "number") {
          return left - right;
        }
        throw new Error("Cannot subtract non-numbers");
      case "*":
        if (typeof left === "number" && typeof right === "number") {
          return left * right;
        }
        if (typeof left === "string" && typeof right === "number") {
          return left.repeat(right);
        }
        if (typeof left === "number" && typeof right === "string") {
          return right.repeat(left);
        }
        throw new Error("Cannot multiply these types");
      case "/":
        if (typeof left === "number" && typeof right === "number") {
          if (right === 0) throw new Error("Division by zero");
          return left / right;
        }
        throw new Error("Cannot divide non-numbers");
      case "%":
        if (typeof left === "number" && typeof right === "number") {
          return left % right;
        }
        throw new Error("Cannot modulo non-numbers");
      case "**":
        if (typeof left === "number" && typeof right === "number") {
          return Math.pow(left, right);
        }
        throw new Error("Cannot exponentiate non-numbers");
      case "==":
        return this.equals(left, right);
      case "!=":
        return !this.equals(left, right);
      case "<":
        if (typeof left === "number" && typeof right === "number") {
          return left < right;
        }
        if (typeof left === "string" && typeof right === "string") {
          return left < right;
        }
        throw new Error("Cannot compare these types");
      case "<=":
        if (typeof left === "number" && typeof right === "number") {
          return left <= right;
        }
        if (typeof left === "string" && typeof right === "string") {
          return left <= right;
        }
        throw new Error("Cannot compare these types");
      case ">":
        if (typeof left === "number" && typeof right === "number") {
          return left > right;
        }
        if (typeof left === "string" && typeof right === "string") {
          return left > right;
        }
        throw new Error("Cannot compare these types");
      case ">=":
        if (typeof left === "number" && typeof right === "number") {
          return left >= right;
        }
        if (typeof left === "string" && typeof right === "string") {
          return left >= right;
        }
        throw new Error("Cannot compare these types");
      // Bitwise operators
      case "&":
        if (typeof left === "number" && typeof right === "number") {
          return left & right;
        }
        throw new Error("Cannot perform bitwise AND on non-numbers");
      case "|":
        if (typeof left === "number" && typeof right === "number") {
          return left | right;
        }
        throw new Error("Cannot perform bitwise OR on non-numbers");
      case "^":
        if (typeof left === "number" && typeof right === "number") {
          return left ^ right;
        }
        throw new Error("Cannot perform bitwise XOR on non-numbers");
      case "<<":
        if (typeof left === "number" && typeof right === "number") {
          return left << right;
        }
        throw new Error("Cannot perform left shift on non-numbers");
      case ">>":
        if (typeof left === "number" && typeof right === "number") {
          return left >> right;
        }
        throw new Error("Cannot perform right shift on non-numbers");
      default:
        throw new Error(`Unknown operator: ${expr.operator}`);
    }
  }

  private async evaluateUnaryExpression(
    expr: AST.UnaryExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const operand = await this.evaluate(expr.operand, env);

    switch (expr.operator) {
      case "-":
        if (typeof operand !== "number") {
          throw new Error("Cannot negate non-number");
        }
        return -operand;
      case "!":
      case "not":
        return !this.isTruthy(operand);
      case "~":
        if (typeof operand !== "number") {
          throw new Error("Cannot perform bitwise NOT on non-number");
        }
        return ~operand;
      default:
        throw new Error(`Unknown unary operator: ${expr.operator}`);
    }
  }

  private async evaluateCallExpression(
    expr: AST.CallExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const callee = await this.evaluate(expr.callee, env);
    const args = await Promise.all(
      expr.arguments.map((arg) => this.evaluate(arg, env)),
    );

    return this.callFunction(callee, args, env);
  }

  private callFunction(
    callee: GucciValue,
    args: GucciValue[],
    env: Environment,
  ): GucciValue {
    if (!this.isCallable(callee)) {
      throw new Error(`Cannot call non-function: ${this.stringify(callee)}`);
    }

    if ((callee as GucciBuiltin).__callable === "builtin") {
      const builtin = callee as GucciBuiltin;
      const result = builtin.fn(...args);
      // Note: Async builtins (like sleep) are not fully supported in synchronous contexts.
      // In practice, most builtins are synchronous. Async operations should use
      // the async evaluate path. This is a known limitation.
      if (result instanceof Promise) {
        console.warn(
          `Warning: Async builtin '${builtin.name}' called in sync context`,
        );
        return null;
      }
      return result;
    }

    const fn = callee as GucciFunction;
    const localEnv = new Environment(fn.closure);

    // Bind arguments to parameters
    for (let i = 0; i < fn.params.length; i++) {
      localEnv.define(fn.params[i].name, args[i] ?? null);
    }

    try {
      if (Array.isArray(fn.body)) {
        // Execute multi-line function body
        let result: GucciValue = null;
        for (const stmt of fn.body) {
          result = this.executeStatementSync(stmt, localEnv);
        }
        return result;
      } else {
        // Execute single expression body
        return this.evaluateSync(fn.body, localEnv);
      }
    } catch (e) {
      if (e instanceof ReturnValue) {
        return e.value;
      }
      throw e;
    }
  }

  private executeStatementSync(
    stmt: AST.Statement,
    env: Environment,
  ): GucciValue {
    // Synchronous version for function calls
    switch (stmt.type) {
      case "VariableDeclaration":
        const value = this.evaluateSync(stmt.value, env);
        // If variable already exists in scope, update it instead of creating a new one
        if (env.has(stmt.name)) {
          env.set(stmt.name, value);
        } else {
          env.define(stmt.name, value);
        }
        return value;
      case "FunctionDeclaration":
        return this.executeFunctionDeclaration(stmt, env);
      case "IfStatement":
        return this.executeIfStatementSync(stmt, env);
      case "ForStatement":
        return this.executeForStatementSync(stmt, env);
      case "LoopStatement":
        return this.executeLoopStatementSync(stmt, env);
      case "ReturnStatement":
        throw new ReturnValue(
          stmt.value ? this.evaluateSync(stmt.value, env) : null,
        );
      case "BreakStatement":
        throw new BreakException();
      case "ContinueStatement":
        throw new ContinueException();
      case "ExpressionStatement":
        return this.evaluateSync(stmt.expression, env);
      default:
        throw new Error(`Unsupported statement in sync context: ${stmt.type}`);
    }
  }

  private executeIfStatementSync(
    stmt: AST.IfStatement,
    env: Environment,
  ): GucciValue {
    const condition = this.evaluateSync(stmt.condition, env);

    if (this.isTruthy(condition)) {
      return this.executeBlockSync(stmt.consequent, env);
    } else if (stmt.alternate) {
      if (Array.isArray(stmt.alternate)) {
        return this.executeBlockSync(stmt.alternate, env);
      } else {
        return this.executeIfStatementSync(stmt.alternate, env);
      }
    }

    return null;
  }

  private executeForStatementSync(
    stmt: AST.ForStatement,
    env: Environment,
  ): GucciValue {
    const iterable = this.evaluateSync(stmt.iterable, env);
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    const items = this.getIterableItems(iterable);

    for (const item of items) {
      localEnv.define(stmt.variable, item);

      try {
        result = this.executeBlockSync(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    }

    return result;
  }

  private executeLoopStatementSync(
    stmt: AST.LoopStatement,
    env: Environment,
  ): GucciValue {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    while (true) {
      try {
        result = this.executeBlockSync(stmt.body, localEnv);
      } catch (e) {
        if (e instanceof BreakException) break;
        if (e instanceof ContinueException) continue;
        throw e;
      }
    }

    return result;
  }

  private executeBlockSync(
    statements: AST.Statement[],
    env: Environment,
  ): GucciValue {
    const localEnv = new Environment(env);
    let result: GucciValue = null;

    for (const stmt of statements) {
      result = this.executeStatementSync(stmt, localEnv);
    }

    return result;
  }

  private evaluateSync(expr: AST.Expression, env: Environment): GucciValue {
    switch (expr.type) {
      case "NumberLiteral":
        return expr.value;
      case "StringLiteral":
        return this.interpolateStringSync(expr.value, env);
      case "BooleanLiteral":
        return expr.value;
      case "NullLiteral":
        return null;
      case "ArrayLiteral":
        return expr.elements.map((e) => this.evaluateSync(e, env));
      case "ObjectLiteral":
        return this.evaluateObjectLiteralSync(expr, env);
      case "Identifier":
        return env.get(expr.name);
      case "BinaryExpression":
        return this.evaluateBinaryExpressionSync(expr, env);
      case "UnaryExpression":
        return this.evaluateUnaryExpressionSync(expr, env);
      case "UpdateExpression":
        return this.evaluateUpdateExpressionSync(expr, env);
      case "CallExpression":
        return this.evaluateCallExpressionSync(expr, env);
      case "NewExpression":
        return this.evaluateNewExpressionSync(expr, env);
      case "MemberExpression":
        return this.evaluateMemberExpressionSync(expr, env);
      case "IndexExpression":
        return this.evaluateIndexExpressionSync(expr, env);
      case "RangeExpression":
        return this.evaluateRangeExpressionSync(expr, env);
      case "StructInstantiation":
        return this.evaluateStructInstantiationSync(expr, env);
      case "LambdaExpression":
        return this.evaluateLambdaExpressionSync(expr, env);
      case "TernaryExpression":
        return this.evaluateTernaryExpressionSync(expr, env);
      case "NullCoalescing":
        return this.evaluateNullCoalescingSync(expr, env);
      case "TypeofExpression":
        return this.evaluateTypeofExpressionSync(expr, env);
      case "InstanceofExpression":
        return this.evaluateInstanceofExpressionSync(expr, env);
      default:
        throw new Error(
          `Unknown expression type: ${(expr as AST.Expression).type}`,
        );
    }
  }

  private interpolateStringSync(str: string, env: Environment): string {
    const regex = /\{([^}]+)\}/g;
    let result = str;
    let match;

    while ((match = regex.exec(str)) !== null) {
      const expression = match[1].trim();
      try {
        // Handle member access like self.name
        if (expression.includes(".")) {
          const parts = expression.split(".");
          let value: GucciValue = env.get(parts[0]);
          for (let i = 1; i < parts.length; i++) {
            if (
              typeof value === "object" &&
              value !== null &&
              !Array.isArray(value)
            ) {
              value = (value as GucciStruct)[parts[i]];
            } else {
              throw new Error(`Cannot access property ${parts[i]}`);
            }
          }
          result = result.replace(match[0], this.stringify(value));
        } else {
          const value = env.get(expression);
          result = result.replace(match[0], this.stringify(value));
        }
      } catch {
        // If variable not found, leave placeholder
      }
    }

    return result;
  }

  private evaluateBinaryExpressionSync(
    expr: AST.BinaryExpression,
    env: Environment,
  ): GucciValue {
    const left = this.evaluateSync(expr.left, env);

    if (expr.operator === "and" || expr.operator === "&&") {
      if (!this.isTruthy(left)) return left;
      return this.evaluateSync(expr.right, env);
    }

    if (expr.operator === "or" || expr.operator === "||") {
      if (this.isTruthy(left)) return left;
      return this.evaluateSync(expr.right, env);
    }

    const right = this.evaluateSync(expr.right, env);

    switch (expr.operator) {
      case "+":
        if (typeof left === "string" || typeof right === "string") {
          return this.stringify(left) + this.stringify(right);
        }
        if (typeof left === "number" && typeof right === "number") {
          return left + right;
        }
        throw new Error("Cannot add these types");
      case "-":
        if (typeof left === "number" && typeof right === "number") {
          return left - right;
        }
        throw new Error("Cannot subtract non-numbers");
      case "*":
        if (typeof left === "number" && typeof right === "number") {
          return left * right;
        }
        if (typeof left === "string" && typeof right === "number") {
          return left.repeat(right);
        }
        if (typeof left === "number" && typeof right === "string") {
          return right.repeat(left);
        }
        throw new Error("Cannot multiply these types");
      case "/":
        if (typeof left === "number" && typeof right === "number") {
          if (right === 0) throw new Error("Division by zero");
          return left / right;
        }
        throw new Error("Cannot divide non-numbers");
      case "%":
        if (typeof left === "number" && typeof right === "number") {
          return left % right;
        }
        throw new Error("Cannot modulo non-numbers");
      case "**":
        if (typeof left === "number" && typeof right === "number") {
          return Math.pow(left, right);
        }
        throw new Error("Cannot exponentiate non-numbers");
      case "==":
        return this.equals(left, right);
      case "!=":
        return !this.equals(left, right);
      case "<":
        return (left as number) < (right as number);
      case "<=":
        return (left as number) <= (right as number);
      case ">":
        return (left as number) > (right as number);
      case ">=":
        return (left as number) >= (right as number);
      // Bitwise operators
      case "&":
        if (typeof left === "number" && typeof right === "number") {
          return left & right;
        }
        throw new Error("Cannot perform bitwise AND on non-numbers");
      case "|":
        if (typeof left === "number" && typeof right === "number") {
          return left | right;
        }
        throw new Error("Cannot perform bitwise OR on non-numbers");
      case "^":
        if (typeof left === "number" && typeof right === "number") {
          return left ^ right;
        }
        throw new Error("Cannot perform bitwise XOR on non-numbers");
      case "<<":
        if (typeof left === "number" && typeof right === "number") {
          return left << right;
        }
        throw new Error("Cannot perform left shift on non-numbers");
      case ">>":
        if (typeof left === "number" && typeof right === "number") {
          return left >> right;
        }
        throw new Error("Cannot perform right shift on non-numbers");
      default:
        throw new Error(`Unknown operator: ${expr.operator}`);
    }
  }

  private evaluateUnaryExpressionSync(
    expr: AST.UnaryExpression,
    env: Environment,
  ): GucciValue {
    const operand = this.evaluateSync(expr.operand, env);

    switch (expr.operator) {
      case "-":
        return -(operand as number);
      case "!":
      case "not":
        return !this.isTruthy(operand);
      case "~":
        if (typeof operand !== "number") {
          throw new Error("Cannot perform bitwise NOT on non-number");
        }
        return ~operand;
      default:
        throw new Error(`Unknown unary operator: ${expr.operator}`);
    }
  }

  private evaluateCallExpressionSync(
    expr: AST.CallExpression,
    env: Environment,
  ): GucciValue {
    const callee = this.evaluateSync(expr.callee, env);
    const args = expr.arguments.map((arg) => this.evaluateSync(arg, env));
    return this.callFunction(callee, args, env);
  }

  private async evaluateMemberExpression(
    expr: AST.MemberExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const object = await this.evaluate(expr.object, env);

    if (
      typeof object === "object" &&
      object !== null &&
      !Array.isArray(object)
    ) {
      // Check for method call
      const struct = object as GucciStruct;
      if (struct.__type && this.methodDefs.has(struct.__type)) {
        const methods = this.methodDefs.get(struct.__type)!;
        if (methods.has(expr.property)) {
          const method = methods.get(expr.property)!;
          // Create a closure that binds 'self' to the object
          const methodEnv = new Environment(env);
          methodEnv.define("self", object);

          const boundMethod: GucciFunction = {
            __callable: "function",
            name: expr.property,
            params: method.params.filter((p) => p.name !== "self"),
            body: method.body,
            closure: methodEnv,
          };

          // Auto-invoke if no parameters (other than self)
          if (boundMethod.params.length === 0) {
            return this.callFunction(boundMethod, [], env);
          }

          return boundMethod;
        }
      }

      // Property access
      if (expr.property in struct) {
        return struct[expr.property];
      }
    }

    throw new Error(
      `Cannot access property '${expr.property}' on ${this.stringify(object)}`,
    );
  }

  private evaluateMemberExpressionSync(
    expr: AST.MemberExpression,
    env: Environment,
  ): GucciValue {
    const object = this.evaluateSync(expr.object, env);

    if (
      typeof object === "object" &&
      object !== null &&
      !Array.isArray(object)
    ) {
      const struct = object as GucciStruct;

      // Check for method call
      if (struct.__type && this.methodDefs.has(struct.__type)) {
        const methods = this.methodDefs.get(struct.__type)!;
        if (methods.has(expr.property)) {
          const method = methods.get(expr.property)!;
          // Create a closure that binds 'self' to the object
          const methodEnv = new Environment(env);
          methodEnv.define("self", object);

          const boundMethod: GucciFunction = {
            __callable: "function",
            name: expr.property,
            params: method.params.filter((p) => p.name !== "self"),
            body: method.body,
            closure: methodEnv,
          };

          // Auto-invoke if no parameters (other than self)
          if (boundMethod.params.length === 0) {
            return this.callFunction(boundMethod, [], env);
          }

          return boundMethod;
        }
      }

      // Property access
      if (expr.property in struct) {
        return struct[expr.property];
      }
    }

    throw new Error(`Cannot access property '${expr.property}'`);
  }

  private async evaluateIndexExpression(
    expr: AST.IndexExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const object = await this.evaluate(expr.object, env);
    const index = await this.evaluate(expr.index, env);

    if (Array.isArray(object) && typeof index === "number") {
      return object[index] ?? null;
    }

    if (typeof object === "string" && typeof index === "number") {
      return object[index] ?? null;
    }

    throw new Error("Cannot index this type");
  }

  private evaluateIndexExpressionSync(
    expr: AST.IndexExpression,
    env: Environment,
  ): GucciValue {
    const object = this.evaluateSync(expr.object, env);
    const index = this.evaluateSync(expr.index, env);

    if (Array.isArray(object) && typeof index === "number") {
      return object[index] ?? null;
    }

    if (typeof object === "string" && typeof index === "number") {
      return object[index] ?? null;
    }

    throw new Error("Cannot index this type");
  }

  private async evaluateAssignmentExpression(
    expr: AST.AssignmentExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const value = await this.evaluate(expr.value, env);

    switch (expr.operator) {
      case "=":
        env.set(expr.name, value);
        break;
      case "+=": {
        const current = env.get(expr.name);
        if (typeof current === "number" && typeof value === "number") {
          env.set(expr.name, current + value);
        } else {
          env.set(expr.name, this.stringify(current) + this.stringify(value));
        }
        break;
      }
      case "-=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr - value);
        }
        break;
      }
      case "*=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr * value);
        }
        break;
      }
      case "/=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          if (value === 0) throw new Error("Division by zero");
          env.set(expr.name, curr / value);
        }
        break;
      }
      case "%=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr % value);
        }
        break;
      }
      case "**=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, Math.pow(curr, value));
        }
        break;
      }
      case "&=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr & value);
        }
        break;
      }
      case "|=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr | value);
        }
        break;
      }
      case "^=": {
        const curr = env.get(expr.name);
        if (typeof curr === "number" && typeof value === "number") {
          env.set(expr.name, curr ^ value);
        }
        break;
      }
    }

    return env.get(expr.name);
  }

  private async evaluateRangeExpression(
    expr: AST.RangeExpression,
    env: Environment,
  ): Promise<GucciRange> {
    const start = await this.evaluate(expr.start, env);
    const end = await this.evaluate(expr.end, env);

    if (typeof start !== "number" || typeof end !== "number") {
      throw new Error("Range requires numbers");
    }

    return { __type: "range", start, end };
  }

  private evaluateRangeExpressionSync(
    expr: AST.RangeExpression,
    env: Environment,
  ): GucciRange {
    const start = this.evaluateSync(expr.start, env);
    const end = this.evaluateSync(expr.end, env);

    if (typeof start !== "number" || typeof end !== "number") {
      throw new Error("Range requires numbers");
    }

    return { __type: "range", start, end };
  }

  private async evaluateStructInstantiation(
    expr: AST.StructInstantiation,
    env: Environment,
  ): Promise<GucciStruct> {
    const struct: GucciStruct = { __type: expr.structName };

    for (const field of expr.fields) {
      struct[field.name] = await this.evaluate(field.value, env);
    }

    return struct;
  }

  private evaluateStructInstantiationSync(
    expr: AST.StructInstantiation,
    env: Environment,
  ): GucciStruct {
    const struct: GucciStruct = { __type: expr.structName };

    for (const field of expr.fields) {
      struct[field.name] = this.evaluateSync(field.value, env);
    }

    return struct;
  }

  private evaluateLambdaExpression(
    expr: AST.LambdaExpression,
    env: Environment,
  ): GucciFunction {
    return {
      __callable: "function",
      name: "<lambda>",
      params: expr.params,
      body: expr.body,
      closure: env,
    };
  }

  private evaluateLambdaExpressionSync(
    expr: AST.LambdaExpression,
    env: Environment,
  ): GucciFunction {
    return {
      __callable: "function",
      name: "<lambda>",
      params: expr.params,
      body: expr.body,
      closure: env,
    };
  }

  private async evaluateTernaryExpression(
    expr: AST.TernaryExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const condition = await this.evaluate(expr.condition, env);

    if (this.isTruthy(condition)) {
      return this.evaluate(expr.consequent, env);
    } else {
      return this.evaluate(expr.alternate, env);
    }
  }

  private evaluateTernaryExpressionSync(
    expr: AST.TernaryExpression,
    env: Environment,
  ): GucciValue {
    const condition = this.evaluateSync(expr.condition, env);

    if (this.isTruthy(condition)) {
      return this.evaluateSync(expr.consequent, env);
    } else {
      return this.evaluateSync(expr.alternate, env);
    }
  }

  private evaluateObjectLiteralSync(
    expr: AST.ObjectLiteral,
    env: Environment,
  ): GucciStruct {
    const obj: GucciStruct = { __type: "Object" };
    for (const prop of expr.properties) {
      obj[prop.key] = this.evaluateSync(prop.value, env);
    }
    return obj;
  }

  private evaluateUpdateExpressionSync(
    expr: AST.UpdateExpression,
    env: Environment,
  ): GucciValue {
    if (expr.argument.type !== "Identifier") {
      throw new Error("Update expression requires an identifier");
    }

    const name = expr.argument.name;
    const currentValue = env.get(name);

    if (typeof currentValue !== "number") {
      throw new Error("Cannot increment/decrement non-number");
    }

    const newValue =
      expr.operator === "++" ? currentValue + 1 : currentValue - 1;
    env.set(name, newValue);

    return expr.prefix ? newValue : currentValue;
  }

  private evaluateNewExpressionSync(
    expr: AST.NewExpression,
    env: Environment,
  ): GucciValue {
    const callee = this.evaluateSync(expr.callee, env);
    const args = expr.arguments.map((arg) => this.evaluateSync(arg, env));

    if (this.isCallable(callee)) {
      return this.callFunction(callee, args, env);
    }

    throw new Error("Cannot construct non-callable");
  }

  private evaluateNullCoalescingSync(
    expr: AST.NullCoalescing,
    env: Environment,
  ): GucciValue {
    const left = this.evaluateSync(expr.left, env);

    if (left === null || left === undefined) {
      return this.evaluateSync(expr.right, env);
    }

    return left;
  }

  private evaluateTypeofExpressionSync(
    expr: AST.TypeofExpression,
    env: Environment,
  ): string {
    const value = this.evaluateSync(expr.argument, env);

    if (value === null) return "null";
    if (typeof value === "number") return "number";
    if (typeof value === "string") return "string";
    if (typeof value === "boolean") return "boolean";
    if (Array.isArray(value)) return "array";
    if (typeof value === "object" && "__callable" in value) return "function";
    if (typeof value === "object" && "__type" in value)
      return (value as GucciStruct).__type;
    return "object";
  }

  private evaluateInstanceofExpressionSync(
    expr: AST.InstanceofExpression,
    env: Environment,
  ): boolean {
    const left = this.evaluateSync(expr.left, env);

    if (typeof left === "object" && left !== null && "__type" in left) {
      if (expr.right.type === "Identifier") {
        const typeName = (expr.right as AST.Identifier).name;
        const leftType = (left as GucciStruct).__type;

        if (leftType === typeName) return true;

        let currentType = leftType;
        while (currentType && this.classDefs.has(currentType)) {
          const classDef = this.classDefs.get(currentType)!;
          if (classDef.superClass === typeName) return true;
          currentType = classDef.superClass || "";
        }
      }
    }

    return false;
  }

  private async evaluateObjectLiteral(
    expr: AST.ObjectLiteral,
    env: Environment,
  ): Promise<GucciStruct> {
    const obj: GucciStruct = { __type: "Object" };
    for (const prop of expr.properties) {
      obj[prop.key] = await this.evaluate(prop.value, env);
    }
    return obj;
  }

  private async evaluateUpdateExpression(
    expr: AST.UpdateExpression,
    env: Environment,
  ): Promise<GucciValue> {
    if (expr.argument.type !== "Identifier") {
      throw new Error("Update expression requires an identifier");
    }

    const name = expr.argument.name;
    const currentValue = env.get(name);

    if (typeof currentValue !== "number") {
      throw new Error("Cannot increment/decrement non-number");
    }

    const newValue =
      expr.operator === "++" ? currentValue + 1 : currentValue - 1;
    env.set(name, newValue);

    // Return old value for postfix, new value for prefix
    return expr.prefix ? newValue : currentValue;
  }

  private async evaluateNewExpression(
    expr: AST.NewExpression,
    env: Environment,
  ): Promise<GucciValue> {
    const callee = await this.evaluate(expr.callee, env);
    const args = await Promise.all(
      expr.arguments.map((arg) => this.evaluate(arg, env)),
    );

    if (this.isCallable(callee)) {
      return this.callFunction(callee, args, env);
    }

    throw new Error("Cannot construct non-callable");
  }

  private async evaluateNullCoalescing(
    expr: AST.NullCoalescing,
    env: Environment,
  ): Promise<GucciValue> {
    const left = await this.evaluate(expr.left, env);

    if (left === null || left === undefined) {
      return this.evaluate(expr.right, env);
    }

    return left;
  }

  private async evaluateTypeofExpression(
    expr: AST.TypeofExpression,
    env: Environment,
  ): Promise<string> {
    const value = await this.evaluate(expr.argument, env);

    if (value === null) return "null";
    if (typeof value === "number") return "number";
    if (typeof value === "string") return "string";
    if (typeof value === "boolean") return "boolean";
    if (Array.isArray(value)) return "array";
    if (typeof value === "object" && "__callable" in value) return "function";
    if (typeof value === "object" && "__type" in value)
      return (value as GucciStruct).__type;
    return "object";
  }

  private async evaluateInstanceofExpression(
    expr: AST.InstanceofExpression,
    env: Environment,
  ): Promise<boolean> {
    const left = await this.evaluate(expr.left, env);
    const right = await this.evaluate(expr.right, env);

    // Check if left is an instance of the type specified by right
    if (typeof left === "object" && left !== null && "__type" in left) {
      // Check if right is an identifier for a class name
      if (expr.right.type === "Identifier") {
        const typeName = (expr.right as AST.Identifier).name;
        const leftType = (left as GucciStruct).__type;

        // Direct match
        if (leftType === typeName) return true;

        // Check inheritance chain
        let currentType = leftType;
        while (currentType && this.classDefs.has(currentType)) {
          const classDef = this.classDefs.get(currentType)!;
          if (classDef.superClass === typeName) return true;
          currentType = classDef.superClass || "";
        }
      }
    }

    return false;
  }

  // Utility methods
  private getIterableItems(value: GucciValue): GucciValue[] {
    if (Array.isArray(value)) return value;

    if (typeof value === "string") {
      return value.split("");
    }

    if (
      typeof value === "object" &&
      value !== null &&
      (value as GucciRange).__type === "range"
    ) {
      const range = value as GucciRange;
      const items: number[] = [];
      for (let i = range.start; i < range.end; i++) {
        items.push(i);
      }
      return items;
    }

    throw new Error(`Cannot iterate over ${this.stringify(value)}`);
  }

  private isCallable(value: GucciValue): boolean {
    return (
      typeof value === "object" &&
      value !== null &&
      "__callable" in value &&
      ((value as GucciFunction).__callable === "function" ||
        (value as GucciBuiltin).__callable === "builtin")
    );
  }

  private isTruthy(value: GucciValue): boolean {
    if (value === null) return false;
    if (typeof value === "boolean") return value;
    if (typeof value === "number") return value !== 0;
    if (typeof value === "string") return value.length > 0;
    if (Array.isArray(value)) return value.length > 0;
    return true;
  }

  private equals(a: GucciValue, b: GucciValue): boolean {
    if (a === b) return true;
    if (typeof a !== typeof b) return false;

    if (Array.isArray(a) && Array.isArray(b)) {
      if (a.length !== b.length) return false;
      return a.every((item, i) => this.equals(item, b[i]));
    }

    if (
      typeof a === "object" &&
      typeof b === "object" &&
      a !== null &&
      b !== null
    ) {
      const aKeys = Object.keys(a);
      const bKeys = Object.keys(b);
      if (aKeys.length !== bKeys.length) return false;
      return aKeys.every((key) =>
        this.equals(
          (a as Record<string, GucciValue>)[key],
          (b as Record<string, GucciValue>)[key],
        ),
      );
    }

    return false;
  }

  private stringify(value: GucciValue): string {
    if (value === null) return "null";
    if (typeof value === "string") return value;
    if (typeof value === "number" || typeof value === "boolean")
      return String(value);
    if (Array.isArray(value)) {
      return "[" + value.map((v) => this.stringify(v)).join(", ") + "]";
    }
    if (typeof value === "object") {
      if ("__callable" in value)
        return `<function ${(value as GucciFunction).name}>`;
      if ("__type" in value) {
        const struct = value as GucciStruct;
        const fields = Object.entries(struct)
          .filter(([k]) => k !== "__type")
          .map(([k, v]) => `${k}: ${this.stringify(v)}`)
          .join(", ");
        return `${struct.__type} { ${fields} }`;
      }
    }
    return String(value);
  }
}
