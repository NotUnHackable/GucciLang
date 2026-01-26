'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { 
  Rocket, 
  Code, 
  Braces, 
  Box, 
  FileCode, 
  Layers,
  List,
  Zap,
  Puzzle
} from 'lucide-react';

interface SidebarItem {
  title: string;
  href: string;
  icon: React.ReactNode;
}

interface SidebarSection {
  title: string;
  items: SidebarItem[];
}

const sidebarSections: SidebarSection[] = [
  {
    title: 'Getting Started',
    items: [
      { title: 'Introduction', href: '/docs/getting-started', icon: <Rocket className="w-4 h-4" /> },
      { title: 'Installation', href: '/docs/getting-started#installation', icon: <Zap className="w-4 h-4" /> },
    ]
  },
  {
    title: 'Language Guide',
    items: [
      { title: 'Syntax Overview', href: '/docs/syntax', icon: <Code className="w-4 h-4" /> },
      { title: 'Functions', href: '/docs/functions', icon: <Braces className="w-4 h-4" /> },
      { title: 'Classes & Structs', href: '/docs/classes', icon: <Box className="w-4 h-4" /> },
      { title: 'Enums & ADTs', href: '/docs/enums', icon: <List className="w-4 h-4" /> },
      { title: 'Modules', href: '/docs/modules', icon: <Layers className="w-4 h-4" /> },
    ]
  },
  {
    title: 'Reference',
    items: [
      { title: 'Built-in Functions', href: '/docs/builtins', icon: <Puzzle className="w-4 h-4" /> },
      { title: 'Examples', href: '/docs/examples', icon: <FileCode className="w-4 h-4" /> },
    ]
  },
];

export function Sidebar() {
  const pathname = usePathname();

  return (
    <aside className="fixed left-0 top-16 bottom-0 w-64 border-r border-zinc-800 overflow-y-auto hidden lg:block bg-zinc-950/50 backdrop-blur-sm">
      <div className="p-6">
        {sidebarSections.map((section, idx) => (
          <div key={idx} className="mb-8">
            <h3 className="text-xs font-bold text-zinc-500 uppercase tracking-wider mb-3 px-3">
              {section.title}
            </h3>
            <ul className="space-y-1">
              {section.items.map((item, itemIdx) => {
                const isActive = pathname === item.href || 
                  (item.href !== '/docs/getting-started' && pathname?.startsWith(item.href));
                return (
                  <li key={itemIdx}>
                    <Link
                      href={item.href}
                      className={`flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-all duration-200 group ${
                        isActive
                          ? 'bg-orange-500/10 text-orange-400 font-medium'
                          : 'text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/50'
                      }`}
                    >
                      <span className={`transition-colors ${isActive ? 'text-orange-500' : 'text-zinc-500 group-hover:text-zinc-300'}`}>
                        {item.icon}
                      </span>
                      {item.title}
                    </Link>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </div>
    </aside>
  );
}
