use anyhow::Result;
use std::path::Path;
use tempfile::TempDir;
use tokio::fs;
use tokio::process::Command;

pub async fn create_test_workspace() -> Result<TempDir> {
    let temp_dir = TempDir::new()?;
    let workspace_path = temp_dir.path();
    
    // Initialize git repository
    init_git_repo(workspace_path).await?;
    
    Ok(temp_dir)
}

pub async fn create_simple_test_workspace() -> Result<TempDir> {
    let temp_dir = TempDir::new()?;
    let workspace_path = temp_dir.path();
    
    // Just create a simple directory without git for problematic tests
    fs::write(workspace_path.join("README.md"), "# Test Project").await?;
    
    Ok(temp_dir)
}

pub async fn init_git_repo(path: &Path) -> Result<()> {
    // Initialize git
    let output = Command::new("git")
        .arg("init")
        .current_dir(path)
        .output()
        .await?;
    
    if !output.status.success() {
        anyhow::bail!("Failed to init git repo: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    // Configure git user for tests
    let _ = Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(path)
        .output()
        .await?;
        
    let _ = Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(path)
        .output()
        .await?;
    
    // Create initial commit
    fs::write(path.join("README.md"), "# Test Project").await?;
    
    let _ = Command::new("git")
        .args(["add", "."])
        .current_dir(path)
        .output()
        .await?;
        
    let commit_output = Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(path)
        .output()
        .await?;
        
    if !commit_output.status.success() {
        println!("Git commit warning: {}", String::from_utf8_lossy(&commit_output.stderr));
        // Don't fail on commit issues in tests
    }
    
    Ok(())
}