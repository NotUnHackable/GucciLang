import Link from 'next/link';
import { CodeBlock } from '@/components/CodeBlock';
import { 
  Flame, 
  Zap, 
  Puzzle, 
  Globe, 
  Palette, 
  Package,
  ArrowRight,
  Terminal,
  Check
} from 'lucide-react';

const features = [
  {
    icon: <Zap className="w-8 h-8 text-orange-500" />,
    title: 'Ultra-Minimalist Syntax',
    description: 'The simplest syntax ever created. No semicolons, no braces for blocks, just clean indentation-based code.'
  },
  {
    icon: <Puzzle className="w-8 h-8 text-orange-500" />,
    title: 'Universal Code Fusion',
    description: 'Embed and execute code from any language inline - Python, Rust, JavaScript, and more.'
  },
  {
    icon: <Palette className="w-8 h-8 text-orange-500" />,
    title: 'Dynamic Syntax Morphing',
    description: 'Customize the language itself. Create DSLs and adapt syntax to match your domain.'
  },
  {
    icon: <Package className="w-8 h-8 text-orange-500" />,
    title: 'Ecosystem-Agnostic PM',
    description: 'One package manager for all ecosystems - npm, PyPI, Cargo, Maven, and more.'
  },
  {
    icon: <Globe className="w-8 h-8 text-orange-500" />,
    title: 'Module System',
    description: 'Clean imports and exports across files. Organize your code with proper modularity.'
  },
  {
    icon: <Flame className="w-8 h-8 text-orange-500" />,
    title: 'Algebraic Data Types',
    description: 'Powerful enums with associated data. Pattern matching that feels natural.'
  }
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
  print "Hello"`
};

export default function Home() {
  return (
    <div className="min-h-screen">
      {/* Hero Section */}
      <section className="relative overflow-hidden">
        <div className="absolute inset-0 bg-gradient-to-br from-orange-500/10 via-transparent to-purple-500/10" />
        <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,_var(--tw-gradient-stops))] from-orange-900/20 via-transparent to-transparent" />
        
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-24 lg:py-32 relative">
          <div className="text-center">
            <div className="flex items-center justify-center gap-3 mb-6">
              <Flame className="w-16 h-16 text-orange-500 animate-pulse" />
            </div>
            <h1 className="text-5xl lg:text-7xl font-bold mb-6 bg-gradient-to-r from-orange-500 via-amber-500 to-yellow-500 text-transparent bg-clip-text">
              GucciLang
            </h1>
            <p className="text-2xl lg:text-3xl text-slate-300 mb-4">
              Write less. Fuse everything. Run fast.
            </p>
            <p className="text-lg text-slate-400 max-w-2xl mx-auto mb-8">
              The revolutionary programming language with ultra-minimalist syntax, 
              universal code fusion, and an ecosystem-agnostic package manager.
            </p>
            
            <div className="flex flex-col sm:flex-row items-center justify-center gap-4 mb-12">
              <Link 
                href="/docs/getting-started"
                className="px-8 py-3 bg-orange-500 hover:bg-orange-600 text-white font-semibold rounded-lg flex items-center gap-2 transition-all hover:scale-105"
              >
                Get Started
                <ArrowRight className="w-5 h-5" />
              </Link>
              <a 
                href="https://github.com/AaryanParpani/GucciLang"
                target="_blank"
                rel="noopener noreferrer"
                className="px-8 py-3 border border-slate-700 hover:border-orange-500 text-slate-300 hover:text-white font-semibold rounded-lg flex items-center gap-2 transition-all"
              >
                <Terminal className="w-5 h-5" />
                View on GitHub
              </a>
            </div>

            {/* Quick Install */}
            <div className="max-w-2xl mx-auto">
              <div className="bg-slate-900/80 backdrop-blur border border-slate-800 rounded-lg p-4 font-mono text-sm">
                <span className="text-slate-500">$</span>
                <span className="text-slate-300 ml-2">
                  curl -fsSL https://raw.githubusercontent.com/AaryanParpani/GucciLang/main/install.sh | bash
                </span>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Code Example Section */}
      <section className="py-20 bg-slate-900/50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="grid lg:grid-cols-2 gap-12 items-center">
            <div>
              <h2 className="text-3xl lg:text-4xl font-bold mb-6">
                Clean, Readable, <span className="text-orange-500">Powerful</span>
              </h2>
              <p className="text-slate-400 mb-6 text-lg">
                GucciLang combines the best ideas from modern programming languages 
                into one elegant, minimalist package. No boilerplate, no noise - 
                just pure expression of your ideas.
              </p>
              <ul className="space-y-3">
                {[
                  'Indentation-based blocks',
                  'Type inference everywhere',
                  'String interpolation built-in',
                  'First-class functions',
                  'Pattern matching',
                  'Structs and classes'
                ].map((item, idx) => (
                  <li key={idx} className="flex items-center gap-3 text-slate-300">
                    <Check className="w-5 h-5 text-green-500" />
                    {item}
                  </li>
                ))}
              </ul>
            </div>
            <div>
              <CodeBlock code={codeExample} showLineNumbers />
            </div>
          </div>
        </div>
      </section>

      {/* Features Grid */}
      <section className="py-20">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="text-center mb-16">
            <h2 className="text-3xl lg:text-4xl font-bold mb-4">
              Revolutionary Features
            </h2>
            <p className="text-slate-400 text-lg max-w-2xl mx-auto">
              GucciLang isn&apos;t just another programming language - it&apos;s a paradigm shift 
              in how we write and integrate code.
            </p>
          </div>

          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-8">
            {features.map((feature, idx) => (
              <div 
                key={idx}
                className="bg-slate-900/50 border border-slate-800 rounded-xl p-6 hover:border-orange-500/50 transition-all hover:shadow-lg hover:shadow-orange-500/10"
              >
                <div className="mb-4">{feature.icon}</div>
                <h3 className="text-xl font-semibold mb-2">{feature.title}</h3>
                <p className="text-slate-400">{feature.description}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Comparison Section */}
      <section className="py-20 bg-slate-900/50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="text-center mb-12">
            <h2 className="text-3xl lg:text-4xl font-bold mb-4">
              Less is More
            </h2>
            <p className="text-slate-400 text-lg">
              See how GucciLang compares to other languages
            </p>
          </div>

          <div className="grid md:grid-cols-3 gap-6">
            <div>
              <h4 className="text-slate-400 mb-2 text-sm font-medium">Python</h4>
              <CodeBlock code={comparisonCode.python} language="python" />
            </div>
            <div>
              <h4 className="text-slate-400 mb-2 text-sm font-medium">JavaScript</h4>
              <CodeBlock code={comparisonCode.javascript} language="javascript" />
            </div>
            <div>
              <h4 className="text-orange-500 mb-2 text-sm font-medium flex items-center gap-2">
                <Flame className="w-4 h-4" />
                GucciLang
              </h4>
              <CodeBlock code={comparisonCode.gucci} />
            </div>
          </div>

          <div className="mt-12 overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-slate-800">
                  <th className="text-left py-3 px-4 text-slate-400">Feature</th>
                  <th className="text-center py-3 px-4 text-orange-500">GucciLang</th>
                  <th className="text-center py-3 px-4 text-slate-400">Python</th>
                  <th className="text-center py-3 px-4 text-slate-400">JavaScript</th>
                  <th className="text-center py-3 px-4 text-slate-400">Rust</th>
                </tr>
              </thead>
              <tbody className="text-slate-300">
                <tr className="border-b border-slate-800/50">
                  <td className="py-3 px-4">Syntax Simplicity</td>
                  <td className="text-center py-3 px-4 text-green-500">10/10</td>
                  <td className="text-center py-3 px-4">7/10</td>
                  <td className="text-center py-3 px-4">6/10</td>
                  <td className="text-center py-3 px-4">4/10</td>
                </tr>
                <tr className="border-b border-slate-800/50">
                  <td className="py-3 px-4">Type Inference</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                  <td className="text-center py-3 px-4 text-yellow-500">~</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                </tr>
                <tr className="border-b border-slate-800/50">
                  <td className="py-3 px-4">Code Fusion</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                </tr>
                <tr className="border-b border-slate-800/50">
                  <td className="py-3 px-4">Universal Package Manager</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                  <td className="text-center py-3 px-4 text-red-500">✗</td>
                </tr>
                <tr>
                  <td className="py-3 px-4">Pattern Matching</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                  <td className="text-center py-3 px-4 text-yellow-500">~</td>
                  <td className="text-center py-3 px-4 text-green-500">✓</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-20">
        <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
          <Flame className="w-16 h-16 text-orange-500 mx-auto mb-6" />
          <h2 className="text-3xl lg:text-4xl font-bold mb-6">
            Ready to Start Coding?
          </h2>
          <p className="text-slate-400 text-lg mb-8">
            Join the GucciLang revolution and experience the future of programming.
          </p>
          <Link 
            href="/docs/getting-started"
            className="inline-flex items-center gap-2 px-8 py-4 bg-gradient-to-r from-orange-500 to-amber-500 hover:from-orange-600 hover:to-amber-600 text-white font-semibold rounded-lg transition-all hover:scale-105"
          >
            Read the Documentation
            <ArrowRight className="w-5 h-5" />
          </Link>
        </div>
      </section>
    </div>
  );
}
