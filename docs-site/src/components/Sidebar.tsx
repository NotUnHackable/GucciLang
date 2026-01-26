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
  BookOpen,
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
    <aside className="fixed left-0 top-16 bottom-0 w-64 bg-slate-900 border-r border-slate-800 overflow-y-auto hidden lg:block">
      <div className="p-4">
        {sidebarSections.map((section, idx) => (
          <div key={idx} className="mb-6">
            <h3 className="text-xs font-semibold text-slate-500 uppercase tracking-wider mb-2">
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
                      className={`flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-all ${
                        isActive
                          ? 'bg-orange-500/10 text-orange-500 border-l-2 border-orange-500'
                          : 'text-slate-400 hover:text-white hover:bg-slate-800'
                      }`}
                    >
                      {item.icon}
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
