import { CodeBlock } from '@/components/CodeBlock';
import { Layers } from 'lucide-react';

export default function ModulesPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Layers className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Modules</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        GucciLang provides a clean module system for organizing code across multiple files.
      </p>

      <h2>Importing Modules</h2>
      <p>Import other GucciLang files using the <code>import</code> statement:</p>
      <CodeBlock code={`# Import a local module
import "./utils" as utils

# Use exported functions
result = utils.helper(42)
utils.greet("World")`} />

      <h2>Module Exports</h2>
      <p>All top-level definitions in a module are automatically exported:</p>
      <CodeBlock code={`# utils.gucci

# Functions are exported
add(a, b) = a + b
multiply(a, b) = a * b

# Variables are exported
PI = 3.14159
VERSION = "1.0.0"

# Structs are exported
Point { x Int y Int }`} />

      <h2>Using Imported Modules</h2>
      <CodeBlock code={`# main.gucci
import "./utils" as utils

# Access functions
sum = utils.add(10, 20)
product = utils.multiply(5, 6)

# Access variables
print utils.PI
print utils.VERSION

# Use exported structs
p = utils.Point { x 10 y 20 }`} />

      <h2>Relative Imports</h2>
      <p>Use relative paths to import modules:</p>
      <CodeBlock code={`# Import from same directory
import "./sibling" as sibling

# Import from parent directory
import "../parent" as parent

# Import from subdirectory
import "./lib/helpers" as helpers`} />

      <h2>Project Structure</h2>
      <p>A well-organized GucciLang project might look like:</p>
      <CodeBlock code={`my-project/
├── main.gucci           # Entry point
├── config.gucci         # Configuration
├── lib/
│   ├── math.gucci       # Math utilities
│   ├── strings.gucci    # String utilities
│   └── collections.gucci
├── models/
│   ├── user.gucci
│   └── product.gucci
└── tests/
    ├── test_math.gucci
    └── test_user.gucci`} language="bash" />

      <h2>Example: Math Library</h2>

      <h3>math.gucci</h3>
      <CodeBlock code={`# math.gucci - Mathematical utilities

# Constants
PI = 3.14159265359
E = 2.71828182846
TAU = 6.28318530718

# Basic operations
square(x) = x * x
cube(x) = x * x * x

# Geometry
circle_area(r) = PI * r * r
circle_circumference(r) = 2 * PI * r

# Statistics
average(numbers) = 
  reduce(numbers, (a, b) a + b, 0) / len(numbers)

variance(numbers) =
  avg = average(numbers)
  squared_diffs = map(numbers, (x) (x - avg) ** 2)
  return average(squared_diffs)

# Number theory
is_even(n) = n % 2 == 0
is_odd(n) = n % 2 != 0
is_prime(n) =
  if n < 2
    return false
  for i in 2..floor(sqrt(n)) + 1
    if n % i == 0
      return false
  return true`} />

      <h3>main.gucci</h3>
      <CodeBlock code={`# main.gucci
import "./math" as math

print "Circle with radius 5:"
print "  Area: {math.circle_area(5)}"
print "  Circumference: {math.circle_circumference(5)}"

numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
print "Average: {math.average(numbers)}"

print "Primes up to 20:"
for i in 2..21
  if math.is_prime(i)
    print i`} />

      <h2>Example: User Model</h2>

      <h3>models/user.gucci</h3>
      <CodeBlock code={`# models/user.gucci

User { id Int name String email String active Boolean }

User.greet(self) = print "Hello, {self.name}!"

User.deactivate(self) = 
  User { id self.id name self.name email self.email active false }

User.is_valid_email(self) = 
  contains(self.email, "@") and contains(self.email, ".")

create_user(id, name, email) =
  User { id id name name email email active true }

validate_user(user) =
  if len(user.name) == 0
    return "Name is required"
  if not user.is_valid_email
    return "Invalid email"
  return "Valid"`} />

      <h3>main.gucci</h3>
      <CodeBlock code={`# main.gucci
import "./models/user" as user_module

# Create a new user
alice = user_module.create_user(1, "Alice", "alice@example.com")
alice.greet  # Hello, Alice!

# Validate
print user_module.validate_user(alice)  # Valid

# Deactivate
inactive = alice.deactivate
print inactive.active  # false`} />

      <h2>Universal Code Fusion (Preview)</h2>
      <p>GucciLang&apos;s future package manager will support importing from any ecosystem:</p>
      <CodeBlock code={`# Import from npm
pkg from npm 'lodash' as _
pkg from npm 'express' as express

# Import from PyPI
pkg from pypi 'numpy' as np
pkg from pypi 'pandas' as pd

# Import from Cargo
pkg from cargo 'serde' as serde
pkg from cargo 'tokio' as tokio

# Use them together!
app = express()
data = np.array([1, 2, 3, 4, 5])
sorted = _.sortBy(data)`} />

      <blockquote>
        <strong>Note:</strong> Universal package imports are currently in preview. 
        Full implementation requires embedded language runtimes.
      </blockquote>

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Module Best Practices</h3>
        <ul className="mb-0">
          <li>Keep modules focused on a single responsibility</li>
          <li>Use descriptive file and alias names</li>
          <li>Organize related modules in directories</li>
          <li>Export only what&apos;s needed for external use</li>
          <li>Document public functions with comments</li>
        </ul>
      </div>
    </div>
  );
}
