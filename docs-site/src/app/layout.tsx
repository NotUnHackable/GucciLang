import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";
import { Header } from "@/components/Header";
import { Footer } from "@/components/Footer";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "GucciLang - Write less. Fuse everything. Run fast.",
  description: "GucciLang is a revolutionary programming language featuring ultra-minimalist syntax, universal code fusion, and an ecosystem-agnostic package manager.",
  keywords: ["programming language", "guccilang", "minimalist syntax", "code fusion", "developer tools"],
  authors: [{ name: "GucciLang Team" }],
  openGraph: {
    title: "GucciLang - The Fusion Programming Language",
    description: "Write less. Fuse everything. Run fast.",
    type: "website",
  },
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className="dark">
      <body
        className={`${geistSans.variable} ${geistMono.variable} antialiased bg-slate-950 text-slate-100 min-h-screen`}
      >
        <Header />
        <main className="pt-16">
          {children}
        </main>
        <Footer />
      </body>
    </html>
  );
}
