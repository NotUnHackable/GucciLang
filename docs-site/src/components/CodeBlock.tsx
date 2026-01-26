'use client';

import { useEffect, useRef } from 'react';
import Prism from 'prismjs';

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
}

export function CodeBlock({ code, language = 'gucci', showLineNumbers = false }: CodeBlockProps) {
  const codeRef = useRef<HTMLElement>(null);

  useEffect(() => {
    if (codeRef.current) {
      Prism.highlightElement(codeRef.current);
    }
  }, [code]);

  const lines = code.trim().split('\n');

  return (
    <div className="relative group my-4">
      <div className="absolute top-2 right-2 opacity-0 group-hover:opacity-100 transition-opacity">
        <button
          onClick={() => navigator.clipboard.writeText(code)}
          className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 rounded text-slate-300"
        >
          Copy
        </button>
      </div>
      <pre className="code-block overflow-x-auto">
        {showLineNumbers ? (
          <div className="flex">
            <div className="text-slate-600 select-none pr-4 text-right" style={{ minWidth: '2rem' }}>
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
  );
}
