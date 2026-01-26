import { Flame, Github } from "lucide-react";
import Link from "next/link";

export function Footer() {
  return (
    <footer className="bg-zinc-950 border-t border-zinc-800 pt-16 pb-8">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="grid grid-cols-1 md:grid-cols-4 gap-12 mb-12">
          {/* Brand */}
          <div className="col-span-1">
            <Link href="/" className="flex items-center gap-2 mb-6 group">
              <div className="relative">
                <div className="absolute inset-0 bg-orange-500 blur opacity-20 group-hover:opacity-40 transition-opacity rounded-full" />
                <Flame className="w-6 h-6 text-orange-500 relative z-10" />
              </div>
              <span className="text-lg font-bold text-white">GucciLang</span>
            </Link>
            <p className="text-zinc-500 text-sm leading-relaxed mb-6">
              The revolutionary programming language designed for the modern
              era. Write less, fuse everything, run fast.
            </p>
            <div className="flex gap-4">
              <a
                href="https://github.com/NotUnHackable/GucciLang"
                target="_blank"
                rel="noopener noreferrer"
                className="text-zinc-400 hover:text-white transition-colors"
              >
                <Github className="w-5 h-5" />
              </a>
            </div>
          </div>

          {/* Documentation */}
          <div>
            <h4 className="text-white font-semibold mb-6">Documentation</h4>
            <ul className="space-y-3">
              <li>
                <Link
                  href="/docs/getting-started"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  Getting Started
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/syntax"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  Syntax Guide
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/builtins"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  Built-in Functions
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/examples"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  Examples
                </Link>
              </li>
            </ul>
          </div>

          {/* Community */}
          <div>
            <h4 className="text-white font-semibold mb-6">Community</h4>
            <ul className="space-y-3">
              <li>
                <a
                  href="https://github.com/NotUnHackable/GucciLang"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  GitHub Repository
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/NotUnHackable/GucciLang/issues"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  Report Issues
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/NotUnHackable/GucciLang/blob/main/LICENSE"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-zinc-400 hover:text-orange-500 text-sm transition-colors"
                >
                  MIT License
                </a>
              </li>
            </ul>
          </div>

          {/* Install */}
          <div>
            <h4 className="text-white font-semibold mb-6">Quick Install</h4>
            <div className="bg-zinc-900 border border-zinc-800 rounded-lg p-4 font-mono text-xs text-zinc-300 overflow-x-auto">
              <div className="flex gap-2">
                <span className="text-orange-500 select-none">$</span>
                <span>
                  curl -fsSL
                  https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh
                  | bash
                </span>
              </div>
            </div>
          </div>
        </div>

        <div className="pt-8 border-t border-zinc-900 text-center">
          <p className="text-zinc-600 text-sm">
            Made with <span className="text-orange-500 animate-pulse">🔥</span>{" "}
            by the GucciLang Team
          </p>
        </div>
      </div>
    </footer>
  );
}
