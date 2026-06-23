use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("package.json"), PACKAGE_JSON);
    write_file(path.join("tsconfig.json"), TSCONFIG);
    write_file(path.join("next.config.ts"), NEXT_CONFIG);

    write_file(path.join("src/app/layout.tsx"), LAYOUT_TSX);
    write_file(path.join("src/app/page.tsx"), PAGE_TSX);
    write_file(path.join("src/app/globals.css"), GLOBALS_CSS);
}

const PACKAGE_JSON: &str = r#"{
  "name": "scaffold-project",
  "private": true,
  "version": "0.1.0",
  "scripts": {
    "dev": "next dev",
    "build": "next build",
    "start": "next start",
    "lint": "next lint"
  },
  "dependencies": {
    "next": "^15.0.0",
    "react": "^19.0.0",
    "react-dom": "^19.0.0"
  },
  "devDependencies": {
    "@types/node": "^22.0.0",
    "@types/react": "^19.0.0",
    "typescript": "^5.6.0",
    "tailwindcss": "^4.0.0"
  }
}"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2017",
    "lib": ["dom", "dom.iterable", "esnext"],
    "allowJs": true,
    "skipLibCheck": true,
    "strict": true,
    "noEmit": true,
    "esModuleInterop": true,
    "module": "esnext",
    "moduleResolution": "bundler",
    "resolveJsonModule": true,
    "isolatedModules": true,
    "jsx": "preserve",
    "incremental": true,
    "plugins": [{ "name": "next" }],
    "paths": { "@/*": ["./src/*"] }
  },
  "include": ["next-env.d.ts", "**/*.ts", "**/*.tsx", ".next/types/**/*.ts"],
  "exclude": ["node_modules"]
}"#;

const NEXT_CONFIG: &str = r#"import type { NextConfig } from 'next'

const nextConfig: NextConfig = {}

export default nextConfig"#;

const LAYOUT_TSX: &str = r#"import type { Metadata } from 'next'
import './globals.css'

export const metadata: Metadata = {
  title: 'Scaffold App',
  description: 'Built with Next.js',
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  )
}"#;

const PAGE_TSX: &str = r#"export default function Home() {
  return (
    <main className="min-h-screen flex items-center justify-center">
      <div className="text-center">
        <h1 className="text-4xl font-bold mb-4">🚀 Scaffold App</h1>
        <p className="text-gray-600">Built with Next.js + Tailwind CSS</p>
      </div>
    </main>
  )
}"#;

const GLOBALS_CSS: &str = r#"@import "tailwindcss";"#;
