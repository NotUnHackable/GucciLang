import { CodeBlock } from "@/components/CodeBlock";
import { Flame, Terminal, Check } from "lucide-react";

export default function GettingStarted() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Flame className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Getting Started</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        Welcome to GucciLang! This guide will help you get up and running in
        minutes.
      </p>

      <h2 id="installation">Installation</h2>

      <p>GucciLang can be installed with a single command on any platform.</p>

      <h3>Linux / macOS</h3>
      <p>Using curl (recommended):</p>
      <CodeBlock
        code={`curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash`}
        language="bash"
      />

      <p>Or using wget:</p>
      <CodeBlock
        code={`wget -qO- https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash`}
        language="bash"
      />

      <h3>Windows (PowerShell)</h3>
      <p>Run as Administrator:</p>
      <CodeBlock
        code={`irm https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.ps1 | iex`}
        language="powershell"
      />

      <h3>Manual Installation</h3>
      <p>If you prefer to install manually:</p>
      <CodeBlock
        code={`# Clone the repository
git clone https://github.com/NotUnHackable/GucciLang.git
cd GucciLang

# Install dependencies
npm install

# Build the project
npm run build

# Install globally
./install-local.sh`}
        language="bash"
      />

      <h2>Verify Installation</h2>
      <p>After installation, verify that GucciLang is working:</p>
      <CodeBlock
        code={`# Check if gucci is available
gucci --help

# Start the REPL
gucci repl`}
        language="bash"
      />

      <h2>Your First Program</h2>
      <p>
        Create a file called <code>hello.gucci</code>:
      </p>
      <CodeBlock
        code={`# hello.gucci - Your first GucciLang program

print "Hello, World! 🔥"

# Variables
name = "Developer"
print "Welcome, {name}!"

# A simple function
greet(who) = print "Hello, {who}!"

greet("GucciLang")`}
        showLineNumbers
      />

      <p>Run it with:</p>
      <CodeBlock code={`gucci hello.gucci`} language="bash" />

      <h2>Interactive REPL</h2>
      <p>
        GucciLang includes an interactive Read-Eval-Print Loop (REPL) for quick
        experimentation:
      </p>
      <CodeBlock
        code={`$ gucci repl
GucciLang REPL v1.0
Type 'exit' to quit

> x = 42
42
> print "The answer is {x}"
The answer is 42
> add(a, b) = a + b
<function>
> add(10, 20)
30`}
        language="bash"
      />

      <h2>Project Structure</h2>
      <p>A typical GucciLang project might look like:</p>
      <CodeBlock
        code={`my-project/
├── src/
│   ├── main.gucci      # Entry point
│   ├── utils.gucci     # Utility functions
│   └── models.gucci    # Data structures
├── tests/
│   └── test_main.gucci
└── README.md`}
        language="bash"
      />

      <h2>What&apos;s Next?</h2>
      <p>Now that you have GucciLang installed, explore these topics:</p>
      <ul>
        <li>
          <a href="/docs/syntax">Syntax Overview</a> - Learn the language basics
        </li>
        <li>
          <a href="/docs/functions">Functions</a> - Define and use functions
        </li>
        <li>
          <a href="/docs/classes">Classes & Structs</a> - Object-oriented
          programming
        </li>
        <li>
          <a href="/docs/builtins">Built-in Functions</a> - Available functions
        </li>
        <li>
          <a href="/docs/examples">Examples</a> - Real-world code examples
        </li>
      </ul>

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="flex items-center gap-2 text-orange-500 mt-0">
          <Terminal className="w-5 h-5" />
          Pro Tip
        </h3>
        <p className="mb-0">
          Install the GucciLang VS Code extension for syntax highlighting, code
          snippets, and a better development experience!
        </p>
      </div>
    </div>
  );
}
