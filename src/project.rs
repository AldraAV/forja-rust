use anyhow::Result;
use std::env;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct ProjectManager {
    base_path: PathBuf,
}

impl ProjectManager {
    pub fn new() -> Result<Self> {
        let base_path = Self::get_projects_dir();
        Ok(Self { base_path })
    }

    fn get_projects_dir() -> PathBuf {
        // Prioridad:
        // 1. Variable de entorno PROYECTOS_DIR
        // 2. ~/projects (Linux/Mac)
        // 3. Directorio actual
        
        if let Ok(dir) = env::var("PROYECTOS_DIR") {
            return PathBuf::from(dir);
        }

        if let Some(home) = env::var_os("HOME") {
            let projects = PathBuf::from(home).join("projects");
            if projects.exists() {
                return projects;
            }
        }

        env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    }

    pub fn scan_projects(&self) -> Result<Vec<PathBuf>> {
        let mut projects = Vec::new();

        if !self.base_path.exists() {
            return Ok(projects);
        }

        for entry in WalkDir::new(&self.base_path)
            .min_depth(1)
            .max_depth(1)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_dir() {
                projects.push(entry.path().to_path_buf());
            }
        }

        projects.sort();
        Ok(projects)
    }

    pub fn detect_project_type(&self, path: &Path) -> ProjectType {
        if path.join("package.json").exists() {
            return ProjectType::Node;
        }
        
        if path.join("Cargo.toml").exists() {
            return ProjectType::Rust;
        }
        
        if path.join("requirements.txt").exists() || path.join("setup.py").exists() {
            return ProjectType::Python;
        }
        
        if path.join("go.mod").exists() {
            return ProjectType::Go;
        }
        
        if path.join("pubspec.yaml").exists() {
            return ProjectType::Flutter;
        }
        
        if path.join("build.gradle").exists() || path.join("pom.xml").exists() {
            return ProjectType::Java;
        }

        ProjectType::Unknown
    }

    pub fn get_run_command(&self, path: &Path) -> Option<String> {
        match self.detect_project_type(path) {
            ProjectType::Node => {
                if path.join("package.json").exists() {
                    Some("npm run dev".to_string())
                } else {
                    None
                }
            }
            ProjectType::Rust => Some("cargo run".to_string()),
            ProjectType::Python => {
                if path.join("main.py").exists() {
                    Some("python main.py".to_string())
                } else if path.join("app.py").exists() {
                    Some("python app.py".to_string())
                } else {
                    None
                }
            }
            ProjectType::Go => Some("go run .".to_string()),
            ProjectType::Flutter => Some("flutter run".to_string()),
            ProjectType::Java => Some("./gradlew run".to_string()),
            ProjectType::Unknown => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ProjectType {
    Node,
    Rust,
    Python,
    Go,
    Flutter,
    Java,
    Unknown,
}

impl ProjectType {
    pub fn as_str(&self) -> &str {
        match self {
            ProjectType::Node => "Node.js",
            ProjectType::Rust => "Rust",
            ProjectType::Python => "Python",
            ProjectType::Go => "Go",
            ProjectType::Flutter => "Flutter",
            ProjectType::Java => "Java",
            ProjectType::Unknown => "Unknown",
        }
    }

    pub fn emoji(&self) -> &str {
        match self {
            ProjectType::Node => "📦",
            ProjectType::Rust => "🦀",
            ProjectType::Python => "🐍",
            ProjectType::Go => "🐹",
            ProjectType::Flutter => "🎯",
            ProjectType::Java => "☕",
            ProjectType::Unknown => "📂",
        }
    }
}
