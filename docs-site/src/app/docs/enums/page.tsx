import { CodeBlock } from '@/components/CodeBlock';
import { List } from 'lucide-react';

export default function EnumsPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <List className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Enums & Algebraic Data Types</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        GucciLang supports powerful enums with associated data, enabling algebraic data types 
        and pattern matching for expressive, type-safe code.
      </p>

      <h2>Simple Enums</h2>
      <p>Basic enums define a set of named values:</p>
      <CodeBlock code={`enum Color
  Red
  Green
  Blue

myColor = Color.Red
print myColor  # Red

# Use in conditionals
if myColor == Color.Red
  print "It's red!"`} />

      <h2>Enums with Associated Data</h2>
      <p>Enums can carry data with each variant, creating algebraic data types:</p>
      <CodeBlock code={`enum Result
  Ok(value)
  Err(message)

# Create success value
success = Result.Ok("Data loaded")
print success.value  # Data loaded

# Create error value
failure = Result.Err("File not found")
print failure.value  # File not found`} />

      <h2>Option Type</h2>
      <p>A common pattern for representing optional values:</p>
      <CodeBlock code={`enum Option
  Some(value)
  None

# Representing presence or absence of a value
maybeValue = Option.Some(42)
emptyValue = Option.None

# Check if value exists
if maybeValue.__variant == "Some"
  print "Got: {maybeValue.value}"
else
  print "No value"`} />

      <h2>Complex Variants</h2>
      <p>Variants can hold multiple pieces of data:</p>
      <CodeBlock code={`enum Shape
  Circle(radius)
  Rectangle(width, height)
  Triangle(a, b, c)

# Create shapes
circle = Shape.Circle(5)
rect = Shape.Rectangle(10, 20)
triangle = Shape.Triangle(3, 4, 5)

# Access data
print circle.data[0]  # 5 (radius)
print rect.data[0]    # 10 (width)
print rect.data[1]    # 20 (height)`} />

      <h2>Pattern Matching with Enums</h2>
      <p>Use match expressions to handle different enum variants:</p>
      <CodeBlock code={`enum Message
  Text(content)
  Image(url)
  Video(url, duration)

process_message(msg) =
  # Check variant type
  if msg.__variant == "Text"
    print "Text: {msg.value}"
  else if msg.__variant == "Image"
    print "Image at: {msg.value}"
  else if msg.__variant == "Video"
    print "Video: {msg.data[0]} ({msg.data[1]}s)"

# Usage
text = Message.Text("Hello!")
image = Message.Image("https://example.com/pic.jpg")
video = Message.Video("https://example.com/vid.mp4", 120)

process_message(text)   # Text: Hello!
process_message(image)  # Image at: https://example.com/pic.jpg
process_message(video)  # Video: https://example.com/vid.mp4 (120s)`} />

      <h2>Real-World Examples</h2>

      <h3>HTTP Response</h3>
      <CodeBlock code={`enum HttpResponse
  Ok(body)
  NotFound(path)
  ServerError(message)
  Redirect(url)

handle_response(response) =
  if response.__variant == "Ok"
    print "Success: {response.value}"
  else if response.__variant == "NotFound"
    print "404: {response.value} not found"
  else if response.__variant == "ServerError"
    print "500: {response.value}"
  else if response.__variant == "Redirect"
    print "Redirecting to {response.value}"

# Usage
ok = HttpResponse.Ok("{ data: 123 }")
notFound = HttpResponse.NotFound("/api/users/999")

handle_response(ok)        # Success: { data: 123 }
handle_response(notFound)  # 404: /api/users/999 not found`} />

      <h3>Binary Tree</h3>
      <CodeBlock code={`enum Tree
  Leaf(value)
  Node(left, value, right)

# Create a simple tree
#       5
#      / \\
#     3   7
#    / \\
#   1   4

leaf1 = Tree.Leaf(1)
leaf4 = Tree.Leaf(4)
leaf7 = Tree.Leaf(7)
node3 = Tree.Node(leaf1, 3, leaf4)
root = Tree.Node(node3, 5, leaf7)

# Calculate sum of tree
sum_tree(tree) =
  if tree.__variant == "Leaf"
    return tree.value
  else
    left_sum = sum_tree(tree.data[0])
    right_sum = sum_tree(tree.data[2])
    return left_sum + tree.data[1] + right_sum

print sum_tree(root)  # 20`} />

      <h3>State Machine</h3>
      <CodeBlock code={`enum ConnectionState
  Disconnected
  Connecting(attempts)
  Connected(socket_id)
  Error(message)

describe_state(state) =
  if state.__variant == "Disconnected"
    return "Not connected"
  else if state.__variant == "Connecting"
    return "Connecting... (attempt {state.value})"
  else if state.__variant == "Connected"
    return "Connected with socket {state.value}"
  else if state.__variant == "Error"
    return "Error: {state.value}"

# State transitions
state1 = ConnectionState.Disconnected
print describe_state(state1)  # Not connected

state2 = ConnectionState.Connecting(1)
print describe_state(state2)  # Connecting... (attempt 1)

state3 = ConnectionState.Connected("sock_123")
print describe_state(state3)  # Connected with socket sock_123`} />

      <h3>Expression Evaluator</h3>
      <CodeBlock code={`enum Expr
  Num(value)
  Add(left, right)
  Sub(left, right)
  Mul(left, right)

evaluate(expr) =
  if expr.__variant == "Num"
    return expr.value
  else if expr.__variant == "Add"
    return evaluate(expr.data[0]) + evaluate(expr.data[1])
  else if expr.__variant == "Sub"
    return evaluate(expr.data[0]) - evaluate(expr.data[1])
  else if expr.__variant == "Mul"
    return evaluate(expr.data[0]) * evaluate(expr.data[1])

# Build expression: (3 + 4) * 2
three = Expr.Num(3)
four = Expr.Num(4)
two = Expr.Num(2)
sum_expr = Expr.Add(three, four)
result = Expr.Mul(sum_expr, two)

print evaluate(result)  # 14`} />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Enum Properties</h3>
        <table className="w-full text-sm mt-4">
          <thead>
            <tr className="border-b border-slate-700">
              <th className="text-left py-2">Property</th>
              <th className="text-left py-2">Description</th>
            </tr>
          </thead>
          <tbody className="text-slate-300">
            <tr className="border-b border-slate-800/50">
              <td className="py-2"><code>__type</code></td>
              <td className="py-2">The enum type name</td>
            </tr>
            <tr className="border-b border-slate-800/50">
              <td className="py-2"><code>__variant</code></td>
              <td className="py-2">The variant name (e.g., &quot;Ok&quot;, &quot;Err&quot;)</td>
            </tr>
            <tr className="border-b border-slate-800/50">
              <td className="py-2"><code>value</code></td>
              <td className="py-2">First associated value (for single-value variants)</td>
            </tr>
            <tr>
              <td className="py-2"><code>data</code></td>
              <td className="py-2">Array of all associated values</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  );
}
