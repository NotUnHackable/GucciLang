import Link from "next/link";
import { CodeBlock } from "@/components/CodeBlock";
import {
  Flame,
  Zap,
  Puzzle,
  Globe,
  Palette,
  Package,
  ArrowRight,
  Terminal,
  Check,
  Sparkles,
} from "lucide-react";

const features = [
  {
    icon: <Zap className="w-6 h-6 text-orange-500" />,
    title: "Ultra-Minimalist Syntax",
    description:
      "The simplest syntax ever created. No semicolons, no braces for blocks, just clean indentation-based code.",
  },
  {
    icon: <Puzzle className="w-6 h-6 text-purple-500" />,
    title: "Universal Code Fusion",
    description:
      "Embed and execute code from any language inline - Python, Rust, JavaScript, and more.",
  },
  {
    icon: <Palette className="w-6 h-6 text-pink-500" />,
    title: "Dynamic Syntax Morphing",
    description:
      "Customize the language itself. Create DSLs and adapt syntax to match your domain.",
  },
  {
    icon: <Package className="w-6 h-6 text-blue-500" />,
    title: "Ecosystem-Agnostic PM",
    description:
      "One package manager for all ecosystems - npm, PyPI, Cargo, Maven, and more.",
  },
  {
    icon: <Globe className="w-6 h-6 text-green-500" />,
    title: "Module System",
    description:
      "Clean imports and exports across files. Organize your code with proper modularity.",
  },
  {
    icon: <Flame className="w-6 h-6 text-red-500" />,
    title: "Algebraic Data Types",
    description:
      "Powerful enums with associated data. Pattern matching that feels natural.",
  },
];

const codeExample = `# Hello World in GucciLang
print "Hello, World! 🔥"

# Variables - type inference
name = "GucciLang"
version = 1.0

# Functions - clean and simple
greet(who) = print "Hello, {who}!"

# Control flow
for i in 1..10
  if i % 2 == 0
    print "{i} is even"

# Structs with methods
User { name String age Int }
User.greet(self) = print "Hi, I'm {self.name}!"

alice = User { name "Alice" age 30 }
alice.greet`;

const comparisonCode = {
  python: `# Python - 3 lines
for i in range(10):
    print("Hello")`,
  javascript: `// JavaScript - 3 lines
for (let i = 0; i < 10; i++) {
    console.log("Hello");
}`,
  gucci: `# GucciLang - 2 lines
for i in 1..10
  print "Hello"`,
};

export default function Home() {
  return (
    <div className="min-h-screen overflow-hidden">
      {/* Hero Section */}
      <section className="relative pt-32 pb-20 lg:pt-48 lg:pb-32">
        <div className="absolute inset-0 bg-grid-pattern opacity-20" />
        <div className="absolute top-0 left-1/2 -translate-x-1/2 w-[1000px] h-[500px] bg-orange-500/20 blur-[120px] rounded-full opacity-30 pointer-events-none" />

        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10">
          <div className="text-center max-w-4xl mx-auto">
            <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-orange-500/10 border border-orange-500/20 text-orange-400 text-sm font-medium mb-8 animate-fade-in">
              <Sparkles className="w-4 h-4" />
              <span>The Future of Programming is Here</span>
            </div>

            <h1 className="text-6xl lg:text-8xl font-bold mb-8 tracking-tight leading-tight bg-gradient-to-b from-white via-white to-zinc-400 text-transparent bg-clip-text animate-fade-in [animation-delay:200ms]">
              Write less. <br />
              <span className="bg-gradient-to-r from-orange-400 to-red-500 text-transparent bg-clip-text">
                Fuse everything.
              </span>
            </h1>

            <p className="text-xl lg:text-2xl text-zinc-400 mb-10 max-w-2xl mx-auto leading-relaxed animate-fade-in [animation-delay:400ms]">
              The revolutionary programming language with ultra-minimalist
              syntax, universal code fusion, and an ecosystem-agnostic package
              manager.
            </p>

            <div className="flex flex-col sm:flex-row items-center justify-center gap-4 mb-16 animate-fade-in [animation-delay:600ms]">
              <Link
                href="/docs/getting-started"
                className="px-8 py-4 bg-orange-500 hover:bg-orange-600 text-white font-semibold rounded-xl flex items-center gap-2 transition-all hover:scale-105 shadow-lg shadow-orange-500/20"
              >
                Get Started
                <ArrowRight className="w-5 h-5" />
              </Link>
              <a
                href="https://github.com/NotUnHackable/GucciLang"
                target="_blank"
                rel="noopener noreferrer"
                className="px-8 py-4 bg-zinc-900 hover:bg-zinc-800 border border-zinc-800 text-zinc-300 hover:text-white font-semibold rounded-xl flex items-center gap-2 transition-all"
              >
                <Terminal className="w-5 h-5" />
                View on GitHub
              </a>
            </div>

            {/* Quick Install */}
            <div className="max-w-2xl mx-auto animate-fade-in [animation-delay:800ms]">
              <div className="glass rounded-xl p-4 font-mono text-sm flex items-center justify-between group cursor-pointer hover:border-orange-500/30 transition-colors">
                <div className="flex items-center gap-3 overflow-x-auto">
                  <span className="text-orange-500">$</span>
                  <span className="text-zinc-300 whitespace-nowrap">
                    curl -fsSL
                    https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh
                    | bash
                  </span>
                </div>
                <div className="opacity-0 group-hover:opacity-100 transition-opacity text-zinc-500">
                  <Terminal className="w-4 h-4" />
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Code Example Section */}
      <section className="py-24 relative">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="grid lg:grid-cols-2 gap-16 items-center">
            <div className="order-2 lg:order-1">
              <h2 className="text-3xl lg:text-5xl font-bold mb-6 text-white">
                Clean, Readable, <br />
                <span className="text-orange-500">Powerful</span>
              </h2>
              <p className="text-zinc-400 mb-8 text-lg leading-relaxed">
                GucciLang combines the best ideas from modern programming
                languages into one elegant, minimalist package. No boilerplate,
                no noise - just pure expression of your ideas.
              </p>
              <ul className="space-y-4">
                {[
                  "Indentation-based blocks",
                  "Type inference everywhere",
                  "String interpolation built-in",
                  "First-class functions",
                  "Pattern matching",
                  "Structs and classes",
                ].map((item, idx) => (
                  <li
                    key={idx}
                    className="flex items-center gap-3 text-zinc-300"
                  >
                    <div className="w-6 h-6 rounded-full bg-green-500/10 flex items-center justify-center">
                      <Check className="w-4 h-4 text-green-500" />
                    </div>
                    {item}
                  </li>
                ))}
              </ul>
            </div>
            <div className="order-1 lg:order-2 relative">
              <div className="absolute -inset-4 bg-gradient-to-r from-orange-500 to-purple-600 rounded-2xl opacity-20 blur-xl" />
              <CodeBlock
                code={codeExample}
                showLineNumbers
                title="example.gucci"
              />
            </div>
          </div>
        </div>
      </section>

      {/* Features Grid */}
      <section className="py-24 bg-zinc-900/30 border-y border-zinc-800/50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="text-center mb-16">
            <h2 className="text-3xl lg:text-5xl font-bold mb-6 text-white">
              Revolutionary Features
            </h2>
            <p className="text-zinc-400 text-lg max-w-2xl mx-auto">
              GucciLang isn&apos;t just another programming language - it&apos;s
              a paradigm shift in how we write and integrate code.
            </p>
          </div>

          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {features.map((feature, idx) => (
              <div
                key={idx}
                className="glass-card p-8 rounded-2xl hover:bg-zinc-800/50 transition-all hover:-translate-y-1 group"
              >
                <div className="w-12 h-12 rounded-xl bg-zinc-900 border border-zinc-800 flex items-center justify-center mb-6 group-hover:scale-110 transition-transform">
                  {feature.icon}
                </div>
                <h3 className="text-xl font-bold mb-3 text-white">
                  {feature.title}
                </h3>
                <p className="text-zinc-400 leading-relaxed">
                  {feature.description}
                </p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Comparison Section */}
      <section className="py-24">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="text-center mb-16">
            <h2 className="text-3xl lg:text-5xl font-bold mb-6 text-white">
              Less is More
            </h2>
            <p className="text-zinc-400 text-lg">
              See how GucciLang compares to other languages
            </p>
          </div>

          <div className="grid md:grid-cols-3 gap-8">
            <div className="opacity-60 hover:opacity-100 transition-opacity">
              <h4 className="text-zinc-400 mb-4 text-sm font-medium uppercase tracking-wider">
                Python
              </h4>
              <CodeBlock code={comparisonCode.python} language="python" />
            </div>
            <div className="opacity-60 hover:opacity-100 transition-opacity">
              <h4 className="text-zinc-400 mb-4 text-sm font-medium uppercase tracking-wider">
                JavaScript
              </h4>
              <CodeBlock
                code={comparisonCode.javascript}
                language="javascript"
              />
            </div>
            <div className="scale-105 transform">
              <h4 className="text-orange-500 mb-4 text-sm font-bold uppercase tracking-wider flex items-center gap-2">
                <Flame className="w-4 h-4" />
                GucciLang
              </h4>
              <div className="relative">
                <div className="absolute -inset-2 bg-orange-500/20 rounded-xl blur-lg" />
                <CodeBlock code={comparisonCode.gucci} />
              </div>
            </div>
          </div>

          <div className="mt-20 overflow-hidden rounded-2xl border border-zinc-800 bg-zinc-900/50">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-zinc-800 bg-zinc-900">
                  <th className="text-left py-4 px-6 text-zinc-400 font-medium">
                    Feature
                  </th>
                  <th className="text-center py-4 px-6 text-orange-500 font-bold bg-orange-500/5">
                    GucciLang
                  </th>
                  <th className="text-center py-4 px-6 text-zinc-500 font-medium">
                    Python
                  </th>
                  <th className="text-center py-4 px-6 text-zinc-500 font-medium">
                    JavaScript
                  </th>
                  <th className="text-center py-4 px-6 text-zinc-500 font-medium">
                    Rust
                  </th>
                </tr>
              </thead>
              <tbody className="text-zinc-300">
                {[
                  ["Syntax Simplicity", "10/10", "7/10", "6/10", "4/10"],
                  ["Type Inference", "✓", "~", "✗", "✓"],
                  ["Code Fusion", "✓", "✗", "✗", "✗"],
                  ["Universal Package Manager", "✓", "✗", "✗", "✗"],
                  ["Pattern Matching", "✓", "✓", "~", "✓"],
                ].map((row, idx) => (
                  <tr
                    key={idx}
                    className="border-b border-zinc-800/50 hover:bg-zinc-800/30 transition-colors"
                  >
                    <td className="py-4 px-6 font-medium">{row[0]}</td>
                    <td className="text-center py-4 px-6 text-green-400 font-bold bg-orange-500/5">
                      {row[1]}
                    </td>
                    <td className="text-center py-4 px-6 text-zinc-400">
                      {row[2]}
                    </td>
                    <td className="text-center py-4 px-6 text-zinc-400">
                      {row[3]}
                    </td>
                    <td className="text-center py-4 px-6 text-zinc-400">
                      {row[4]}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-24 relative overflow-hidden">
        <div className="absolute inset-0 bg-orange-500/5" />
        <div className="absolute bottom-0 left-1/2 -translate-x-1/2 w-[600px] h-[300px] bg-orange-500/20 blur-[100px] rounded-full pointer-events-none" />

        <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center relative z-10">
          <div className="inline-flex items-center justify-center w-20 h-20 rounded-3xl bg-gradient-to-br from-orange-500 to-red-600 shadow-lg shadow-orange-500/30 mb-8">
            <Flame className="w-10 h-10 text-white" />
          </div>
          <h2 className="text-4xl lg:text-5xl font-bold mb-6 text-white">
            Ready to Start Coding?
          </h2>
          <p className="text-zinc-400 text-xl mb-10 max-w-2xl mx-auto">
            Join the GucciLang revolution and experience the future of
            programming today.
          </p>
          <Link
            href="/docs/getting-started"
            className="inline-flex items-center gap-2 px-10 py-5 bg-white text-zinc-900 hover:bg-zinc-100 font-bold rounded-xl transition-all hover:scale-105 shadow-xl"
          >
            Read the Documentation
            <ArrowRight className="w-5 h-5" />
          </Link>
        </div>
      </section>
    </div>
  );
}
