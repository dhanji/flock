use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::process::Command;
use tokio::time::{Duration, timeout};
use tracing::{info, error, warn};
use uuid::Uuid;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::logger::FlockLogger;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkResult {
    pub chunk_id: usize,
    pub workspace_path: PathBuf,
    pub success: bool,
    pub error: Option<String>,
    pub execution_time: Duration,
    pub has_git_diff: bool,
    pub g3_output: String,
    pub git_changes: Vec<String>,
}

pub struct ParallelExecutor {
    logger: FlockLogger,
    g3_path: PathBuf,
}

impl ParallelExecutor {
    pub fn new(logger: FlockLogger) -> Self {
        Self {
            logger,
            g3_path: dirs::home_dir().unwrap().join("src/g3"),
        }
    }
    
    pub fn with_g3_path(logger: FlockLogger, g3_path: PathBuf) -> Self {
        Self {
            logger,
            g3_path,
        }
    }
    
    pub async fn execute_chunks(
        &self,
        chunk_dirs: Vec<PathBuf>,
        project_name: &str,
    ) -> Result<Vec<ChunkResult>> {
        // Validate G3 binary exists before starting parallel execution
        let g3_binary = self.g3_path.join("dist/g3");
        if !g3_binary.exists() {
            anyhow::bail!("G3 binary not found at {}. Please ensure G3 is built before running flock.", g3_binary.display());
        }
        
        let mut handles = Vec::new();
        
        info!("Starting parallel execution of {} chunks", chunk_dirs.len());
        
        // Shared progress tracking
        let completed_chunks = Arc::new(AtomicUsize::new(0));
        
        // Spawn tasks for each chunk
        for (i, chunk_dir) in chunk_dirs.into_iter().enumerate() {
            let chunk_id = i + 1;
            let g3_path = self.g3_path.clone();
            let logger = self.logger.clone();
            let project_name = project_name.to_string();
            let completed_counter = completed_chunks.clone();
            
            let handle = tokio::spawn(async move {
                Self::execute_single_chunk(chunk_id, chunk_dir, g3_path, logger, &project_name, completed_counter).await
            });
            
            handles.push(handle);
        }
        
        // Start progress monitoring
        let num_handles = handles.len();
        let progress_counter = completed_chunks.clone();
        let _progress_handle = tokio::spawn(async move {
            Self::monitor_progress(num_handles, progress_counter).await;
        });
        
        // Wait for all chunks to complete
        let mut results = Vec::new();
        for handle in handles {
            match handle.await {
                Ok(result) => results.push(result),
                Err(e) => {
                    error!("Task join error: {}", e);
                    results.push(ChunkResult {
                        chunk_id: 0,
                        workspace_path: PathBuf::new(),
                        success: false,
                        error: Some(format!("Task join error: {}", e)),
                        execution_time: Duration::from_secs(0),
                        has_git_diff: false,
                        g3_output: String::new(),
                        git_changes: Vec::new(),
                    });
                }
            }
        }
        
        Ok(results)
    }
    
    async fn execute_single_chunk(
        chunk_id: usize,
        chunk_dir: PathBuf,
        g3_path: PathBuf,
        logger: FlockLogger,
        _project_name: &str,
        completed_counter: Arc<AtomicUsize>,
    ) -> ChunkResult {
        let start_time = std::time::Instant::now();
        let execution_id = Uuid::new_v4();
        
        logger.log_event(serde_json::json!({
            "event": "chunk_start",
            "chunk_id": chunk_id,
            "workspace_path": chunk_dir,
            "execution_id": execution_id.to_string(),
            "timestamp": chrono::Utc::now()
        }));
        
        info!("Starting chunk {} in {}", chunk_id, chunk_dir.display());
        
        let result = match Self::run_g3_autonomous_with_timeout(&chunk_dir, &g3_path, Duration::from_secs(3600)).await {
            Ok(g3_output) => {
                let (has_diff, git_changes) = Self::check_git_diff_detailed(&chunk_dir).await.unwrap_or((false, Vec::new()));
                if !has_diff {
                    error!("Chunk {} completed but no git changes detected", chunk_id);
                }
                ChunkResult {
                    chunk_id,
                    workspace_path: chunk_dir.clone(),
                    success: true,
                    error: None,
                    execution_time: start_time.elapsed(),
                    has_git_diff: has_diff,
                    g3_output,
                    git_changes,
                }
            }
            Err(e) => {
                error!("Chunk {} failed: {}", chunk_id, e);
                ChunkResult {
                    chunk_id,
                    workspace_path: chunk_dir.clone(),
                    success: false,
                    error: Some(e.to_string()),
                    execution_time: start_time.elapsed(),
                    has_git_diff: false,
                    g3_output: String::new(),
                    git_changes: Vec::new(),
                }
            }
        };
        
        logger.log_event(serde_json::json!({
            "event": "chunk_complete",
            "chunk_id": chunk_id,
            "success": result.success,
            "error": result.error,
            "execution_time_secs": result.execution_time.as_secs(),
            "has_git_diff": result.has_git_diff,
            "git_changes_count": result.git_changes.len(),
            "g3_output_length": result.g3_output.len(),
            "execution_id": execution_id.to_string(),
            "timestamp": chrono::Utc::now()
        }));
        
        info!(
            "Chunk {} completed in {:.2}s (success: {})",
            chunk_id,
            result.execution_time.as_secs_f64(),
            result.success
        );
        
        // Update progress counter
        completed_counter.fetch_add(1, Ordering::Relaxed);
        
        result
    }
    
    async fn run_g3_autonomous_with_timeout(chunk_dir: &Path, g3_path: &Path, timeout_duration: Duration) -> Result<String> {
        let result = timeout(timeout_duration, Self::run_g3_autonomous_with_output(chunk_dir, g3_path))
            .await
            .context(format!("G3 execution timed out after {} seconds", timeout_duration.as_secs()));
            
        match result {
            Ok(output) => output,
            Err(e) => {
                error!("G3 execution timed out in {}", chunk_dir.display());
                Err(e)
            }
        }
    }
    
    async fn run_g3_autonomous_with_output(chunk_dir: &Path, g3_path: &Path) -> Result<String> {
        let g3_binary = g3_path.join("dist/g3");
        
        if !g3_binary.exists() {
            anyhow::bail!("G3 binary not found at {}. Please ensure G3 is built.", g3_binary.display());
        }
        
        let mut child = Command::new(&g3_binary)
            .arg("--autonomous")
            .current_dir(chunk_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn g3 process")?;
            
        let stdout = child.stdout.take().context("Failed to get stdout")?;
        let stderr = child.stderr.take().context("Failed to get stderr")?;
        
        let mut stdout_reader = BufReader::new(stdout);
        let mut stderr_reader = BufReader::new(stderr);
        
        let mut output_lines = Vec::new();
        let mut error_lines = Vec::new();
        
        // Read output in real-time
        let stdout_task = tokio::spawn(async move {
            let mut line = String::new();
            while stdout_reader.read_line(&mut line).await.unwrap_or(0) > 0 {
                info!("G3 stdout: {}", line.trim());
                output_lines.push(line.clone());
                line.clear();
            }
            output_lines
        });
        
        let stderr_task = tokio::spawn(async move {
            let mut line = String::new();
            while stderr_reader.read_line(&mut line).await.unwrap_or(0) > 0 {
                error!("G3 stderr: {}", line.trim());
                error_lines.push(line.clone());
                line.clear();
            }
            error_lines
        });
        
        let status = child.wait().await.context("Failed to wait for g3 process")?;
        
        let stdout_lines = stdout_task.await.context("Failed to read stdout")?;
        let stderr_lines = stderr_task.await.context("Failed to read stderr")?;
        
        let combined_output = stdout_lines.join("");
        let combined_errors = stderr_lines.join("");
            
        if !status.success() {
            anyhow::bail!("g3 execution failed with exit code {}:\nstdout: {}\nstderr: {}", 
                         status.code().unwrap_or(-1), combined_output, combined_errors);
        }
        
        Ok(combined_output)
    }
    
    async fn check_git_diff_detailed(chunk_dir: &Path) -> Result<(bool, Vec<String>)> {
        // Check for any changes (staged or unstaged)
        
        // First, check for unstaged changes
        let add_output = Command::new("git")
            .args(["add", "."])
            .current_dir(chunk_dir)
            .output()
            .await;
            
        if let Err(e) = add_output {
            warn!("Failed to stage changes in {}: {}", chunk_dir.display(), e);
        }
        
        // Check for staged changes after adding
        let output = Command::new("git")
            .args(["diff", "--cached", "--name-only"])
            .current_dir(chunk_dir)
            .output()
            .await
            .context("Failed to check git status")?;
            
        if !output.status.success() {
            warn!("Git diff command failed in {}", chunk_dir.display());
            // Fallback to git status check
            return Self::fallback_git_status_check(chunk_dir).await;
        }
        
        let diff_output = String::from_utf8_lossy(&output.stdout);
        let staged_changes: Vec<String> = diff_output
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.to_string())
            .collect();
            
        // Also check for any remaining unstaged changes
        let status_output = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(chunk_dir)
            .output()
            .await
            .context("Failed to check git status")?;
            
        let unstaged_changes: Vec<String> = if status_output.status.success() {
            String::from_utf8_lossy(&status_output.stdout)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| line.to_string())
                .collect()
        } else {
            Vec::new()
        };
        
        // Combine staged and unstaged changes, removing duplicates
        let mut all_changes = staged_changes.clone();
        all_changes.extend(unstaged_changes);
        all_changes.sort();
        all_changes.dedup();
        
        let has_changes = !all_changes.is_empty();
        
        // Validate that changes are meaningful (not just whitespace or trivial)
        if has_changes {
            let meaningful_changes = Self::validate_meaningful_changes(chunk_dir, &all_changes).await;
            if !meaningful_changes {
                warn!("Git changes detected but they appear to be non-meaningful in {}", chunk_dir.display());
                return Ok((false, all_changes));
            }
        }
        
        if has_changes {
            info!("Git changes detected in {}: {} files", chunk_dir.display(), all_changes.len());
            // Log some details about the changes for debugging
            for change in &all_changes {
                info!("  Changed file: {}", change);
            }
        }
            
        Ok((has_changes, all_changes))
    }
    
    async fn fallback_git_status_check(chunk_dir: &Path) -> Result<(bool, Vec<String>)> {
        let output = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(chunk_dir)
            .output()
            .await
            .context("Failed to check git status")?;
            
        if !output.status.success() {
            return Ok((false, Vec::new()));
        }
        
        let status_output = String::from_utf8_lossy(&output.stdout);
        let changes: Vec<String> = status_output
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.to_string())
            .collect();
            
        Ok((!changes.is_empty(), changes))
    }
    
    async fn validate_meaningful_changes(chunk_dir: &Path, changes: &[String]) -> bool {
        // Check if any of the changes represent meaningful work
        let meaningful_extensions = ["rs", "py", "js", "ts", "java", "cpp", "c", "go", "md", "txt", "json", "yaml", "yml", "toml"];
        let meaningful_files = ["Cargo.toml", "package.json", "requirements.txt", "Dockerfile", "README.md"];
        
        for change in changes {
            // Skip git internal files and common non-meaningful files
            if change.starts_with(".git/") || change.contains(".DS_Store") || change.contains("Thumbs.db") {
                continue;
            }
            
            // Check for meaningful file extensions
            if let Some(extension) = std::path::Path::new(change).extension().and_then(|e| e.to_str()) {
                if meaningful_extensions.contains(&extension) {
                    // For code files, check if they have substantial content
                    if let Ok(content) = tokio::fs::read_to_string(chunk_dir.join(change)).await {
                        if content.trim().len() > 50 { // More than just a trivial file
                            return true;
                        }
                    }
                }
            }
            
            // Check for meaningful filenames
            if let Some(filename) = std::path::Path::new(change).file_name().and_then(|f| f.to_str()) {
                if meaningful_files.contains(&filename) {
                    return true;
                }
            }
            
            // If it's a new directory with files, consider it meaningful
            let file_path = chunk_dir.join(change);
            if file_path.is_dir() && file_path.read_dir().map(|mut d| d.next().is_some()).unwrap_or(false) {
                return true;
            }
        }
        
        false
    }
    
    async fn monitor_progress(total_chunks: usize, completed_counter: Arc<AtomicUsize>) {
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        let mut last_completed = 0;
        
        loop {
            interval.tick().await;
            let completed = completed_counter.load(Ordering::Relaxed);
            
            // Only log if there's been progress or it's the first check
            if completed != last_completed {
                let remaining = total_chunks.saturating_sub(completed);
                info!("Progress: {}/{} chunks completed, {} still running", completed, total_chunks, remaining);
                last_completed = completed;
            }
            
            // Exit when all chunks are completed
            if completed >= total_chunks {
                info!("All {} chunks completed", total_chunks);
                break;
            }
        }
    }
}