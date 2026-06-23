use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Command;

use clap::Parser;
use colored::*;
use dialoguer::{Select, theme::ColorfulTheme};
use indicatif::{ProgressBar, ProgressStyle};

mod templates;

// ─── CLI Definition ───────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(
    name = "scaffold",
    version,
    about = "📦 Fast project scaffolding CLI",
    long_about = "Bootstrap new projects from templates in seconds."
)]
enum Cli {
    /// Create a new project from a template
    New {
        /// Project name (directory will be created)
        name: String,

        /// Template to use (omit for interactive selection)
        #[arg(short, long)]
        template: Option<String>,

        /// Target directory (default: current directory)
        #[arg(short, long, default_value = ".")]
        target: String,
    },

    /// List all available templates
    List,

    /// Manage custom templates
    Template {
        #[command(subcommand)]
        action: TemplateAction,
    },
}

#[derive(clap::Subcommand, Debug)]
enum TemplateAction {
    /// Create a custom template from an existing project
    Create {
        /// Template name
        name: String,

        /// Source directory to use as template
        #[arg(short, long)]
        from: String,
    },

    /// Delete a custom template
    Remove {
        /// Template name
        name: String,
    },
}

// ─── Templates ───────────────────────────────────────────────────

const BUILT_IN_TEMPLATES: &[(&str, &str, &str)] = &[
    ("laravel", "Laravel", "Full-stack PHP framework by Taylor Otwell"),
    ("react", "React + Vite", "React SPA with Vite, Tailwind CSS, TypeScript"),
    ("nextjs", "Next.js", "Full-stack React framework with App Router"),
    ("vue", "Vue + Vite", "Vue 3 SPA with Vite, Tailwind CSS, TypeScript"),
    ("node", "Node.js (Express)", "Express API server with TypeScript"),
    ("shopify", "Shopify App (Remix)", "Shopify app with Remix, Oxygen, admin UI"),
    ("python", "Python (FastAPI)", "FastAPI server with virtualenv, Dockerfile"),
    ("rust", "Rust CLI", "Rust CLI with clap, tracing, tests"),
];

struct TemplateConfig {
    name: String,
    display_name: String,
    description: String,
}

// ─── Main ───────────────────────────────────────────────────────

fn main() {
    let cli = Cli::parse();

    match cli {
        Cli::New { name, template, target } => {
            cmd_new(name, template, target);
        }
        Cli::List => {
            cmd_list();
        }
        Cli::Template { action } => {
            cmd_template(action);
        }
    }
}

// ─── Commands ────────────────────────────────────────────────────

fn cmd_new(name: String, template: Option<String>, target: String) {
    let template_key = match template {
        Some(t) => t.to_lowercase(),
        None => {
            // Interactive selection
            let items: Vec<String> = BUILT_IN_TEMPLATES
                .iter()
                .map(|(_, display, desc)| format!("{}  — {}", display.cyan(), desc.dimmed()))
                .collect();

            println!("\n{}", "📦 Select a template:".bold().underline());
            let selection = Select::with_theme(&ColorfulTheme::default())
                .items(&items)
                .default(0)
                .interact()
                .expect("Selection failed");

            BUILT_IN_TEMPLATES[selection].0.to_string()
        }
    };

    // Validate template
    let (display, desc) = match find_template(&template_key) {
        Some(t) => t,
        None => {
            eprintln!(
                "{} Template '{}' not found. Run {} to see available templates.",
                "✗".red().bold(),
                template_key,
                "scaffold list".yellow()
            );
            std::process::exit(1);
        }
    };

    let project_path = Path::new(&target).join(&name);

    // Check if directory already exists
    if project_path.exists() {
        eprintln!(
            "{} Directory '{}' already exists!",
            "✗".red().bold(),
            project_path.display()
        );
        std::process::exit(1);
    }

    println!(
        "\n{} Scaffolding {} {} project {}",
        "✓".green().bold(),
        display.cyan().bold(),
        format!("({})", desc).dimmed(),
        format!("→ {}", project_path.display()).white().bold(),
    );

    let pb = ProgressBar::new(5);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
            .unwrap()
            .progress_chars("██░░"),
    );

    // Step 1: Create directory
    pb.set_message("Creating project directory...");
    fs::create_dir_all(&project_path).expect("Failed to create directory");
    pb.inc(1);

    // Step 2: Generate files
    pb.set_message("Generating template files...");
    generate_template_files(&template_key, &project_path);
    pb.inc(1);

    // Step 3: Initialize git
    pb.set_message("Initializing git repository...");
    git_init(&project_path);
    pb.inc(1);

    // Step 4: Create placeholder files
    pb.set_message("Creating placeholder files...");
    create_placeholders(&template_key, &project_path);
    pb.inc(1);

    // Step 5: Done
    pb.set_message("Finishing up...");
    pb.finish_with_message("Done!");

    // Print summary
    println!(
        "\n{} Project {} created successfully!\n",
        "✓".green().bold(),
        name.cyan().bold(),
    );

    let next = get_next_steps(&template_key, &name);
    for step in next {
        println!("  {}", step);
    }

    println!(
        "\n  {} cd {}",
        "$".yellow(),
        name.cyan(),
    );
}

fn cmd_list() {
    println!(
        "\n{}",
        "📦 Available Templates".bold().underline()
    );
    println!("\n{:<12} {:<25} {}", "Template".bold(), "Name".bold(), "Description".bold());
    println!("{}", "─".repeat(70));

    for (key, display, desc) in BUILT_IN_TEMPLATES {
        println!(
            "{:<12} {:<25} {}",
            key.cyan(),
            display.white(),
            desc.dimmed()
        );
    }

    // List custom templates
    let custom_dir = get_custom_template_dir();
    if custom_dir.exists() {
        let customs: Vec<_> = match fs::read_dir(&custom_dir) {
            Ok(entries) => entries.flatten().filter(|e| e.path().is_dir()).collect(),
            Err(_) => Vec::new(),
        };

        if !customs.is_empty() {
            println!(
                "\n{}",
                "🎨 Custom Templates".bold().underline()
            );
            for entry in customs {
                let name = entry.file_name().to_string_lossy().to_string();
                println!("  {:<12} {}", name.cyan(), "Custom".dimmed());
            }
        }
    }

    println!();
}

fn cmd_template(action: TemplateAction) {
    match action {
        TemplateAction::Create { name, from } => {
            let source = Path::new(&from);
            let custom_dir = get_custom_template_dir();
            let dest = custom_dir.join(&name);

            if !source.exists() {
                eprintln!("{} Source directory '{}' not found.", "✗".red().bold(), from);
                std::process::exit(1);
            }

            if dest.exists() {
                eprintln!("{} Template '{}' already exists.", "✗".red().bold(), name);
                std::process::exit(1);
            }

            fs::create_dir_all(&custom_dir).ok();
            copy_dir_recursive(source, &dest).expect("Failed to copy template");

            println!(
                "{} Custom template '{}' created from '{}'",
                "✓".green().bold(),
                name.cyan(),
                from,
            );
        }

        TemplateAction::Remove { name } => {
            let custom_dir = get_custom_template_dir();
            let path = custom_dir.join(&name);

            if !path.exists() {
                eprintln!("{} Template '{}' not found.", "✗".red().bold(), name);
                std::process::exit(1);
            }

            fs::remove_dir_all(&path).expect("Failed to remove template");
            println!(
                "{} Custom template '{}' removed.",
                "✓".green().bold(),
                name.cyan(),
            );
        }
    }
}

// ─── Helper Functions ───────────────────────────────────────────

fn find_template(key: &str) -> Option<(&str, &str)> {
    for (t_key, display, desc) in BUILT_IN_TEMPLATES {
        if *t_key == key || *display.to_lowercase() == *key {
            return Some((display, desc));
        }
    }
    None
}

fn get_custom_template_dir() -> std::path::PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| Path::new("~").to_path_buf())
        .join(".scaffold")
        .join("templates")
}

fn git_init(path: &Path) {
    let _ = Command::new("git").arg("init").current_dir(path).output();
    let _ = Command::new("git")
        .args(["checkout", "-b", "main"])
        .current_dir(path)
        .output();
}

fn generate_template_files(template: &str, path: &Path) {
    match template {
        "laravel" => templates::laravel::generate(path),
        "react" => templates::react::generate(path),
        "nextjs" => templates::nextjs::generate(path),
        "vue" => templates::vue::generate(path),
        "node" => templates::node::generate(path),
        "shopify" => templates::shopify::generate(path),
        "python" => templates::python::generate(path),
        "rust" => templates::rust::generate(path),
        _ => {
            // Check custom templates
            let custom_dir = get_custom_template_dir();
            let template_path = custom_dir.join(template);
            if template_path.exists() {
                copy_dir_recursive(&template_path, path).expect("Failed to copy custom template");
            }
        }
    }
}

fn create_placeholders(template: &str, path: &Path) {
    let gitignore_content = templates::get_gitignore(template);
    write_file(path.join(".gitignore"), &gitignore_content);
}

fn get_next_steps(template: &str, name: &str) -> Vec<String> {
    match template {
        "laravel" => vec![
            format!("  cd {}", name),
            "  composer install".to_string(),
            "  cp .env.example .env".to_string(),
            "  php artisan key:generate".to_string(),
            "  php artisan serve".to_string(),
        ],
        "react" | "vue" => vec![
            format!("  cd {}", name),
            "  npm install".to_string(),
            "  npm run dev".to_string(),
        ],
        "nextjs" => vec![
            format!("  cd {}", name),
            "  npm install".to_string(),
            "  npm run dev".to_string(),
        ],
        "node" => vec![
            format!("  cd {}", name),
            "  npm install".to_string(),
            "  npm run dev".to_string(),
        ],
        "shopify" => vec![
            format!("  cd {}", name),
            "  npm install".to_string(),
            "  npm run dev".to_string(),
        ],
        "python" => vec![
            format!("  cd {}", name),
            "  python -m venv venv".to_string(),
            "  source venv/bin/activate".to_string(),
            "  pip install -r requirements.txt".to_string(),
            "  uvicorn main:app --reload".to_string(),
        ],
        "rust" => vec![
            format!("  cd {}", name),
            "  cargo build".to_string(),
            "  cargo run".to_string(),
        ],
        _ => vec![format!("  cd {}", name)],
    }
}

fn write_file(path: std::path::PathBuf, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let mut file = File::create(&path).expect(&format!("Failed to create {}", path.display()));
    file.write_all(content.as_bytes())
        .expect(&format!("Failed to write {}", path.display()));
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            // Skip node_modules, .git, vendor, venv
            let name = entry.file_name().to_string_lossy().to_string();
            if matches!(name.as_str(), "node_modules" | ".git" | "vendor" | "venv" | "target") {
                continue;
            }
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}
