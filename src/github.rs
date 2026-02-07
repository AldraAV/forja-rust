use anyhow::{Context, Result};
use octocrab::Octocrab;
use std::path::Path;

pub struct GitHubService {
    client: Octocrab,
}

impl GitHubService {
    pub fn new(token: &str) -> Result<Self> {
        let client = Octocrab::builder()
            .personal_token(token.to_string())
            .build()?;
        
        Ok(Self { client })
    }

    pub async fn create_repo(&self, name: &str, description: &str, private: bool) -> Result<String> {
        use octocrab::models::Repository;
        use serde_json::json;
        
        let username = self.get_username().await?;
        
        // Usar el endpoint directo de la API de GitHub
        let repo: Repository = self
            .client
            .post("/user/repos", Some(&json!({
                "name": name,
                "description": description,
                "private": private,
            })))
            .await
            .context("No se pudo crear el repositorio")?;
        
        Ok(repo.clone_url.map(|u| u.to_string()).unwrap_or_else(|| String::new()))
    }

    pub async fn get_username(&self) -> Result<String> {
        let user = self.client.current().user().await?;
        Ok(user.login)
    }

    pub async fn upload_project(
        &self,
        path: &Path,
        repo_name: &str,
        description: &str,
    ) -> Result<()> {
        // 1. Crear repo en GitHub
        let clone_url = self.create_repo(repo_name, description, false).await?;
        
        // 2. Inicializar Git si no existe
        if !crate::git::is_git_repo(path) {
            crate::git::init_repo(path)?;
        }
        
        // 3. Crear .gitignore si no existe
        create_gitignore(path)?;
        
        // 4. Commit inicial
        crate::git::quick_commit(path, "Initial commit from Forja")?;
        
        // 5. Agregar remote
        crate::git::add_remote(path, "origin", &clone_url)?;
        
        // 6. Push
        crate::git::push(path)?;
        
        Ok(())
    }
}

fn create_gitignore(path: &Path) -> Result<()> {
    let gitignore_path = path.join(".gitignore");
    
    if gitignore_path.exists() {
        return Ok(());
    }
    
    let content = r#"
# Node
node_modules/
npm-debug.log
yarn-error.log
.pnpm-debug.log

# Python
__pycache__/
*.py[cod]
*.so
.Python
venv/
env/
.venv

# Rust
target/
Cargo.lock
*.rs.bk

# IDEs
.vscode/
.idea/
*.swp
*.swo
*~

# OS
.DS_Store
Thumbs.db

# Env
.env
.env.local
"#;
    
    std::fs::write(gitignore_path, content)?;
    Ok(())
}
