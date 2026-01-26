import { Flame, Github, Twitter } from 'lucide-react';
import Link from 'next/link';

export function Footer() {
  return (
    <footer className="bg-slate-900 border-t border-slate-800 py-12">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="grid grid-cols-1 md:grid-cols-4 gap-8">
          {/* Brand */}
          <div className="col-span-1">
            <Link href="/" className="flex items-center gap-2 mb-4">
              <Flame className="w-6 h-6 text-orange-500" />
              <span className="text-lg font-bold text-white">GucciLang</span>
            </Link>
            <p className="text-slate-400 text-sm">
              Write less. Fuse everything. Run fast.
            </p>
          </div>

          {/* Documentation */}
          <div>
            <h4 className="text-white font-semibold mb-4">Documentation</h4>
            <ul className="space-y-2">
              <li>
                <Link href="/docs/getting-started" className="text-slate-400 hover:text-orange-500 text-sm">
                  Getting Started
                </Link>
              </li>
              <li>
                <Link href="/docs/syntax" className="text-slate-400 hover:text-orange-500 text-sm">
                  Syntax Guide
                </Link>
              </li>
              <li>
                <Link href="/docs/builtins" className="text-slate-400 hover:text-orange-500 text-sm">
                  Built-in Functions
                </Link>
              </li>
              <li>
                <Link href="/docs/examples" className="text-slate-400 hover:text-orange-500 text-sm">
                  Examples
                </Link>
              </li>
            </ul>
          </div>

          {/* Community */}
          <div>
            <h4 className="text-white font-semibold mb-4">Community</h4>
            <ul className="space-y-2">
              <li>
                <a 
                  href="https://github.com/AaryanParpani/GucciLang" 
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-slate-400 hover:text-orange-500 text-sm flex items-center gap-2"
                >
                  <Github className="w-4 h-4" />
                  GitHub
                </a>
              </li>
              <li>
                <a 
                  href="https://github.com/AaryanParpani/GucciLang/issues" 
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-slate-400 hover:text-orange-500 text-sm"
                >
                  Report Issues
                </a>
              </li>
              <li>
                <a 
                  href="https://github.com/AaryanParpani/GucciLang/blob/main/LICENSE" 
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-slate-400 hover:text-orange-500 text-sm"
                >
                  MIT License
                </a>
              </li>
            </ul>
          </div>

          {/* Install */}
          <div>
            <h4 className="text-white font-semibold mb-4">Quick Install</h4>
            <div className="bg-slate-800 rounded-lg p-3 font-mono text-sm text-slate-300">
              <span className="text-slate-500">$</span> curl -fsSL https://raw.githubusercontent.com/AaryanParpani/GucciLang/main/install.sh | bash
            </div>
          </div>
        </div>

        <div className="mt-8 pt-8 border-t border-slate-800 text-center">
          <p className="text-slate-500 text-sm">
            Made with <span className="text-orange-500">🔥</span> by the GucciLang Team
          </p>
        </div>
      </div>
    </footer>
  );
}
