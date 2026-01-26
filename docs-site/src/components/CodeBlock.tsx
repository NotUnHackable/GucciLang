'use client';

import { useEffect, useRef, useState } from 'react';
import Prism from 'prismjs';
import { Check, Copy } from 'lucide-react';

// Define custom GucciLang syntax
if (typeof window !== 'undefined') {
  Prism.languages.gucci = {
    'comment': /#.*/,
    'string': {
      pattern: /(["'])(?:\\.|(?!\1)[^\\\r\n])*\1/,
      greedy: true
    },
    'keyword': /\b(?:if|else|for|while|do|loop|break|continue|return|match|switch|case|default|try|catch|finally|throw|class|extends|super|new|this|import|as|from|pkg|fuse|syntax|with|in|typeof|instanceof|enum|null|true|false|and|or|not)\b/,
    'builtin': /\b(?:print|input|type|len|range|push|pop|slice|map|filter|reduce|abs|min|max|floor|ceil|round|sqrt|pow|str|num|split|join|upper|lower|trim|contains|sleep|time|random|randint|sin|cos|tan|log|exp|keys|values|entries|read_file|write_file|file_exists|json_parse|json_stringify|assert)\b/,
    'function': /\b[a-zA-Z_]\w*(?=\s*\()/,
    'class-name': /\b[A-Z][a-zA-Z0-9]*\b/,
    'number': /\b\d+(?:\.\d+)?\b/,
    'operator': /[+\-*/%=<>!&|^~?:]+|\.{2}/,
    'punctuation': /[{}[\](),.:]/,
  };
}

interface CodeBlockProps {
  code: string;
  language?: string;
  showLineNumbers?: boolean;
  title?: string;
}

export function CodeBlock({ code, language = 'gucci', showLineNumbers = false, title }: CodeBlockProps) {
  const codeRef = useRef<HTMLElement>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (codeRef.current) {
      Prism.highlightElement(codeRef.current);
    }
  }, [code]);

  const handleCopy = () => {
    navigator.clipboard.writeText(code);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const lines = code.trim().split('\n');

  return (
    <div className="my-6 rounded-xl overflow-hidden border border-zinc-800 shadow-2xl bg-zinc-950">
      <div className="code-header">
        <div className="flex items-center gap-4">
          <div className="window-controls">
            <div className="window-dot dot-red" />
            <div className="window-dot dot-yellow" />
            <div className="window-dot dot-green" />
          </div>
          {title && <span className="text-xs text-zinc-500 font-mono">{title}</span>}
        </div>
        <div className="flex items-center gap-2">
          <span className="text-xs text-zinc-600 font-mono uppercase">{language}</span>
          <button
            onClick={handleCopy}
            className="p-1.5 text-zinc-400 hover:text-white transition-colors rounded-md hover:bg-white/10"
            title="Copy code"
          >
            {copied ? <Check className="w-4 h-4 text-green-500" /> : <Copy className="w-4 h-4" />}
          </button>
        </div>
      </div>
      <div className="relative">
        <pre className="code-block !bg-transparent !m-0 !rounded-none">
          {showLineNumbers ? (
            <div className="flex">
              <div className="text-zinc-600 select-none pr-4 text-right border-r border-zinc-800 mr-4" style={{ minWidth: '2rem' }}>
                {lines.map((_, i) => (
                  <div key={i}>{i + 1}</div>
                ))}
              </div>
              <code ref={codeRef} className={`language-${language}`}>
                {code.trim()}
              </code>
            </div>
          ) : (
            <code ref={codeRef} className={`language-${language}`}>
              {code.trim()}
            </code>
          )}
        </pre>
      </div>
    </div>
  );
}
