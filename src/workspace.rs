use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;
use tracing::{info, warn};

use crate::decomposer::RequirementChunk;

pub struct WorkspaceManager {
    project_name: String,
    base_flock_dir: PathBuf,
}

impl WorkspaceManager {
    pub fn new(project_name: &str) -> Self {
        let home_dir = dirs::home_dir().expect("Could not find home directory");
        let base_flock_dir = home_dir.join("workspaces/flock");
        
        Self {
            project_name: project_name.to_string(),
            base_flock_dir,
        }
    }
    
    pub fn validate_git_repo(workspace: &Path) -> Result<()> {
        Self::validate_git_directory(workspace)?;
        Self::check_git_config(workspace)
    }
    
    fn validate_git_directory(workspace: &Path) -> Result<()> {
        let git_dir = workspace.join(".git");
        if !git_dir.exists() {
            anyhow::bail!(
                "Workspace directory '{}' is not a git repository. Please initialize git first.",
                workspace.display()
            );
        }
        Ok(())
    }
    
    fn check_git_config(workspace: &Path) -> Result<()> {
        // Check if git user.name is configured
        let name_check = std::process::Command::new("git")
            .args(["config", "user.name"])
            .current_dir(workspace)
            .output();
            
        let email_check = std::process::Command::new("git")
            .args(["config", "user.email"])
            .current_dir(workspace)
            .output();
            
        match (name_check, email_check) {
            (Ok(name), Ok(email)) if name.status.success() && email.status.success() => {
                info!("Git configuration validated");
                Ok(())
            }
            _ => {
                warn!("Git user.name or user.email not configured. This may cause issues with git operations.");
                Ok(()) // Don't fail, just warn
            }
        }
    }
    
    pub async fn create_chunk_workspaces(
        &self,
        source_workspace: &Path,
        chunks: &[RequirementChunk],
    ) -> Result<Vec<PathBuf>> {
        let project_dir = self.base_flock_dir.join(&self.project_name);
        
        // Create base project directory
        tokio::fs::create_dir_all(&project_dir)
            .await
            .context("Failed to create project directory")?;
            
        let mut chunk_dirs = Vec::new();
        
        for chunk in chunks {
            let chunk_dir = project_dir.join(format!("chunk_{}", chunk.id));
            
            info!("Creating workspace for chunk {} at {}", chunk.id, chunk_dir.display());
            
            // Remove existing chunk directory if it exists
            if chunk_dir.exists() {
                // Use std::fs for more reliable directory removal
                let chunk_dir_clone = chunk_dir.clone();
                tokio::task::spawn_blocking(move || {
                    if chunk_dir_clone.exists() {
                        std::fs::remove_dir_all(&chunk_dir_clone)
                    } else {
                        Ok(())
                    }
                })
                    .await
                    .context("Task join failed")?
                    .context("Failed to remove existing chunk directory")?;
            }
            
            // Copy entire workspace
            self.copy_workspace(source_workspace, &chunk_dir).await?;
            
            // Write chunk requirements as requirements.md
            let requirements_path = chunk_dir.join("requirements.md");
            tokio::fs::write(&requirements_path, &chunk.content)
                .await
                .context("Failed to write chunk requirements")?;
                
            // Initialize git in the chunk directory if it's not already a git repo
            self.ensure_git_repo(&chunk_dir).await?;
            
            chunk_dirs.push(chunk_dir);
        }
        
        Ok(chunk_dirs)
    }
    
    async fn copy_workspace(&self, source: &Path, dest: &Path) -> Result<()> {
        // Use fs_extra for recursive copy
        let mut options = fs_extra::dir::CopyOptions::new();
        options.overwrite = true;
        options.copy_inside = true;
        options.skip_exist = false;
        
        // Set more permissive options
        let mut file_options = fs_extra::file::CopyOptions::new();
        file_options.overwrite = true;
        
        // Copy in a blocking task since fs_extra is synchronous
        let source = source.to_path_buf();
        let dest = dest.to_path_buf();
        
        tokio::task::spawn_blocking(move || {
            // Create destination directory
            std::fs::create_dir_all(&dest)?;
            
            // Copy all contents from source to destination
            for entry in std::fs::read_dir(&source)? {
                let entry = entry?;
                let entry_path = entry.path();
                let file_name = entry.file_name();
                let dest_path = dest.join(&file_name);
                
                if entry_path.is_dir() {
                    // Handle .git directories specially
                    if file_name == ".git" {
                        // Copy .git directory but reinitialize to avoid permission issues
                        Self::copy_git_directory(&entry_path, &dest_path)?;
                    } else {
                        // Create destination directory first
                        std::fs::create_dir_all(&dest_path)?;
                        
                        // Copy directory contents recursively
                        if entry_path.read_dir()?.next().is_some() {
                            fs_extra::dir::copy(&entry_path, &dest_path.parent().unwrap(), &options)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
                        }
                    }
                } else {
                    if let Err(_) = std::fs::copy(&entry_path, &dest_path) {
                        // If copy fails, try reading and writing
                        let content = std::fs::read(&entry_path)?;
                        std::fs::write(&dest_path, content)?;
                    }
                }
            }
            
            Ok::<(), std::io::Error>(())
        })
        .await
        .context("Copy task failed")?
        .context("Failed to copy workspace")?;
        
        Ok(())
    }
    
    fn copy_git_directory(_source_git: &Path, _dest_git: &Path) -> std::io::Result<()> {
        // Instead of copying .git directory directly, we'll let ensure_git_repo handle it
        // This avoids permission issues with git internal files
        info!("Skipping .git directory copy - will be reinitialized in chunk workspace");
        Ok(())
    }
    
    async fn ensure_git_repo(&self, chunk_dir: &Path) -> Result<()> {
        let git_dir = chunk_dir.join(".git");
        
        // Always reinitialize git repo for clean state
        if git_dir.exists() {
            // Remove existing .git directory
            tokio::fs::remove_dir_all(&git_dir).await
                .context("Failed to remove existing .git directory")?;
        }
        
        {
            warn!("Initializing git repository in {}", chunk_dir.display());
            
            let output = Command::new("git")
                .arg("init")
                .current_dir(chunk_dir)
                .output()
                .await
                .context("Failed to initialize git repository")?;
                
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!("Git init failed: {}", stderr);
            }
            
            // Add all files to git
            let output = Command::new("git")
                .args(["add", "."])
                .current_dir(chunk_dir)
                .output()
                .await
                .context("Failed to add files to git")?;
                
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!("Git add failed: {}", stderr);
            }
            
            // Initial commit
            let output = Command::new("git")
                .args(["commit", "-m", "Initial commit from flock"])
                .current_dir(chunk_dir)
                .output()
                .await
                .context("Failed to create initial commit")?;
                
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!("Git commit failed: {}", stderr);
            }
        }
        
        Ok(())
    }
}