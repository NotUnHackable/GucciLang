"use client";

import { useState } from "react";
import { CodeBlock } from "@/components/CodeBlock";
import { Play, RotateCcw, Copy } from "lucide-react";

const defaultCode = `# Welcome to the GucciLang Playground!
# Try editing this code and see the output

print "Hello, World! 🔥"

# Variables
name = "Developer"
age = 25

print "Welcome, {name}!"

# Functions
greet(who) = print "Hello, {who}!"
greet("GucciLang")

# Loops
for i in 1..6
  print "Count: {i}"

# Array operations
numbers = [1, 2, 3, 4, 5]
doubled = map(numbers, (x) x * 2)
print "Doubled: {doubled}"`;

const examplePrograms = [
  {
    name: "Hello World",
    code: `print "Hello, World! 🔥"

name = "GucciLang"
print "Welcome to {name}!"`,
  },
  {
    name: "FizzBuzz",
    code: `for i in 1..21
  if i % 15 == 0
    print "FizzBuzz"
  else if i % 3 == 0
    print "Fizz"
  else if i % 5 == 0
    print "Buzz"
  else
    print i`,
  },
  {
    name: "Fibonacci",
    code: `fib(n) =
  if n <= 1
    return n
  else
    return fib(n - 1) + fib(n - 2)

print "Fibonacci sequence:"
for i in 0..15
  print "fib({i}) = {fib(i)}"`,
  },
  {
    name: "Factorial",
    code: `factorial(n) =
  if n <= 1
    return 1
  else
    return n * factorial(n - 1)

for i in 1..11
  print "{i}! = {factorial(i)}"`,
  },
  {
    name: "Array Operations",
    code: `numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

# Filter evens
evens = filter(numbers, (x) x % 2 == 0)
print "Evens: {evens}"

# Square all
squared = map(numbers, (x) x * x)
print "Squared: {squared}"

# Sum
total = reduce(numbers, (a, b) a + b, 0)
print "Sum: {total}"`,
  },
  {
    name: "Structs",
    code: `Person { name String age Int }

Person.greet(self) = print "Hi, I'm {self.name}!"
Person.is_adult(self) = self.age >= 18

alice = Person { name "Alice" age 30 }
bob = Person { name "Bob" age 17 }

alice.greet
print "Is Alice adult? {alice.is_adult}"

bob.greet
print "Is Bob adult? {bob.is_adult}"`,
  },
];

export default function PlaygroundPage() {
  const [code, setCode] = useState(defaultCode);
  const [output, setOutput] = useState<string[]>([]);

  const runCode = () => {
    // Simulated output - in a real implementation, this would call the interpreter
    setOutput([
      "🔥 GucciLang Playground",
      "",
      "Note: This is a demo playground. For full execution,",
      "install GucciLang locally and run your code with:",
      "",
      "  gucci your-file.gucci",
      "",
      "---",
      "",
      "Your code preview:",
      ...code
        .split("\n")
        .slice(0, 10)
        .map((line) => `> ${line}`),
      code.split("\n").length > 10 ? "> ..." : "",
    ]);
  };

  const resetCode = () => {
    setCode(defaultCode);
    setOutput([]);
  };

  const copyCode = () => {
    navigator.clipboard.writeText(code);
  };

  const loadExample = (exampleCode: string) => {
    setCode(exampleCode);
    setOutput([]);
  };

  return (
    <div className="min-h-screen bg-slate-950 pt-8">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="mb-8">
          <h1 className="text-3xl font-bold mb-2">Playground</h1>
          <p className="text-slate-400">
            Experiment with GucciLang code. For full execution, install
            GucciLang locally.
          </p>
        </div>

        {/* Example Selector */}
        <div className="mb-6">
          <label className="text-sm text-slate-400 mb-2 block">
            Load Example:
          </label>
          <div className="flex flex-wrap gap-2">
            {examplePrograms.map((example, idx) => (
              <button
                key={idx}
                onClick={() => loadExample(example.code)}
                className="px-3 py-1 text-sm bg-slate-800 hover:bg-slate-700 text-slate-300 rounded-lg transition-colors"
              >
                {example.name}
              </button>
            ))}
          </div>
        </div>

        <div className="grid lg:grid-cols-2 gap-6">
          {/* Editor */}
          <div className="bg-slate-900 border border-slate-800 rounded-xl overflow-hidden">
            <div className="flex items-center justify-between px-4 py-2 bg-slate-800/50 border-b border-slate-800">
              <span className="text-sm text-slate-400">editor.gucci</span>
              <div className="flex gap-2">
                <button
                  onClick={copyCode}
                  className="p-1.5 text-slate-400 hover:text-white transition-colors"
                  title="Copy code"
                >
                  <Copy className="w-4 h-4" />
                </button>
                <button
                  onClick={resetCode}
                  className="p-1.5 text-slate-400 hover:text-white transition-colors"
                  title="Reset"
                >
                  <RotateCcw className="w-4 h-4" />
                </button>
              </div>
            </div>
            <textarea
              value={code}
              onChange={(e) => setCode(e.target.value)}
              className="w-full h-96 p-4 bg-slate-900 text-slate-100 font-mono text-sm resize-none focus:outline-none"
              spellCheck={false}
            />
          </div>

          {/* Output */}
          <div className="bg-slate-900 border border-slate-800 rounded-xl overflow-hidden">
            <div className="flex items-center justify-between px-4 py-2 bg-slate-800/50 border-b border-slate-800">
              <span className="text-sm text-slate-400">Output</span>
              <button
                onClick={runCode}
                className="flex items-center gap-1.5 px-3 py-1 bg-orange-500 hover:bg-orange-600 text-white text-sm font-medium rounded-lg transition-colors"
              >
                <Play className="w-4 h-4" />
                Run
              </button>
            </div>
            <div className="h-96 p-4 overflow-y-auto font-mono text-sm">
              {output.length > 0 ? (
                output.map((line, idx) => (
                  <div key={idx} className="text-slate-300">
                    {line || "\u00A0"}
                  </div>
                ))
              ) : (
                <div className="text-slate-500">
                  Click &quot;Run&quot; to execute your code...
                </div>
              )}
            </div>
          </div>
        </div>

        {/* Code Preview */}
        <div className="mt-8">
          <h2 className="text-xl font-semibold mb-4">
            Syntax Highlighted Preview
          </h2>
          <CodeBlock code={code} showLineNumbers />
        </div>

        {/* Installation CTA */}
        <div className="mt-12 p-6 bg-gradient-to-r from-orange-500/10 to-amber-500/10 border border-orange-500/20 rounded-xl text-center">
          <h3 className="text-xl font-semibold mb-2">Want to run real code?</h3>
          <p className="text-slate-400 mb-4">
            Install GucciLang locally for full language features and execution.
          </p>
          <div className="bg-slate-900 rounded-lg p-3 font-mono text-sm max-w-2xl mx-auto">
            <span className="text-slate-500">$</span>
            <span className="text-slate-300 ml-2">
              curl -fsSL
              https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh
              | bash
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
