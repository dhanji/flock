use anyhow::{Context, Result};
use clap::Parser;
use std::time::Duration;
use tracing::info;

pub mod cli;
pub mod decomposer;
pub mod executor;
pub mod logger;
pub mod workspace;

use cli::Args;
use decomposer::RequirementsDecomposer;
use executor::ParallelExecutor;
use logger::FlockLogger;
use workspace::WorkspaceManager;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    let args = Args::parse();
    
    // Determine G3 path
    let g3_path = args.g3_path.clone().unwrap_or_else(|| dirs::home_dir().unwrap().join("src/g3"));
    
    // Validate workspace is a git repo
    WorkspaceManager::validate_git_repo(&args.workspace)?;
    
    // Validate CLI arguments after workspace validation
    if let Err(e) = args.validate() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
    
    // Read requirements file
    let requirements_path = args.workspace.join("flock_requirements.md");
    if !requirements_path.exists() {
        anyhow::bail!("flock_requirements.md not found in workspace directory");
    }
    
    let requirements_content = std::fs::read_to_string(&requirements_path)
        .context("Failed to read flock_requirements.md")?;
    
    // Validate requirements file structure
    if requirements_content.trim().is_empty() {
        anyhow::bail!("flock_requirements.md is empty");
    }
    
    // Extract project name from title
    let project_name = extract_project_name(&requirements_content)?;
    info!("Extracted project name: {}", project_name);
    
    // Initialize logger with extracted project name
    let logger = FlockLogger::new_with_project_name(&project_name)?;
    
    // Initialize components
    let decomposer = RequirementsDecomposer::with_g3_path(g3_path.clone());
    let workspace_manager = WorkspaceManager::new(&project_name);
    let executor = ParallelExecutor::with_g3_path(logger.clone(), g3_path);
    
    // Decompose requirements into chunks
    info!("Validating G3 availability before decomposition...");
    decomposer.validate_g3_available().await
        .context("G3 is not available for decomposition")?;
    
    info!("Decomposing requirements into {} chunks", args.chunks);
    let chunks = decomposer.decompose(&requirements_content, args.chunks).await?;
    
    // Validate chunk completeness
    info!("Validating chunk completeness...");
    decomposer.validate_chunk_completeness(&chunks, &requirements_content)?;
    
    // Print chunk summaries
    println!("\n=== Chunk Summary ===");
    for (i, chunk) in chunks.iter().enumerate() {
        println!("Chunk {}: {}", i + 1, chunk.summary);
    }
    println!("======================\n");
    
    // Create workspace copies and execute
    let chunk_dirs = workspace_manager.create_chunk_workspaces(&args.workspace, &chunks).await?;
    
    // Execute chunks in parallel
    let results = executor.execute_chunks(chunk_dirs, &project_name).await?;
    
    // Generate final report
    generate_final_report(&results, &project_name);
    
    Ok(())
}

fn extract_project_name(content: &str) -> Result<String> {
    let lines: Vec<&str> = content.lines().collect();
    for line in lines {
        if line.starts_with("# ") || line.starts_with("## ") {
            let title = line.trim_start_matches('#').trim();
            // Convert to valid directory name
            let name = title
                .to_lowercase()
                .replace(' ', "_")
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            return Ok(name);
        }
    }
    anyhow::bail!("Could not extract project name from requirements file")
}

fn generate_final_report(results: &[executor::ChunkResult], project_name: &str) {
    println!("\n=== Final Report for {} ===", project_name);
    
    let successful = results.iter().filter(|r| r.success).count();
    let failed = results.len() - successful;
    
    println!("Total chunks: {}", results.len());
    println!("Successful: {}", successful);
    println!("Failed: {}", failed);
    
    let total_execution_time: Duration = results.iter().map(|r| r.execution_time).sum();
    println!("Total execution time: {:.2}s", total_execution_time.as_secs_f64());
    
    if successful > 0 {
        println!("\nSuccessful chunks:");
        for result in results.iter().filter(|r| r.success) {
            println!("- Chunk {}: {} git changes, {:.2}s execution time", 
                    result.chunk_id, 
                    result.git_changes.len(),
                    result.execution_time.as_secs_f64());
            if !result.git_changes.is_empty() {
                println!("  Git changes: {}", result.git_changes.join(", "));
            }
            if !result.has_git_diff {
                println!("  ⚠️  WARNING: No git changes detected!");
            }
        }
    }
    
    if failed > 0 {
        println!("\nFailed chunks:");
        for result in results.iter().filter(|r| !r.success) {
            println!("- Chunk {} ({}s): {}", 
                    result.chunk_id, 
                    result.execution_time.as_secs_f64(),
                    result.error.as_deref().unwrap_or("Unknown error"));
            
            // Show workspace path for debugging
            println!("  Workspace: {}", result.workspace_path.display());
            
            // Show any partial output that was captured
            if !result.g3_output.is_empty() {
                let preview = if result.g3_output.len() > 100 {
                    format!("{}...", &result.g3_output[..100])
                } else {
                    result.g3_output.clone()
                };
                println!("  Partial output: {}", preview.replace('\n', " "));
            }
        }
    }
    
    println!("\nWorkspace locations:");
    for result in results {
        println!("- Chunk {}: {}", result.chunk_id, result.workspace_path.display());
        if result.success && !result.g3_output.is_empty() {
            let output_preview = if result.g3_output.len() > 200 {
                format!("{}...", &result.g3_output[..200])
            } else {
                result.g3_output.clone()
            };
            println!("  G3 output preview: {}", output_preview.replace('\n', " "));
        }
    }
    
    println!("=========================\n");
}