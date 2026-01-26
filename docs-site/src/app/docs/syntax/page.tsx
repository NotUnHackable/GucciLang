import { CodeBlock } from '@/components/CodeBlock';
import { Code } from 'lucide-react';

export default function SyntaxPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Code className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Syntax Overview</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        GucciLang features an ultra-minimalist syntax designed to be clean, readable, and expressive.
      </p>

      <h2>Comments</h2>
      <p>Single-line comments start with <code>#</code>:</p>
      <CodeBlock code={`# This is a comment
print "Hello"  # Inline comment`} />

      <h2>Variables</h2>
      <p>Variables are declared with simple assignment. Types are inferred automatically:</p>
      <CodeBlock code={`# Numbers
age = 25
pi = 3.14159

# Strings
name = "GucciLang"
message = 'Single quotes work too'

# Booleans
active = true
disabled = false

# Null
empty = null

# Arrays
numbers = [1, 2, 3, 4, 5]
mixed = ["hello", 42, true]`} />

      <h2>String Interpolation</h2>
      <p>Embed expressions in strings using curly braces:</p>
      <CodeBlock code={`name = "World"
print "Hello, {name}!"

x = 10
y = 20
print "Sum: {x + y}"`} />

      <h2>Operators</h2>

      <h3>Arithmetic</h3>
      <CodeBlock code={`a + b   # Addition
a - b   # Subtraction
a * b   # Multiplication
a / b   # Division
a % b   # Modulo
a ** b  # Power`} />

      <h3>Comparison</h3>
      <CodeBlock code={`a == b  # Equal
a != b  # Not equal
a < b   # Less than
a <= b  # Less or equal
a > b   # Greater than
a >= b  # Greater or equal`} />

      <h3>Logical</h3>
      <CodeBlock code={`a and b  # Logical AND (also &&)
a or b   # Logical OR (also ||)
not a    # Logical NOT (also !)`} />

      <h3>Bitwise</h3>
      <CodeBlock code={`a & b   # AND
a | b   # OR
a ^ b   # XOR
~a      # NOT
a << n  # Left shift
a >> n  # Right shift`} />

      <h3>Special Operators</h3>
      <CodeBlock code={`# Ternary
result = condition ? value_if_true : value_if_false

# Null coalescing
name = userName ?? "Guest"

# Range
1..10   # Range from 1 to 9 (exclusive end)

# typeof
typeof 42        # "number"
typeof "hello"   # "string"`} />

      <h2>Conditionals</h2>

      <h3>If-Else</h3>
      <p>Blocks are defined by indentation:</p>
      <CodeBlock code={`if x > 10
  print "big"
else if x > 5
  print "medium"
else
  print "small"`} />

      <h3>Ternary Expression</h3>
      <CodeBlock code={`result = x > 0 ? "positive" : "negative"`} />

      <h2>Loops</h2>

      <h3>For Loop with Range</h3>
      <CodeBlock code={`# Print 1 to 10
for i in 1..11
  print i`} />

      <h3>For Loop with Collection</h3>
      <CodeBlock code={`colors = ["red", "green", "blue"]
for color in colors
  print color`} />

      <h3>While Loop</h3>
      <CodeBlock code={`x = 5
while x > 0
  print x
  x = x - 1`} />

      <h3>Do-While Loop</h3>
      <CodeBlock code={`do
  print "Runs at least once"
while false`} />

      <h3>Infinite Loop</h3>
      <CodeBlock code={`counter = 0
loop
  counter = counter + 1
  if counter >= 5
    break
  print counter`} />

      <h3>Break and Continue</h3>
      <CodeBlock code={`for i in 1..10
  if i == 5
    break      # Exit loop
  if i % 2 == 0
    continue   # Skip to next iteration
  print i`} />

      <h2>Switch Statement</h2>
      <CodeBlock code={`switch day
  case 1
    print "Monday"
  case 2
    print "Tuesday"
  case 3
    print "Wednesday"
  default
    print "Other day"`} />

      <h2>Pattern Matching</h2>
      <CodeBlock code={`match value
  0 -> "zero"
  1 -> "one"
  _ -> "other"  # Wildcard pattern`} />

      <h2>Try-Catch-Finally</h2>
      <CodeBlock code={`try
  risky_operation()
catch error
  print "Error: {error}"
finally
  print "Cleanup"`} />

      <h2>Arrays</h2>
      <CodeBlock code={`# Creating arrays
numbers = [1, 2, 3, 4, 5]
empty = []

# Accessing elements
first = numbers[0]
last = numbers[4]

# Modifying arrays
push(numbers, 6)     # Add to end
pop(numbers)         # Remove from end
len(numbers)         # Get length

# Slicing
slice(numbers, 1, 3)  # [2, 3]`} />

      <h2>Compound Assignment</h2>
      <CodeBlock code={`x = 10
x += 5   # x = x + 5
x -= 3   # x = x - 3
x *= 2   # x = x * 2
x /= 4   # x = x / 4
x %= 3   # x = x % 3
x **= 2  # x = x ** 2`} />

      <h2>Increment/Decrement</h2>
      <CodeBlock code={`x = 5
x++  # x = x + 1
x--  # x = x - 1`} />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Key Syntax Rules</h3>
        <ul className="mb-0">
          <li>Indentation defines blocks (like Python)</li>
          <li>No semicolons required</li>
          <li>No parentheses around conditions</li>
          <li>String interpolation with curly braces</li>
          <li>Types are inferred automatically</li>
        </ul>
      </div>
    </div>
  );
}
