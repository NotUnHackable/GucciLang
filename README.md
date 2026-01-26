# 🔥 GucciLang

**Write less. Fuse everything. Run fast.**

GucciLang is a revolutionary programming language featuring ultra-minimalist syntax, universal code fusion, and an ecosystem-agnostic package manager.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![CI](https://github.com/NotUnHackable/GucciLang/actions/workflows/ci.yml/badge.svg)](https://github.com/NotUnHackable/GucciLang/actions/workflows/ci.yml)

## Features

- **🚀 Ultra-Minimalist Syntax** - The simplest syntax ever created
- **🔥 Universal Code Fusion** - Embed code from any language inline
- **⚡ Dynamic Syntax Morphing** - Customize the language itself
- **🌐 Ecosystem-Agnostic Package Manager** - One package manager for all ecosystems
- **🎨 Infinite Customizability** - Metaprogramming, custom operators, and DSLs
- **📦 Module System** - Import and export across files
- **🔢 Algebraic Data Types** - Enums with associated data

## Quick Start

### One-Liner Installation

#### Linux / macOS (Bash)

```bash
curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
```

Or with wget:
```bash
wget -qO- https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
```

#### Windows (PowerShell - Run as Administrator)

```powershell
irm https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.ps1 | iex
```

### Supported Systems

| OS | Package Manager / Method | One-Liner |
|----|-------------------------|-----------|
| **Debian/Ubuntu** | apt + curl | `curl -fsSL .../install.sh \| bash` |
| **Fedora/RHEL** | dnf + curl | `curl -fsSL .../install.sh \| bash` |
| **Arch Linux** | pacman + curl | `curl -fsSL .../install.sh \| bash` |
| **macOS** | Homebrew (auto-installed) | `curl -fsSL .../install.sh \| bash` |
| **Windows** | winget/choco/scoop | `irm .../install.ps1 \| iex` |

The installer automatically:
- Detects your OS and distribution
- Installs Node.js if not present
- Installs Git if not present  
- Downloads and builds GucciLang
- Adds `gucci` command to your PATH

### Manual Installation

#### Install from Source

```bash
# Clone the repository
git clone https://github.com/NotUnHackable/GucciLang.git
cd GucciLang

# Install dependencies
npm install

# Build
npm run build

# Run directly
node dist/cli.js examples/hello.gucci

# Or install globally
./install-local.sh
```

After running `install-local.sh`, the `gucci` command will be available globally.

### npm Global Install (Coming Soon)

```bash
npm install -g guccilang
```

### Usage

```bash
# Run a GucciLang file
gucci examples/hello.gucci

# Start interactive REPL
gucci repl

# Show help
gucci --help
```

## Syntax Overview

### Variables

```gucci
# Type inference - no declarations needed
x = 5
name = "Gucci"
active = true
numbers = [1, 2, 3, 4, 5]
```

### Functions

```gucci
# Single expression
add(a b) = a + b
multiply(x y) = x * y

# Multi-line with indentation
greet(name) =
  print "Hello, {name}!"
  print "Welcome to GucciLang!"
```

### Conditionals

```gucci
if x > 10
  print "big"
else if x > 5
  print "medium"
else
  print "small"

# Ternary
result = x > 0 ? "positive" : "negative"

# Null coalescing
name = userName ?? "Guest"
```

### Loops

```gucci
# For loop with range
for i in 1..10
  print i

# For loop with collection
for item in collection
  print item

# While loop
while x > 0
  print x
  x = x - 1

# Do-while loop
do
  print "At least once"
while false

# Infinite loop with break
loop
  if done break
```

### Switch Statement

```gucci
switch day
  case 1
    print "Monday"
  case 2
    print "Tuesday"
  default
    print "Other day"
```

### Try-Catch-Finally

```gucci
try
  throw "Error occurred"
catch error
  print "Caught: {error}"
finally
  print "Cleanup"
```

### Classes

```gucci
class Animal
  name String
  speak(self) = "..."

class Dog extends Animal
  speak(self) = "Woof!"

dog = Dog("Rex")
print dog.name
print dog.speak
```

### Structs

```gucci
# Define a struct
User { name String age Int }

# Create instance
bob = User { name "Bob" age 30 }

# Define methods
User.greet(self) = print "Hi, I'm {self.name}"

# Call method
bob.greet
```

### Enums (Algebraic Data Types)

```gucci
# Simple enum
enum Color
  Red
  Green
  Blue

myColor = Color.Red
print myColor

# Enum with associated data
enum Result
  Ok(value)
  Err(message)

success = Result.Ok("Data loaded")
print success.value

failure = Result.Err("File not found")
print failure.value

# Option type pattern
enum Option
  Some(value)
  None

maybeValue = Option.Some(42)
emptyValue = Option.None
```

### Modules and Imports

```gucci
# Import a module
import "./utils" as utils

# Use exported functions
result = utils.helper(42)

# In utils.gucci - all top-level definitions are exported
add(a, b) = a + b
multiply(a, b) = a * b
```

### Pattern Matching

```gucci
match value
  0 -> "zero"
  1 -> "one"
  _ -> "other"
```

### String Interpolation

```gucci
name = "World"
print "Hello, {name}!"
```

### Lambdas

```gucci
double = (x) x * 2
add = (a b) a + b

numbers = [1, 2, 3, 4, 5]
doubled = map(numbers, (x) x * 2)
```

### Operators

```gucci
# Bitwise operators
a & b    # AND
a | b    # OR
a ^ b    # XOR
~a       # NOT
a << n   # Left shift
a >> n   # Right shift

# typeof operator
typeof 42        # "number"
typeof "hello"   # "string"
typeof true      # "boolean"
typeof null      # "null"
typeof [1,2]     # "array"
```

## Built-in Functions

### I/O
- `print(...args)` - Print to console
- `input(prompt)` - Read user input (limited in some environments)

### File I/O
- `read_file(path)` - Read file contents as string
- `write_file(path, content)` - Write string to file
- `append_file(path, content)` - Append string to file
- `file_exists(path)` - Check if file exists
- `delete_file(path)` - Delete a file
- `list_dir(path)` - List directory contents
- `make_dir(path)` - Create directory (recursive)

### Type Operations
- `type(value)` - Get type name
- `typeof value` - Get type as string (operator)
- `str(value)` - Convert to string
- `num(value)` - Convert to number

### Collections
- `len(x)` - Get length of string or array
- `push(arr, item)` - Add item to array
- `pop(arr)` - Remove and return last item
- `slice(arr, start, end)` - Get slice of array/string
- `map(arr, fn)` - Transform each element
- `filter(arr, fn)` - Filter elements by predicate
- `reduce(arr, fn, initial)` - Reduce to single value
- `find(arr, fn)` - Find first matching element
- `findIndex(arr, fn)` - Find index of first match
- `every(arr, fn)` - Check if all elements match
- `some(arr, fn)` - Check if any element matches
- `sort(arr)` - Sort array
- `reverse(arr)` - Reverse array or string
- `flat(arr, depth)` - Flatten nested arrays
- `contains(collection, item)` - Check if item exists

### Math
- `abs(x)` - Absolute value
- `min(...)` - Minimum value
- `max(...)` - Maximum value
- `floor(x)` - Round down
- `ceil(x)` - Round up
- `round(x)` - Round to nearest
- `sqrt(x)` - Square root
- `pow(base, exp)` - Exponentiation
- `sin(x)`, `cos(x)`, `tan(x)` - Trigonometric functions
- `asin(x)`, `acos(x)`, `atan(x)` - Inverse trig
- `atan2(y, x)` - Two-argument arctangent
- `log(x)` - Natural logarithm
- `log10(x)` - Base-10 logarithm
- `exp(x)` - e^x
- `random()` - Random number 0-1
- `randint(min, max)` - Random integer in range
- `PI`, `E` - Mathematical constants

### String Operations
- `split(str, sep)` - Split string
- `join(arr, sep)` - Join array to string
- `upper(str)` - Convert to uppercase
- `lower(str)` - Convert to lowercase
- `trim(str)` - Remove whitespace
- `replace(str, search, replacement)` - Replace all occurrences
- `startsWith(str, prefix)` - Check string prefix
- `endsWith(str, suffix)` - Check string suffix
- `charAt(str, index)` - Get character at index
- `repeat(str, times)` - Repeat string
- `padStart(str, length, char)` - Pad string start
- `padEnd(str, length, char)` - Pad string end

### Object/Struct Operations
- `keys(obj)` - Get object keys
- `values(obj)` - Get object values
- `entries(obj)` - Get key-value pairs
- `hasKey(obj, key)` - Check if key exists

### JSON
- `json_parse(str)` - Parse JSON string
- `json_stringify(value)` - Convert to JSON string

### Date/Time
- `time()` - Current timestamp in milliseconds
- `now()` - Current timestamp
- `date()` - Current date as object
- `date_format(timestamp, format)` - Format timestamp

### Utility
- `range(start, end)` - Create range object
- `assert(condition, message)` - Assert condition is true
- `sleep(ms)` - Pause execution (async)

## Examples

### Hello World

```gucci
print "Hello, World! 🔥"
```

### FizzBuzz

```gucci
for i in 1..101
  if i % 15 == 0
    print "FizzBuzz"
  else if i % 3 == 0
    print "Fizz"
  else if i % 5 == 0
    print "Buzz"
  else
    print i
```

### Factorial

```gucci
factorial(n) =
  if n <= 1
    return 1
  else
    return n * factorial(n - 1)

for i in 1..11
  print "{i}! = " + str(factorial(i))
```

### Array Processing

```gucci
numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

# Get even numbers, square them
result = map(filter(numbers, (x) x % 2 == 0), (x) x * x)
print result  # [4, 16, 36, 64, 100]

# Sum all numbers
total = reduce(numbers, (a b) a + b, 0)
print "Sum: " + str(total)  # 55
```

## Universal Code Fusion (Preview)

GucciLang's killer feature is the ability to embed and execute code from any language:

```gucci
# Embed Python
fuse python {
  import numpy as np
  matrix = np.array([[1, 2], [3, 4]])
}

# Embed Rust for performance
fuse rust {
  fn fast_hash(input: &str) -> u64 {
    // ... native Rust code
  }
}

# Import from any ecosystem
pkg from npm 'express' as express
pkg from pypi 'numpy' as np
pkg from cargo 'serde' as serde
```

> **Note**: Universal Code Fusion is currently in preview. Full implementation requires embedded language runtimes.

## Project Structure

```
GucciLang/
├── src/                  # TypeScript implementation
│   ├── lexer.ts          # Tokenizer
│   ├── ast.ts            # AST type definitions
│   ├── parser.ts         # Parser & AST builder
│   ├── interpreter.ts    # Runtime interpreter
│   └── cli.ts            # CLI entry point
├── dist/                 # Compiled JavaScript
├── examples/             # Example programs
├── tests/                # Test suite
├── install.sh            # Unix installer (Linux/macOS)
├── install.ps1           # Windows PowerShell installer
├── package.json          # npm configuration
├── tsconfig.json         # TypeScript configuration
└── .github/workflows/    # CI/CD workflows
```

## Development

```bash
# Install dependencies
npm install

# Build the project
npm run build

# Run in development mode (watch)
npm run dev

# Run tests
npm test

# Run a file
node dist/cli.js examples/hello.gucci
```

## Comparison

| Feature | GucciLang | Python | JavaScript | Rust |
|---------|-----------|--------|------------|------|
| Syntax Simplicity | 10/10 | 7/10 | 6/10 | 4/10 |
| Type Inference | ✅ | ⚠️ | ❌ | ✅ |
| Indentation-based | ✅ | ✅ | ❌ | ❌ |
| String Interpolation | ✅ | ✅ | ✅ | ✅ |
| Pattern Matching | ✅ | ✅ | ⚠️ | ✅ |
| Code Fusion | ✅ | ❌ | ❌ | ❌ |

## Roadmap

- [x] Core language (lexer, parser, interpreter)
- [x] Basic type system with inference
- [x] Functions and closures
- [x] Structs and methods
- [x] Pattern matching
- [x] Array operations
- [x] CLI and REPL
- [x] Classes with inheritance
- [x] Enums and algebraic data types
- [x] Module system (import/export)
- [x] File I/O operations
- [x] Extended standard library (math, string, JSON, date)
- [x] **Cross-platform installers (Windows, macOS, Linux)**
- [ ] Full type checker
- [ ] Python fusion (embedded interpreter)
- [ ] JavaScript fusion (embedded V8)
- [ ] Ecosystem package manager
- [ ] LLVM backend for native compilation

## Philosophy

GucciLang is built on three principles:

1. **Minimalism**: Every character should earn its place
2. **Universality**: The best library is the one you need, regardless of language
3. **Speed**: Simplicity should never mean slowness

## License

MIT License - See [LICENSE](LICENSE) for details.

---

**Made with 🔥 by the GucciLang Team**
