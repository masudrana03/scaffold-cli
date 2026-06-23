use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("package.json"), PACKAGE_JSON);
    write_file(path.join("shopify.app.toml"), APP_TOML);
    write_file(path.join("remix.config.js"), REMIX_CONFIG);
    write_file(path.join(".env.example"), ENV_EXAMPLE);
    write_file(path.join("app/root.tsx"), ROOT_TSX);
    write_file(path.join("app/routes/_index.tsx"), INDEX_ROUTE);

    let dirs = ["app/routes", "app/components", "app/utils", "app/styles"];
    for dir in dirs {
        write_file(path.join(dir).join(".gitkeep"), "");
    }
}

const PACKAGE_JSON: &str = r#"{
  "name": "scaffold-shopify-app",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "shopify app dev",
    "build": "remix build",
    "start": "remix-serve ./build/server/index.js"
  },
  "dependencies": {
    "@remix-run/node": "^2.15.0",
    "@remix-run/react": "^2.15.0",
    "@shopify/app-bridge-react": "^2.5.0",
    "@shopify/cli": "^3.0.0",
    "@shopify/polaris": "^13.0.0",
    "isbot": "^5.1.0",
    "react": "^19.0.0",
    "react-dom": "^19.0.0"
  },
  "devDependencies": {
    "@remix-run/dev": "^2.15.0",
    "@remix-run/serve": "^2.15.0",
    "@types/react": "^19.0.0",
    "@types/react-dom": "^19.0.0",
    "typescript": "^5.6.0"
  }
}"#;

const APP_TOML: &str = r#"# https://shopify.dev/docs/apps/tools/cli/configuration

[access_scopes]
scopes = "write_products"

[auth]
redirect_urls = []

[build]
command = "npm run build"

[webhooks]
api_version = "2025-01"

[posix]
command = "npm run dev"

[windows]
command = "npm run dev""#;

const REMIX_CONFIG: &str = r#"/** @type {import('@remix-run/dev').AppConfig} */
export default {
  ignoredRouteFiles: ['**/.*'],
  appDirectory: 'app',
}"#;

const ENV_EXAMPLE: &str = r#"SHOPIFY_API_KEY=your-api-key
SHOPIFY_API_SECRET=your-api-secret
SCOPES=write_products
SHOP=test-store.myshopify.com
HOST=http://localhost:3000"#;

const ROOT_TSX: &str = r#"import { json } from '@remix-run/node'
import type { LoaderFunctionArgs } from '@remix-run/node'

export async function loader({ request }: LoaderFunctionArgs) {
  return json({ ok: true })
}"#;

const INDEX_ROUTE: &str = r#"import { Page } from '@shopify/polaris'
import { TitleBar } from '@shopify/app-bridge-react'

export default function Index() {
  return (
    <Page>
      <TitleBar title="Scaffold App" />
      <p>🚀 Shopify app scaffolded successfully!</p>
    </Page>
  )
}"#;
