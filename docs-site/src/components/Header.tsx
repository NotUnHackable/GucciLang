'use client';

import Link from 'next/link';
import { useState } from 'react';
import { Menu, X, Github, BookOpen, Flame } from 'lucide-react';

export function Header() {
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  return (
    <header className="fixed top-0 left-0 right-0 z-50 bg-slate-900/95 backdrop-blur border-b border-slate-800">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="flex items-center justify-between h-16">
          {/* Logo */}
          <Link href="/" className="flex items-center gap-2 group">
            <Flame className="w-8 h-8 text-orange-500 group-hover:text-orange-400 transition-colors" />
            <span className="text-xl font-bold text-white">GucciLang</span>
          </Link>

          {/* Desktop Navigation */}
          <nav className="hidden md:flex items-center gap-6">
            <Link 
              href="/docs/getting-started" 
              className="text-slate-300 hover:text-orange-500 transition-colors flex items-center gap-1"
            >
              <BookOpen className="w-4 h-4" />
              Docs
            </Link>
            <Link 
              href="/docs/examples" 
              className="text-slate-300 hover:text-orange-500 transition-colors"
            >
              Examples
            </Link>
            <Link 
              href="/playground" 
              className="text-slate-300 hover:text-orange-500 transition-colors"
            >
              Playground
            </Link>
            <a 
              href="https://github.com/AaryanParpani/GucciLang" 
              target="_blank"
              rel="noopener noreferrer"
              className="text-slate-300 hover:text-orange-500 transition-colors flex items-center gap-1"
            >
              <Github className="w-4 h-4" />
              GitHub
            </a>
          </nav>

          {/* Mobile menu button */}
          <button 
            className="md:hidden text-slate-300 hover:text-white"
            onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
          >
            {mobileMenuOpen ? <X className="w-6 h-6" /> : <Menu className="w-6 h-6" />}
          </button>
        </div>
      </div>

      {/* Mobile Navigation */}
      {mobileMenuOpen && (
        <nav className="md:hidden bg-slate-900 border-t border-slate-800">
          <div className="px-4 py-4 space-y-3">
            <Link 
              href="/docs/getting-started" 
              className="block text-slate-300 hover:text-orange-500 transition-colors py-2"
              onClick={() => setMobileMenuOpen(false)}
            >
              Documentation
            </Link>
            <Link 
              href="/docs/examples" 
              className="block text-slate-300 hover:text-orange-500 transition-colors py-2"
              onClick={() => setMobileMenuOpen(false)}
            >
              Examples
            </Link>
            <Link 
              href="/playground" 
              className="block text-slate-300 hover:text-orange-500 transition-colors py-2"
              onClick={() => setMobileMenuOpen(false)}
            >
              Playground
            </Link>
            <a 
              href="https://github.com/AaryanParpani/GucciLang" 
              target="_blank"
              rel="noopener noreferrer"
              className="block text-slate-300 hover:text-orange-500 transition-colors py-2"
            >
              GitHub
            </a>
          </div>
        </nav>
      )}
    </header>
  );
}
