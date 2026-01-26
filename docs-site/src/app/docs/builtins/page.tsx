import { CodeBlock } from '@/components/CodeBlock';
import { Puzzle } from 'lucide-react';

export default function BuiltinsPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Puzzle className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Built-in Functions</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        GucciLang comes with a rich set of built-in functions for common operations.
      </p>

      <h2>I/O Functions</h2>
      
      <h3><code>print(...args)</code></h3>
      <p>Print values to the console:</p>
      <CodeBlock code={`print "Hello, World!"
print "Value:", 42
print "Multiple", "values", "here"`} />

      <h3><code>input(prompt)</code></h3>
      <p>Read user input (limited in some environments):</p>
      <CodeBlock code={`name = input("Enter your name: ")
print "Hello, {name}!"`} />

      <h2>Type Operations</h2>

      <h3><code>type(value)</code></h3>
      <p>Get the type name of a value:</p>
      <CodeBlock code={`print type(42)        # Number
print type("hello")   # String
print type(true)      # Boolean
print type([1,2,3])   # Array
print type(null)      # null`} />

      <h3><code>typeof</code> operator</h3>
      <CodeBlock code={`typeof 42        # "number"
typeof "hello"   # "string"
typeof true      # "boolean"
typeof null      # "null"
typeof [1,2]     # "array"`} />

      <h3><code>str(value)</code></h3>
      <p>Convert a value to string:</p>
      <CodeBlock code={`str(42)      # "42"
str(true)    # "true"
str([1,2,3]) # "[1, 2, 3]"`} />

      <h3><code>num(value)</code></h3>
      <p>Convert a string to number:</p>
      <CodeBlock code={`num("42")     # 42
num("3.14")   # 3.14`} />

      <h2>Collection Functions</h2>

      <h3><code>len(x)</code></h3>
      <p>Get the length of a string or array:</p>
      <CodeBlock code={`len("hello")     # 5
len([1, 2, 3])   # 3`} />

      <h3><code>push(arr, item)</code></h3>
      <p>Add an item to the end of an array:</p>
      <CodeBlock code={`numbers = [1, 2, 3]
push(numbers, 4)
print numbers  # [1, 2, 3, 4]`} />

      <h3><code>pop(arr)</code></h3>
      <p>Remove and return the last item:</p>
      <CodeBlock code={`numbers = [1, 2, 3]
last = pop(numbers)
print last     # 3
print numbers  # [1, 2]`} />

      <h3><code>slice(arr, start, end)</code></h3>
      <p>Get a portion of an array or string:</p>
      <CodeBlock code={`arr = [1, 2, 3, 4, 5]
slice(arr, 1, 3)  # [2, 3]

str = "hello"
slice(str, 0, 2)  # "he"`} />

      <h3><code>map(arr, fn)</code></h3>
      <p>Transform each element:</p>
      <CodeBlock code={`numbers = [1, 2, 3, 4, 5]
doubled = map(numbers, (x) x * 2)
print doubled  # [2, 4, 6, 8, 10]`} />

      <h3><code>filter(arr, fn)</code></h3>
      <p>Keep elements matching a condition:</p>
      <CodeBlock code={`numbers = [1, 2, 3, 4, 5, 6]
evens = filter(numbers, (x) x % 2 == 0)
print evens  # [2, 4, 6]`} />

      <h3><code>reduce(arr, fn, initial)</code></h3>
      <p>Combine elements into a single value:</p>
      <CodeBlock code={`numbers = [1, 2, 3, 4, 5]
sum = reduce(numbers, (a, b) a + b, 0)
print sum  # 15`} />

      <h3><code>find(arr, fn)</code></h3>
      <p>Find the first matching element:</p>
      <CodeBlock code={`users = [
  { name "Alice" age 25 },
  { name "Bob" age 30 },
  { name "Charlie" age 35 }
]
adult = find(users, (u) u.age > 28)
print adult.name  # Bob`} />

      <h3><code>findIndex(arr, fn)</code></h3>
      <p>Find the index of the first match:</p>
      <CodeBlock code={`numbers = [1, 3, 5, 7, 9]
idx = findIndex(numbers, (x) x > 5)
print idx  # 3`} />

      <h3><code>every(arr, fn)</code></h3>
      <p>Check if all elements match:</p>
      <CodeBlock code={`numbers = [2, 4, 6, 8]
all_even = every(numbers, (x) x % 2 == 0)
print all_even  # true`} />

      <h3><code>some(arr, fn)</code></h3>
      <p>Check if any element matches:</p>
      <CodeBlock code={`numbers = [1, 3, 5, 6, 7]
has_even = some(numbers, (x) x % 2 == 0)
print has_even  # true`} />

      <h3><code>sort(arr)</code></h3>
      <p>Sort an array:</p>
      <CodeBlock code={`numbers = [3, 1, 4, 1, 5, 9, 2, 6]
sorted = sort(numbers)
print sorted  # [1, 1, 2, 3, 4, 5, 6, 9]`} />

      <h3><code>reverse(arr)</code></h3>
      <p>Reverse an array or string:</p>
      <CodeBlock code={`reverse([1, 2, 3])   # [3, 2, 1]
reverse("hello")     # "olleh"`} />

      <h3><code>flat(arr, depth)</code></h3>
      <p>Flatten nested arrays:</p>
      <CodeBlock code={`nested = [[1, 2], [3, [4, 5]]]
flat(nested, 1)  # [1, 2, 3, [4, 5]]
flat(nested, 2)  # [1, 2, 3, 4, 5]`} />

      <h3><code>contains(collection, item)</code></h3>
      <p>Check if an item exists:</p>
      <CodeBlock code={`contains([1, 2, 3], 2)    # true
contains("hello", "ell")  # true`} />

      <h2>Math Functions</h2>

      <h3>Basic Math</h3>
      <CodeBlock code={`abs(-5)       # 5
min(1, 2, 3)  # 1
max(1, 2, 3)  # 3
floor(3.7)    # 3
ceil(3.2)     # 4
round(3.5)    # 4
sqrt(16)      # 4
pow(2, 10)    # 1024`} />

      <h3>Trigonometry</h3>
      <CodeBlock code={`sin(0)        # 0
cos(0)        # 1
tan(0)        # 0
asin(0)       # 0
acos(1)       # 0
atan(0)       # 0
atan2(1, 1)   # 0.785... (PI/4)`} />

      <h3>Logarithms</h3>
      <CodeBlock code={`log(E)        # 1 (natural log)
log10(100)    # 2
exp(1)        # 2.718... (e^1)`} />

      <h3>Random Numbers</h3>
      <CodeBlock code={`random()         # 0.0 to 1.0
randint(1, 10)   # 1 to 10 inclusive`} />

      <h3>Constants</h3>
      <CodeBlock code={`PI  # 3.14159265358979
E   # 2.71828182845904`} />

      <h2>String Functions</h2>

      <CodeBlock code={`split("a,b,c", ",")       # ["a", "b", "c"]
join(["a", "b"], "-")     # "a-b"
upper("hello")            # "HELLO"
lower("HELLO")            # "hello"
trim("  hi  ")            # "hi"
replace("hello", "l", "L") # "heLLo"
startsWith("hello", "he") # true
endsWith("hello", "lo")   # true
charAt("hello", 1)        # "e"
repeat("ab", 3)           # "ababab"
padStart("5", 3, "0")     # "005"
padEnd("5", 3, "0")       # "500"`} />

      <h2>Object/Struct Functions</h2>

      <CodeBlock code={`obj = { name "Alice" age 30 }

keys(obj)         # ["name", "age"]
values(obj)       # ["Alice", 30]
entries(obj)      # [["name", "Alice"], ["age", 30]]
hasKey(obj, "name") # true`} />

      <h2>JSON Functions</h2>

      <CodeBlock code={`# Parse JSON string to object
data = json_parse('{"name": "Alice", "age": 30}')
print data.name  # Alice

# Convert object to JSON string
obj = { name "Bob" age 25 }
json = json_stringify(obj)
print json  # {"name":"Bob","age":25}`} />

      <h2>File I/O</h2>

      <CodeBlock code={`# Read file
content = read_file("data.txt")

# Write file
write_file("output.txt", "Hello, World!")

# Append to file
append_file("log.txt", "New line\\n")

# Check if file exists
if file_exists("config.json")
  print "Config found"

# Delete file
delete_file("temp.txt")

# List directory
files = list_dir("./src")
for file in files
  print file

# Create directory
make_dir("./output/data")`} />

      <h2>Date/Time Functions</h2>

      <CodeBlock code={`# Current timestamp (ms)
timestamp = time()
print timestamp

# Current date object
d = date()
print d.year
print d.month
print d.day
print d.hours
print d.minutes
print d.seconds

# Format timestamp
formatted = date_format(timestamp, "ISO")
print formatted`} />

      <h2>Utility Functions</h2>

      <h3><code>range(start, end)</code></h3>
      <CodeBlock code={`r = range(1, 5)
# Use in for loops
for i in range(0, 10)
  print i`} />

      <h3><code>assert(condition, message)</code></h3>
      <CodeBlock code={`x = 10
assert(x > 0, "x must be positive")

# Throws error if condition is false
assert(x < 0, "This will fail")`} />

      <h3><code>sleep(ms)</code></h3>
      <CodeBlock code={`print "Starting..."
sleep(1000)  # Wait 1 second
print "Done!"`} />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Quick Reference</h3>
        <div className="grid md:grid-cols-2 gap-4 text-sm">
          <div>
            <h4 className="font-semibold mb-2">I/O</h4>
            <code>print, input</code>
          </div>
          <div>
            <h4 className="font-semibold mb-2">Types</h4>
            <code>type, str, num</code>
          </div>
          <div>
            <h4 className="font-semibold mb-2">Collections</h4>
            <code>len, push, pop, slice, map, filter, reduce, sort, reverse</code>
          </div>
          <div>
            <h4 className="font-semibold mb-2">Math</h4>
            <code>abs, min, max, floor, ceil, round, sqrt, pow, sin, cos, random</code>
          </div>
          <div>
            <h4 className="font-semibold mb-2">Strings</h4>
            <code>split, join, upper, lower, trim, replace</code>
          </div>
          <div>
            <h4 className="font-semibold mb-2">Files</h4>
            <code>read_file, write_file, file_exists, list_dir</code>
          </div>
        </div>
      </div>
    </div>
  );
}
