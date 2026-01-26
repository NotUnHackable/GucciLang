# 🔥 GucciLang

**Write less. Fuse everything. Run fast.**

GucciLang is a revolutionary programming language featuring ultra-minimalist syntax, universal code fusion, and an ecosystem-agnostic package manager. Now implemented in Rust for maximum performance!

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![CI](https://github.com/NotUnHackable/GucciLang/actions/workflows/ci.yml/badge.svg)](https://github.com/NotUnHackable/GucciLang/actions/workflows/ci.yml)

## Features

- **🚀 Ultra-Minimalist Syntax** - The simplest syntax ever created
- **🔥 Universal Code Fusion** - Embed code from any language inline
- **⚡ Dynamic Syntax Morphing** - Customize the language itself
- **🌐 Ecosystem-Agnostic Package Manager** - One package manager for all ecosystems
- **🎨 Infinite Customizability** - Metaprogramming, custom operators, and DSLs
- **🦀 Rust-Powered** - Fast, safe, and cross-platform

## Quick Start

### One-Liner Installation (Linux/macOS)

```bash
curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
```

### Package Managers

#### Debian/Ubuntu (.deb)
```bash
# Download from releases
sudo dpkg -i guccilang_VERSION_amd64.deb
```

#### Fedora/RHEL (.rpm)
```bash
# Download from releases
sudo rpm -i guccilang-VERSION-1.x86_64.rpm
```

#### Arch Linux (AUR)
```bash
# Download PKGBUILD from releases
makepkg -si
```

#### Windows
Download `gucci-windows-x86_64.exe` from [releases](https://github.com/NotUnHackable/GucciLang/releases) and add to your PATH.

### Build from Source

```bash
# Clone the repository
git clone https://github.com/NotUnHackable/GucciLang.git
cd GucciLang/rust-src

# Build with Cargo
cargo build --release

# Install (optional)
cargo install --path .
```

### Usage

```bash
# Run a GucciLang file
gucci run examples/hello.gucci

# Start interactive REPL
gucci repl

# Initialize a new project
gucci init my-app

# Build to JavaScript
gucci build main.gucci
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
for i 1..10
  print i

# For loop with collection
for item collection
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

### Type Operations
- `type(value)` - Get type name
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

### String Operations
- `split(str, sep)` - Split string
- `join(arr, sep)` - Join array to string
- `upper(str)` - Convert to uppercase
- `lower(str)` - Convert to lowercase
- `trim(str)` - Remove whitespace

### Utility
- `time()` - Current timestamp in milliseconds
- `range(start, end)` - Create range object

## Examples

### Hello World

```gucci
print "Hello, World! 🔥"
```

### FizzBuzz

```gucci
for i 1..101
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

for i 1..11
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
├── rust-src/             # Rust implementation
│   ├── src/
│   │   ├── token.rs      # Token definitions
│   │   ├── lexer.rs      # Tokenizer
│   │   ├── ast.rs        # AST type definitions
│   │   ├── parser.rs     # Parser & AST builder
│   │   ├── interpreter.rs # Runtime interpreter
│   │   ├── lib.rs        # Library exports
│   │   └── main.rs       # CLI entry point
│   └── Cargo.toml        # Rust package config
├── src/                  # TypeScript reference implementation
├── examples/             # Example programs
├── tests/                # Test suite
├── install.sh            # One-liner installer
└── .github/workflows/    # CI/CD workflows
```

## Development

```bash
# Build the project
cd rust-src
cargo build --release

# Run tests
cargo test

# Run with debug output
cargo run -- run examples/hello.gucci --debug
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
- [x] **Rust rewrite for performance**
- [x] **Cross-platform installers (Windows, macOS, Linux)**
- [ ] Full type checker
- [ ] Python fusion (CPython embedding)
- [ ] JavaScript fusion (V8 embedding)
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
