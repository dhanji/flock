use anyhow::{Context, Result};
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use tracing::error;

#[derive(Clone)]
pub struct FlockLogger {
    log_file_path: PathBuf,
}

impl FlockLogger {
    pub fn new_with_project_name(project_name: &str) -> Result<Self> {
        let home_dir = dirs::home_dir().context("Could not find home directory")?;
        let g3_dir = home_dir.join(".g3");
        
        // Create .g3 directory if it doesn't exist
        std::fs::create_dir_all(&g3_dir).context("Failed to create .g3 directory")?;
        
        // Generate log file name with project name and timestamp
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let log_file_name = format!("flock_{}_{}.jsonl", project_name, timestamp);
        let log_file_path = g3_dir.join(log_file_name);
        
        // Create the log file
        std::fs::File::create(&log_file_path)
            .context("Failed to create log file")?;
            
        Ok(Self { log_file_path })
    }
    
    // Backward compatibility method
    pub fn new(workspace: &Path) -> Result<Self> {
        let project_name = workspace
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        Self::new_with_project_name(project_name)
    }
    
    pub fn log_event(&self, event: Value) {
        if let Err(e) = self.write_log_entry(event) {
            error!("Failed to write log entry: {}", e);
        }
    }
    
    fn write_log_entry(&self, event: Value) -> Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file_path)
            .context("Failed to open log file")?;
            
        let log_line = serde_json::to_string(&event)
            .context("Failed to serialize log event")?;
            
        writeln!(file, "{}", log_line)
            .context("Failed to write to log file")?;
            
        file.flush().context("Failed to flush log file")?;
        
        Ok(())
    }
    
    pub fn get_log_path(&self) -> &Path {
        &self.log_file_path
    }
}