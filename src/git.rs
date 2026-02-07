use anyhow::{Context, Result};
use git2::{Repository, StatusOptions};
use std::path::Path;

/// Verifica si un directorio es un repositorio Git
pub fn is_git_repo(path: &Path) -> bool {
    Repository::open(path).is_ok()
}

/// Obtiene el estado del repositorio Git
pub fn get_status(path: &Path) -> Result<String> {
    let repo = Repository::open(path).context("No es un repositorio Git")?;
    
    let head = repo.head().context("No se pudo obtener HEAD")?;
    let branch = head
        .shorthand()
        .unwrap_or("detached")
        .to_string();
    
    let mut opts = StatusOptions::new();
    opts.include_untracked(true);
    
    let statuses = repo.statuses(Some(&mut opts))?;
    let changes_count = statuses.len();
    
    // Contar commits sin push
    let mut unpushed = 0;
    if let Ok(head) = repo.head() {
        if let Some(head_name) = head.name() {
            if let Ok(upstream) = repo.find_branch(head_name, git2::BranchType::Remote) {
                if let (Some(local_oid), Some(upstream_oid)) = (head.target(), upstream.get().target()) {
                    let _local_commit = repo.find_commit(local_oid)?;
                    let _upstream_commit = repo.find_commit(upstream_oid)?;
                    
                    let mut revwalk = repo.revwalk()?;
                    revwalk.push(local_oid)?;
                    revwalk.hide(upstream_oid)?;
                    unpushed = revwalk.count();
                }
            }
        }
    }
    
    Ok(format!(
        "Branch: {} | Cambios: {} | Sin push: {}",
        branch, changes_count, unpushed
    ))
}

/// Hace un commit rápido con todos los cambios
pub fn quick_commit(path: &Path, message: &str) -> Result<()> {
    let repo = Repository::open(path).context("No es un repositorio Git")?;
    
    // Verificar si hay cambios
    let statuses = repo.statuses(None)?;
    if statuses.is_empty() {
        anyhow::bail!("No hay cambios para commitear");
    }
    
    // Add all
    let mut index = repo.index()?;
    index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;
    
    // Commit
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;
    let parent_commit = repo.head()?.peel_to_commit()?;
    let signature = repo.signature()?;
    
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &tree,
        &[&parent_commit],
    )?;
    
    Ok(())
}

/// Push al remote
pub fn push(path: &Path) -> Result<()> {
    let repo = Repository::open(path).context("No es un repositorio Git")?;
    
    let mut remote = repo.find_remote("origin").context("No hay remote 'origin'")?;
    
    let head = repo.head()?;
    let branch = head.shorthand().context("No se pudo obtener branch")?;
    
    let refspec = format!("refs/heads/{}", branch);
    
    remote.push(&[refspec.as_str()], None)?;
    
    Ok(())
}

/// Inicializa un nuevo repositorio Git
pub fn init_repo(path: &Path) -> Result<()> {
    Repository::init(path)?;
    Ok(())
}

/// Agrega un remote
pub fn add_remote(path: &Path, name: &str, url: &str) -> Result<()> {
    let repo = Repository::open(path)?;
    repo.remote(name, url)?;
    Ok(())
}

/// Obtiene la URL del remote
pub fn get_remote_url(path: &Path) -> Result<Option<String>> {
    let repo = Repository::open(path)?;
    
    if let Ok(remote) = repo.find_remote("origin") {
        if let Some(url) = remote.url() {
            return Ok(Some(url.to_string()));
        }
    }
    
    Ok(None)
}
