use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("requirements.txt"), REQUIREMENTS);
    write_file(path.join("main.py"), MAIN_PY);
    write_file(path.join("Dockerfile"), DOCKERFILE);

    let dirs = ["app", "app/api", "app/models", "app/services", "tests"];
    for dir in dirs {
        write_file(path.join(dir).join("__init__.py"), "");
        write_file(path.join(dir).join(".gitkeep"), "");
    }
    write_file(path.join("app/api/__init__.py"), "");
}

const REQUIREMENTS: &str = r#"fastapi==0.115.0
uvicorn==0.32.0
pydantic==2.10.0
python-dotenv==1.0.1"#;

const MAIN_PY: &str = r#"from fastapi import FastAPI

app = FastAPI(title="Scaffold API", version="0.1.0")


@app.get("/")
async def root():
    return {"message": "🚀 Scaffold API is running"}


@app.get("/health")
async def health():
    return {"status": "ok"}
"#;

const DOCKERFILE: &str = r#"FROM python:3.12-slim

WORKDIR /app

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

COPY . .

CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8000"]
"#;
