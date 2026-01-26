import { CodeBlock } from '@/components/CodeBlock';
import { Braces } from 'lucide-react';

export default function FunctionsPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Braces className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Functions</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        Functions in GucciLang are first-class citizens with a clean, minimal syntax.
      </p>

      <h2>Basic Functions</h2>
      
      <h3>Single Expression Functions</h3>
      <p>For simple functions that return a single expression:</p>
      <CodeBlock code={`# Function with one parameter
double(x) = x * 2

# Function with multiple parameters
add(a, b) = a + b

# No parameters
greet() = print "Hello!"`} />

      <h3>Multi-line Functions</h3>
      <p>For functions with multiple statements, use indentation:</p>
      <CodeBlock code={`factorial(n) =
  if n <= 1
    return 1
  else
    return n * factorial(n - 1)

# Calculate and print
result = factorial(5)
print "5! = {result}"`} />

      <h2>Return Values</h2>
      <p>Use <code>return</code> to explicitly return values:</p>
      <CodeBlock code={`max(a, b) =
  if a > b
    return a
  else
    return b

# Single expression functions implicitly return
square(x) = x * x  # Returns x * x`} />

      <h2>Calling Functions</h2>
      <CodeBlock code={`# With parentheses
result = add(10, 20)

# Functions with no arguments
greet()

# Chaining
result = double(add(5, 10))`} />

      <h2>Lambda Functions</h2>
      <p>Anonymous functions using arrow syntax:</p>
      <CodeBlock code={`# Single parameter
double = (x) x * 2

# Multiple parameters
add = (a, b) a + b

# Using lambdas with higher-order functions
numbers = [1, 2, 3, 4, 5]
doubled = map(numbers, (x) x * 2)
evens = filter(numbers, (x) x % 2 == 0)`} />

      <h2>Higher-Order Functions</h2>
      <p>Functions that take other functions as arguments:</p>
      <CodeBlock code={`# Custom higher-order function
apply_twice(f, x) = f(f(x))

double(x) = x * 2
result = apply_twice(double, 5)  # 20

# Using built-in higher-order functions
numbers = [1, 2, 3, 4, 5]

# Map - transform each element
squared = map(numbers, (x) x * x)
print squared  # [1, 4, 9, 16, 25]

# Filter - keep elements matching condition
evens = filter(numbers, (x) x % 2 == 0)
print evens  # [2, 4]

# Reduce - combine elements into single value
sum = reduce(numbers, (a, b) a + b, 0)
print sum  # 15`} />

      <h2>Closures</h2>
      <p>Functions capture variables from their enclosing scope:</p>
      <CodeBlock code={`make_counter() =
  count = 0
  increment() =
    count = count + 1
    return count
  return increment

counter = make_counter()
print counter()  # 1
print counter()  # 2
print counter()  # 3`} />

      <h2>Recursion</h2>
      <p>Functions can call themselves:</p>
      <CodeBlock code={`# Fibonacci sequence
fib(n) =
  if n <= 1
    return n
  else
    return fib(n - 1) + fib(n - 2)

for i in 0..10
  print "fib({i}) = {fib(i)}"

# Iterative Fibonacci (more efficient)
fib_iter(n) =
  if n <= 1
    return n
  a = 0
  b = 1
  for i in 2..n + 1
    temp = a + b
    a = b
    b = temp
  return b`} />

      <h2>Default Parameters</h2>
      <p>GucciLang supports functions with optional logic:</p>
      <CodeBlock code={`greet(name) =
  if name == null
    print "Hello, Guest!"
  else
    print "Hello, {name}!"

greet("Alice")  # Hello, Alice!
greet(null)     # Hello, Guest!`} />

      <h2>Function Examples</h2>

      <h3>Array Processing</h3>
      <CodeBlock code={`# Sum all numbers
sum_array(arr) = reduce(arr, (a, b) a + b, 0)

# Find maximum
max_array(arr) =
  if len(arr) == 0
    return null
  result = arr[0]
  for item in arr
    if item > result
      result = item
  return result

# Check if all positive
all_positive(arr) = every(arr, (x) x > 0)

numbers = [3, 1, 4, 1, 5, 9, 2, 6]
print sum_array(numbers)     # 31
print max_array(numbers)     # 9
print all_positive(numbers)  # true`} />

      <h3>String Functions</h3>
      <CodeBlock code={`# Reverse a string
reverse_string(s) = reverse(s)

# Count occurrences
count_char(s, c) =
  count = 0
  for char in split(s, "")
    if char == c
      count = count + 1
  return count

# Is palindrome
is_palindrome(s) = s == reverse(s)

print reverse_string("hello")     # olleh
print count_char("banana", "a")   # 3
print is_palindrome("radar")      # true`} />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Best Practices</h3>
        <ul className="mb-0">
          <li>Use descriptive function names</li>
          <li>Keep functions small and focused</li>
          <li>Use single-expression syntax for simple functions</li>
          <li>Prefer iteration over recursion for performance</li>
          <li>Use higher-order functions for data transformations</li>
        </ul>
      </div>
    </div>
  );
}
