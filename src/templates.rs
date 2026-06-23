pub mod laravel;
pub mod react;
pub mod nextjs;
pub mod vue;
pub mod node;
pub mod shopify;
pub mod python;
pub mod rust;

pub fn get_gitignore(template: &str) -> String {
    match template {
        "laravel" => LARAVEL_GI.to_string(),
        "react" | "nextjs" | "vue" => NODE_GI.to_string(),
        "shopify" => SHOPIFY_GI.to_string(),
        "python" => PYTHON_GI.to_string(),
        "rust" => RUST_GI.to_string(),
        _ => String::new(),
    }
}

const LARAVEL_GI: &str = "/vendor
/node_modules
.env
.env.backup
.phpunit.result.cache
Homestead.yaml
npm-debug.log
yarn-error.log
storage/logs/*.log";

const NODE_GI: &str = "node_modules
dist
.env
.env.local
.env.*.local
*.log
.DS_Store";

const SHOPIFY_GI: &str = "node_modules
dist
.env
.env.local
*.log
.DS_Store
.webpack_cache";

const PYTHON_GI: &str = "venv
__pycache__
*.pyc
.env
*.log
dist
build";

const RUST_GI: &str = "/target
*.swp
.env
*.log";
