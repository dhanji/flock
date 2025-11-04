use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "flock")]
#[command(about = "A harness for running multiple g3 instances in parallel")]
pub struct Args {
    /// Workspace directory containing flock_requirements.md
    #[arg(long, help = "Path to workspace directory containing flock_requirements.md")]
    pub workspace: PathBuf,
    
    /// Number of chunks to decompose requirements into
    #[arg(long, help = "Number of chunks to decompose requirements into (must be > 0)")]
    pub chunks: usize,
    
    /// Path to G3 source directory (defaults to ~/src/g3)
    #[arg(long, help = "Path to G3 source directory")]
    pub g3_path: Option<PathBuf>,
}

impl Args {
    pub fn validate(&self) -> Result<(), String> {
        // Validate required arguments
        if self.workspace.as_os_str().is_empty() {
            return Err("--workspace flag is required".to_string());
        }
        
        if self.chunks == 0 {
            return Err("--chunks flag is required and must be greater than 0".to_string());
        }
        
        // Validate workspace exists
        if !self.workspace.exists() {
            return Err(format!("Workspace directory does not exist: {}", self.workspace.display()));
        }
        
        // Validate workspace is a directory
        if !self.workspace.is_dir() {
            return Err(format!("Workspace path is not a directory: {}", self.workspace.display()));
        }
        
        if self.chunks == 0 {
            return Err("Number of chunks must be greater than 0".to_string());
        }
        
        Ok(())
    }
}