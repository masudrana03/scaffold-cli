use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("package.json"), PACKAGE_JSON);
    write_file(path.join("vite.config.js"), VITE_CONFIG);
    write_file(path.join("tsconfig.json"), TSCONFIG);
    write_file(path.join("index.html"), INDEX_HTML);
    write_file(path.join("src/main.tsx"), MAIN_TSX);
    write_file(path.join("src/App.tsx"), APP_TSX);
    write_file(path.join("src/App.css"), APP_CSS);
    write_file(path.join("src/index.css"), INDEX_CSS);
    write_file(path.join("src/vite-env.d.ts"), VITE_ENV);
}

const PACKAGE_JSON: &str = r#"{
  "name": "scaffold-project",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview"
  },
  "dependencies": {
    "react": "^19.0.0",
    "react-dom": "^19.0.0"
  },
  "devDependencies": {
    "@types/react": "^19.0.0",
    "@types/react-dom": "^19.0.0",
    "@vitejs/plugin-react": "^4.3.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "tailwindcss": "^4.0.0",
    "typescript": "^5.6.0",
    "vite": "^6.0.0"
  }
}"#;

const VITE_CONFIG: &str = r#"import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
})"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "isolatedModules": true,
    "moduleDetection": "force",
    "noEmit": true,
    "jsx": "react-jsx",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "noUncheckedSideEffectImports": true
  },
  "include": ["src"]
}"#;

const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Scaffold App</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>"#;

const MAIN_TSX: &str = r#"import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)"#;

const APP_TSX: &str = r#"function App() {
  return (
    <div className="min-h-screen bg-gray-100 flex items-center justify-center">
      <div className="text-center">
        <h1 className="text-4xl font-bold text-gray-900 mb-4">🚀 Scaffold App</h1>
        <p className="text-gray-600">Built with React + Vite + Tailwind CSS</p>
      </div>
    </div>
  )
}

export default App"#;

const APP_CSS: &str = r#""#;

const INDEX_CSS: &str = r#"@import "tailwindcss";"#;

const VITE_ENV: &str = r#"/// <reference types="vite/client" />"#;
