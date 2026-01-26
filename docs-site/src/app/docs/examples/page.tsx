import { CodeBlock } from '@/components/CodeBlock';
import { FileCode } from 'lucide-react';

export default function ExamplesPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <FileCode className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Examples</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        Learn GucciLang through practical examples covering various programming patterns and use cases.
      </p>

      <h2>Hello World</h2>
      <p>The simplest GucciLang program:</p>
      <CodeBlock code={`# Hello World Example
print "Hello, World! 🔥"

# Variables
name = "GucciLang"
version = 1.0

print "Welcome to {name} v{version}!"

# Simple function
greet(who) = print "Hello, {who}!"

greet("Developer")`} showLineNumbers />

      <h2>FizzBuzz</h2>
      <p>The classic programming interview question:</p>
      <CodeBlock code={`# FizzBuzz in GucciLang
for i in 1..101
  if i % 15 == 0
    print "FizzBuzz"
  else if i % 3 == 0
    print "Fizz"
  else if i % 5 == 0
    print "Buzz"
  else
    print i`} showLineNumbers />

      <h2>Fibonacci Sequence</h2>
      <p>Multiple approaches to computing Fibonacci numbers:</p>
      <CodeBlock code={`# Recursive Fibonacci
fib_recursive(n) =
  if n <= 1
    return n
  else
    return fib_recursive(n - 1) + fib_recursive(n - 2)

# Iterative Fibonacci (more efficient)
fib_iterative(n) =
  if n <= 1
    return n
  a = 0
  b = 1
  for i in 2..n + 1
    temp = a + b
    a = b
    b = temp
  return b

# Generate sequence as array
fib_sequence(n) =
  if n <= 0
    return []
  if n == 1
    return [0]
  result = [0, 1]
  for i in 2..n
    push(result, result[i - 1] + result[i - 2])
  return result

# Test
print "First 15 Fibonacci numbers:"
print fib_sequence(15)

print ""
print "fib(20) = {fib_iterative(20)}"`} showLineNumbers />

      <h2>Factorial</h2>
      <CodeBlock code={`factorial(n) =
  if n <= 1
    return 1
  else
    return n * factorial(n - 1)

# Calculate factorials
for i in 1..11
  print "{i}! = {factorial(i)}"

# Output:
# 1! = 1
# 2! = 2
# 3! = 6
# 4! = 24
# 5! = 120
# ...`} showLineNumbers />

      <h2>Array Processing</h2>
      <CodeBlock code={`numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

# Filter even numbers
evens = filter(numbers, (x) x % 2 == 0)
print "Evens: {evens}"

# Square all numbers
squared = map(numbers, (x) x * x)
print "Squared: {squared}"

# Sum all numbers
total = reduce(numbers, (a, b) a + b, 0)
print "Sum: {total}"

# Chain operations: get sum of squares of even numbers
result = reduce(
  map(
    filter(numbers, (x) x % 2 == 0),
    (x) x * x
  ),
  (a, b) a + b,
  0
)
print "Sum of squares of evens: {result}"`} showLineNumbers />

      <h2>Prime Numbers</h2>
      <CodeBlock code={`is_prime(n) =
  if n < 2
    return false
  if n == 2
    return true
  if n % 2 == 0
    return false
  for i in 3..floor(sqrt(n)) + 1
    if n % i == 0
      return false
  return true

# Find primes up to 100
primes = filter(range(2, 101), (x) is_prime(x))
print "Primes up to 100:"
print primes

# Sieve of Eratosthenes (alternative approach)
sieve(limit) =
  is_prime_arr = []
  for i in 0..limit + 1
    push(is_prime_arr, true)
  
  is_prime_arr[0] = false
  is_prime_arr[1] = false
  
  for i in 2..floor(sqrt(limit)) + 1
    if is_prime_arr[i]
      j = i * i
      while j <= limit
        is_prime_arr[j] = false
        j = j + i
  
  result = []
  for i in 0..limit + 1
    if is_prime_arr[i]
      push(result, i)
  return result

print ""
print "Sieve method:"
print sieve(50)`} showLineNumbers />

      <h2>String Manipulation</h2>
      <CodeBlock code={`# Reverse a string
reverse_string(s) = reverse(s)

# Check if palindrome
is_palindrome(s) =
  cleaned = lower(trim(s))
  return cleaned == reverse(cleaned)

# Count words
count_words(s) = len(split(trim(s), " "))

# Capitalize first letter of each word
title_case(s) =
  words = split(s, " ")
  result = []
  for word in words
    if len(word) > 0
      first = upper(charAt(word, 0))
      rest = lower(slice(word, 1, len(word)))
      push(result, first + rest)
  return join(result, " ")

# Test
print reverse_string("hello")           # olleh
print is_palindrome("A man a plan a canal Panama")  # needs cleaning
print is_palindrome("racecar")          # true
print count_words("Hello World")        # 2
print title_case("hello world")         # Hello World`} showLineNumbers />

      <h2>Sorting Algorithms</h2>
      <CodeBlock code={`# Bubble Sort
bubble_sort(arr) =
  n = len(arr)
  result = slice(arr, 0, n)  # Copy array
  for i in 0..n
    for j in 0..n - i - 1
      if result[j] > result[j + 1]
        temp = result[j]
        result[j] = result[j + 1]
        result[j + 1] = temp
  return result

# Quick Sort
quick_sort(arr) =
  if len(arr) <= 1
    return arr
  pivot = arr[floor(len(arr) / 2)]
  left = filter(arr, (x) x < pivot)
  middle = filter(arr, (x) x == pivot)
  right = filter(arr, (x) x > pivot)
  return quick_sort(left) + middle + quick_sort(right)

# Test
unsorted = [64, 34, 25, 12, 22, 11, 90]
print "Original: {unsorted}"
print "Bubble sorted: {bubble_sort(unsorted)}"
print "Quick sorted: {quick_sort(unsorted)}"`} showLineNumbers />

      <h2>Data Structures</h2>

      <h3>Stack</h3>
      <CodeBlock code={`Stack { items Array }

Stack.new() = Stack { items [] }
Stack.push(self, item) =
  push(self.items, item)
  return self
Stack.pop(self) = pop(self.items)
Stack.peek(self) = self.items[len(self.items) - 1]
Stack.is_empty(self) = len(self.items) == 0
Stack.size(self) = len(self.items)

# Usage
stack = Stack.new()
stack.push(1)
stack.push(2)
stack.push(3)
print "Top: {stack.peek}"  # 3
print "Pop: {stack.pop}"   # 3
print "Size: {stack.size}" # 2`} showLineNumbers />

      <h3>Queue</h3>
      <CodeBlock code={`Queue { items Array }

Queue.new() = Queue { items [] }
Queue.enqueue(self, item) =
  push(self.items, item)
  return self
Queue.dequeue(self) =
  if len(self.items) == 0
    return null
  item = self.items[0]
  self.items = slice(self.items, 1, len(self.items))
  return item
Queue.front(self) = self.items[0]
Queue.is_empty(self) = len(self.items) == 0
Queue.size(self) = len(self.items)

# Usage
queue = Queue.new()
queue.enqueue("first")
queue.enqueue("second")
queue.enqueue("third")
print "Front: {queue.front}"    # first
print "Dequeue: {queue.dequeue}" # first
print "Size: {queue.size}"       # 2`} showLineNumbers />

      <h2>File Operations</h2>
      <CodeBlock code={`# Read and process a file
process_file(path) =
  if not file_exists(path)
    print "File not found: {path}"
    return null
  
  content = read_file(path)
  lines = split(content, "\\n")
  
  print "File has {len(lines)} lines"
  
  # Count non-empty lines
  non_empty = filter(lines, (line) len(trim(line)) > 0)
  print "Non-empty lines: {len(non_empty)}"
  
  return lines

# Write data to file
save_data(path, data) =
  content = json_stringify(data)
  write_file(path, content)
  print "Data saved to {path}"

# Example usage
data = { 
  name "Example"
  values [1, 2, 3, 4, 5]
  created time()
}
save_data("output.json", data)`} showLineNumbers />

      <h2>Calculator</h2>
      <CodeBlock code={`# Simple expression calculator
calculate(a, op, b) =
  if op == "+"
    return a + b
  else if op == "-"
    return a - b
  else if op == "*"
    return a * b
  else if op == "/"
    if b == 0
      print "Error: Division by zero"
      return null
    return a / b
  else if op == "^"
    return pow(a, b)
  else if op == "%"
    return a % b
  else
    print "Unknown operator: {op}"
    return null

# Test calculations
print "10 + 5 = {calculate(10, '+', 5)}"
print "10 - 5 = {calculate(10, '-', 5)}"
print "10 * 5 = {calculate(10, '*', 5)}"
print "10 / 5 = {calculate(10, '/', 5)}"
print "2 ^ 10 = {calculate(2, '^', 10)}"
print "17 % 5 = {calculate(17, '%', 5)}"`} showLineNumbers />

      <h2>Object-Oriented Example</h2>
      <CodeBlock code={`# Bank account system
Account { id Int owner String balance Int }

Account.deposit(self, amount) =
  if amount <= 0
    print "Invalid deposit amount"
    return self
  print "{self.owner} deposited {amount}"
  return Account { 
    id self.id 
    owner self.owner 
    balance self.balance + amount 
  }

Account.withdraw(self, amount) =
  if amount <= 0
    print "Invalid withdrawal amount"
    return self
  if amount > self.balance
    print "Insufficient funds"
    return self
  print "{self.owner} withdrew {amount}"
  return Account { 
    id self.id 
    owner self.owner 
    balance self.balance - amount 
  }

Account.display(self) =
  print "Account #{self.id}: {self.owner}"
  print "  Balance: {self.balance}"

# Create accounts
alice = Account { id 1 owner "Alice" balance 1000 }
bob = Account { id 2 owner "Bob" balance 500 }

# Transactions
alice = alice.deposit(500)
alice = alice.withdraw(200)
alice.display

bob = bob.deposit(100)
bob = bob.withdraw(1000)  # Should fail
bob.display`} showLineNumbers />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">More Examples</h3>
        <p className="mb-4">
          Check out the <code>examples/</code> directory in the GucciLang repository for more:
        </p>
        <ul className="mb-0">
          <li><code>hello.gucci</code> - Basic hello world</li>
          <li><code>fibonacci.gucci</code> - Fibonacci implementations</li>
          <li><code>control_flow.gucci</code> - Conditionals and loops</li>
          <li><code>structs.gucci</code> - Struct definitions and methods</li>
          <li><code>arrays.gucci</code> - Array operations</li>
          <li><code>sorting.gucci</code> - Sorting algorithms</li>
          <li><code>calculator.gucci</code> - Interactive calculator</li>
          <li><code>tictactoe.gucci</code> - Tic-tac-toe game</li>
        </ul>
      </div>
    </div>
  );
}
