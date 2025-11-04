use anyhow::Result;
use tempfile::TempDir;
use tokio::fs;

mod common;

use common::*;

#[tokio::test]
async fn test_cli_validation_fixes() -> Result<()> {
    // Test CLI argument validation
    let args = flock::cli::Args {
        workspace: std::path::PathBuf::new(), // Empty path
        chunks: 0, // Invalid chunk count
        g3_path: None,
    };
    
    let result = args.validate();
    assert!(result.is_err(), "Should fail validation with empty workspace and zero chunks");
    
    // Test with valid workspace but zero chunks
    let temp_dir = create_test_workspace().await?;
    let args = flock::cli::Args {
        workspace: temp_dir.path().to_path_buf(),
        chunks: 0,
        g3_path: None,
    };
    
    let result = args.validate();
    assert!(result.is_err(), "Should fail validation with zero chunks");
    
    // Test with valid arguments
    let args = flock::cli::Args {
        workspace: temp_dir.path().to_path_buf(),
        chunks: 2,
        g3_path: None,
    };
    
    let result = args.validate();
    assert!(result.is_ok(), "Should pass validation with valid arguments");
    
    Ok(())
}

#[tokio::test]
async fn test_logger_with_project_name() -> Result<()> {
    // Test new logger creation method
    let logger = flock::FlockLogger::new_with_project_name("test_project")?;
    
    // Test logging an event
    logger.log_event(serde_json::json!({
        "event": "test_event",
        "message": "test message",
        "timestamp": chrono::Utc::now()
    }));
    
    // Verify log file path contains project name
    let log_path = logger.get_log_path();
    let log_filename = log_path.file_name().unwrap().to_str().unwrap();
    assert!(log_filename.contains("test_project"), "Log filename should contain project name");
    
    Ok(())
}

#[tokio::test]
async fn test_git_diff_validation_meaningful_changes() -> Result<()> {
    let temp_dir = create_test_workspace().await?;
    let workspace_path = temp_dir.path();
    
    // Create and commit initial files
    fs::write(workspace_path.join("test_file.txt"), "initial content").await?;
    fs::create_dir_all(workspace_path.join("src")).await?;
    fs::write(workspace_path.join("src/lib.rs"), "// Initial lib file").await?;
    
    let _ = tokio::process::Command::new("git")
        .args(["add", "."])
        .current_dir(workspace_path)
        .output()
        .await?;
        
    let _ = tokio::process::Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(workspace_path)
        .output()
        .await?;
    
    // Create meaningful changes
    fs::write(workspace_path.join("src/main.rs"), 
        "fn main() {\n    println!(\"Hello, world!\");\n    // This is a substantial change\n    let x = 42;\n    println!(\"The answer is {}\", x);\n}").await?;
    
    fs::write(workspace_path.join("Cargo.toml"), 
        "[package]\nname = \"test\"\nversion = \"0.1.0\"\nedition = \"2021\"").await?;
    
    // Check git status
    let status_output = tokio::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(workspace_path)
        .output()
        .await?;
    
    assert!(status_output.status.success());
    let status_text = String::from_utf8_lossy(&status_output.stdout);
    assert!(!status_text.trim().is_empty(), "Should have git changes");
    
    // Verify meaningful files are detected
    assert!(status_text.contains("main.rs") || status_text.contains("Cargo.toml"), 
           "Should detect meaningful file changes");
    
    Ok(())
}

#[tokio::test]
async fn test_chunk_validation_improvements() -> Result<()> {
    let decomposer = flock::RequirementsDecomposer::new();
    
    let original_requirements = r#"# Test Project
    
This project requires architecture and security considerations.

## Architecture
Implement microservices architecture.

## Security
Implement authentication and authorization.

## Testing
Implement comprehensive testing.
"#;
    
    // Test with good chunk
    let good_chunk = flock::RequirementChunk {
        id: 1,
        summary: "Complete implementation with architecture and security".to_string(),
        content: r#"# Implementation Requirements

## Architecture
Implement microservices architecture with proper service boundaries.

## Security
Implement authentication and authorization mechanisms.

## Testing
Implement unit and integration tests.

This chunk contains substantial content that covers the key requirements.
"#.to_string(),
    };
    
    let result = decomposer.validate_chunk_completeness(&[good_chunk], original_requirements);
    assert!(result.is_ok(), "Good chunk should pass validation");
    
    // Test with bad chunk (too short)
    let bad_chunk = flock::RequirementChunk {
        id: 1,
        summary: "Short".to_string(),
        content: "Too short".to_string(),
    };
    
    let result = decomposer.validate_chunk_completeness(&[bad_chunk], original_requirements);
    assert!(result.is_err(), "Short chunk should fail validation");
    
    // Test with empty summary
    let empty_summary_chunk = flock::RequirementChunk {
        id: 1,
        summary: "".to_string(),
        content: "This chunk has enough content to pass the length check but has an empty summary which should cause validation to fail.".to_string(),
    };
    
    let result = decomposer.validate_chunk_completeness(&[empty_summary_chunk], original_requirements);
    assert!(result.is_err(), "Chunk with empty summary should fail validation");
    
    Ok(())
}
