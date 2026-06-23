# 📦 Scaffold CLI

Fast project scaffolding CLI — bootstrap new projects in seconds.

## Templates

| Template | Command |
|----------|---------|
| Laravel | `scaffold new my-app --template laravel` |
| React + Vite | `scaffold new my-app --template react` |
| Next.js | `scaffold new my-app --template nextjs` |
| Vue + Vite | `scaffold new my-app --template vue` |
| Node.js (Express) | `scaffold new my-app --template node` |
| Shopify App (Remix) | `scaffold new my-app --template shopify` |
| Python (FastAPI) | `scaffold new my-app --template python` |
| Rust CLI | `scaffold new my-app --template rust` |

## Install (.deb)

```bash
sudo dpkg -i scaffold_0.1.0_amd64.deb
```

## Usage

```bash
# Interactive mode
scaffold new my-project

# With template
scaffold new my-project --template laravel

# List templates
scaffold list

# Create custom template
scaffold template create my-template --from ./my-boilerplate
```

## Build .deb

```bash
cargo install cargo-deb
cargo deb
```
