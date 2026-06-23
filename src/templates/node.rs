use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("package.json"), PACKAGE_JSON);
    write_file(path.join("tsconfig.json"), TSCONFIG);
    write_file(path.join("src/index.ts"), INDEX_TS);
    write_file(path.join("src/routes/health.ts"), HEALTH_ROUTE);

    // Directories
    let dirs = ["src/routes", "src/middleware", "src/config"];
    for dir in dirs {
        write_file(path.join(dir).join(".gitkeep"), "");
    }
}

const PACKAGE_JSON: &str = r#"{
  "name": "scaffold-project",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "tsx watch src/index.ts",
    "build": "tsc",
    "start": "node dist/index.js"
  },
  "dependencies": {
    "express": "^4.21.0"
  },
  "devDependencies": {
    "@types/express": "^5.0.0",
    "@types/node": "^22.0.0",
    "tsx": "^4.19.0",
    "typescript": "^5.6.0"
  }
}"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "outDir": "dist",
    "rootDir": "src",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "resolveJsonModule": true
  },
  "include": ["src"]
}"#;

const INDEX_TS: &str = r#"import express from 'express'

const app = express()
const PORT = process.env.PORT || 3000

app.use(express.json())

// Health check
app.get('/health', (_req, res) => {
  res.json({ status: 'ok', timestamp: new Date().toISOString() })
})

// Routes
app.get('/', (_req, res) => {
  res.json({ message: '🚀 Scaffold API is running' })
})

app.listen(PORT, () => {
  console.log(`Server running on http://localhost:${PORT}`)
})"#;

const HEALTH_ROUTE: &str = r#"import { Router, Request, Response } from 'express'

const router = Router()

router.get('/health', (_req: Request, res: Response) => {
  res.json({ status: 'ok' })
})

export default router"#;
