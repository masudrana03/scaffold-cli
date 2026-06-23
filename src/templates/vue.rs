use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("package.json"), PACKAGE_JSON);
    write_file(path.join("vite.config.ts"), VITE_CONFIG);
    write_file(path.join("tsconfig.json"), TSCONFIG);
    write_file(path.join("index.html"), INDEX_HTML);
    write_file(path.join("src/main.ts"), MAIN_TS);
    write_file(path.join("src/App.vue"), APP_VUE);
    write_file(path.join("src/style.css"), STYLE_CSS);
}

const PACKAGE_JSON: &str = r#"{
  "name": "scaffold-project",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vue-tsc && vite build",
    "preview": "vite preview"
  },
  "dependencies": {
    "vue": "^3.5.0"
  },
  "devDependencies": {
    "@vitejs/plugin-vue": "^5.2.0",
    "typescript": "^5.6.0",
    "vite": "^6.0.0",
    "vue-tsc": "^2.1.0"
  }
}"#;

const VITE_CONFIG: &str = r#"import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
})"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "module": "ESNext",
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "isolatedModules": true,
    "moduleDetection": "force",
    "noEmit": true,
    "jsx": "preserve",
    "strict": true
  },
  "include": ["src/**/*.ts", "src/**/*.tsx", "src/**/*.vue"]
}"#;

const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Scaffold App</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>"#;

const MAIN_TS: &str = r#"import { createApp } from 'vue'
import './style.css'
import App from './App.vue'

createApp(App).mount('#app')"#;

const APP_VUE: &str = r#"<template>
  <div class="min-h-screen bg-gray-100 flex items-center justify-center">
    <div class="text-center">
      <h1 class="text-4xl font-bold text-gray-900 mb-4">🚀 Scaffold App</h1>
      <p class="text-gray-600">Built with Vue 3 + Vite</p>
    </div>
  </div>
</template>"#;

const STYLE_CSS: &str = r#""#;
