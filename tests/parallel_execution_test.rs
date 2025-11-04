use anyhow::Result;
use tempfile::TempDir;
use tokio::fs;
use std::time::Duration;

mod common;

use common::*;

#[tokio::test]
async fn test_git_diff_validation_comprehensive() -> Result<()> {
    // This test specifically validates git diff detection as mentioned in coach feedback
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
    
    let workspace_manager = flock::WorkspaceManager::new("git_diff_test");
    
    let chunks = vec![
        flock::RequirementChunk {
            id: 1,
            summary: "Test chunk for git diff validation".to_string(),
            content: r#"# Git Diff Test Chunk
            
## Requirements
This chunk tests git diff validation functionality.

## Architecture
Implement proper git change tracking.

## Security
Ensure secure git operations.

## Testing
Validate git diff detection works correctly.
"#.to_string(),
        },
    ];
    
    let chunk_dirs = workspace_manager
        .create_chunk_workspaces(workspace_path, &chunks)
        .await?;
    
    assert_eq!(chunk_dirs.len(), 1);
    let chunk_dir = &chunk_dirs[0];
    
    // Verify initial state - should be clean
    let initial_status = tokio::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(chunk_dir)
        .output()
        .await?;
    
    assert!(initial_status.status.success());
    let initial_output = String::from_utf8_lossy(&initial_status.stdout);
    println!("Initial git status: '{}'", initial_output);
    
    // Simulate G3 work by creating and modifying files
    fs::write(chunk_dir.join("new_file.md"), "# New file created by G3\n\nThis file was created during autonomous execution.").await?;
    fs::write(chunk_dir.join("src/new_module.rs"), "// New module created by G3\npub fn new_function() {}").await?;
    
    // Modify existing file
    let existing_content = fs::read_to_string(chunk_dir.join("src/lib.rs")).await?;
    let modified_content = format!("{}\n\n// Modified by G3\npub fn g3_added_function() {{}}", existing_content);
    fs::write(chunk_dir.join("src/lib.rs"), modified_content).await?;
    
    // Check git status after changes
    let final_status = tokio::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(chunk_dir)
        .output()
        .await?;
    
    assert!(final_status.status.success());
    let final_output = String::from_utf8_lossy(&final_status.stdout);
    println!("Final git status: '{}'", final_output);
    
    // Validate that changes were detected
    assert!(!final_output.trim().is_empty(), "Should have git changes after simulated G3 work");
    
    // Parse the changes
    let changes: Vec<String> = final_output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.to_string())
        .collect();
    
    assert!(changes.len() >= 3, "Should have at least 3 changed files");
    
    // Verify specific files are detected
    let changes_text = final_output.to_lowercase();
    assert!(changes_text.contains("new_file.md"), "Should detect new_file.md");
    assert!(changes_text.contains("new_module.rs"), "Should detect new_module.rs");
    assert!(changes_text.contains("lib.rs"), "Should detect modified lib.rs");
    
    // Test the same detection method used by the executor
    let has_changes = !final_output.trim().is_empty();
    assert!(has_changes, "Executor's git diff detection should work");
    
    println!("✅ Git diff validation test completed successfully!");
    println!("   - {} files changed", changes.len());
    println!("   - Changes detected: {}", changes.join(", "));
    
    Ok(())
}

#[tokio::test]
async fn test_workspace_creation_with_git_validation() -> Result<()> {
    // Test workspace creation and git validation as mentioned in coach feedback
    let temp_dir = create_test_workspace().await?;
    let workspace_path = temp_dir.path();
    
    // Test git validation
    let result = flock::WorkspaceManager::validate_git_repo(workspace_path);
    assert!(result.is_ok(), "Should validate git repo successfully");
    
    // Create test files
    fs::write(workspace_path.join("test_file.txt"), "test content").await?;
    fs::create_dir_all(workspace_path.join("src")).await?;
    fs::write(workspace_path.join("src/main.rs"), "fn main() {}").await?;
    
    // Commit files
    let _ = tokio::process::Command::new("git")
        .args(["add", "."])
        .current_dir(workspace_path)
        .output()
        .await?;
        
    let _ = tokio::process::Command::new("git")
        .args(["commit", "-m", "Add test files"])
        .current_dir(workspace_path)
        .output()
        .await?;
    
    let workspace_manager = flock::WorkspaceManager::new("test_workspace_creation");
    
    let chunks = vec![
        flock::RequirementChunk {
            id: 1,
            summary: "Test chunk for workspace creation".to_string(),
            content: r#"# Workspace Creation Test
            
## Requirements
This chunk tests workspace creation functionality.

## Architecture
Implement proper workspace management.

## Security
Ensure secure file operations.

## Testing
Validate workspace creation works correctly.
"#.to_string(),
        },
        flock::RequirementChunk {
            id: 2,
            summary: "Second test chunk".to_string(),
            content: r#"# Second Test Chunk
            
## Requirements
This is the second chunk for testing.

## Architecture
Implement additional functionality.

## Performance
Optimize for speed and efficiency.

## Testing
Validate second chunk works correctly.
"#.to_string(),
        },
    ];
    
    let chunk_dirs = workspace_manager
        .create_chunk_workspaces(workspace_path, &chunks)
        .await?;
    
    assert_eq!(chunk_dirs.len(), 2);
    
    // Verify each chunk directory
    for (i, chunk_dir) in chunk_dirs.iter().enumerate() {
        let chunk_id = i + 1;
        
        // Verify directory structure
        assert!(chunk_dir.exists(), "Chunk {} directory should exist", chunk_id);
        assert!(chunk_dir.join(".git").exists(), "Chunk {} should have .git directory", chunk_id);
        assert!(chunk_dir.join("requirements.md").exists(), "Chunk {} should have requirements.md", chunk_id);
        assert!(chunk_dir.join("src/main.rs").exists(), "Chunk {} should have copied src/main.rs", chunk_id);
        assert!(chunk_dir.join("test_file.txt").exists(), "Chunk {} should have copied test_file.txt", chunk_id);
        
        // Verify requirements.md contains chunk-specific content
        let chunk_requirements = fs::read_to_string(chunk_dir.join("requirements.md")).await?;
        assert!(chunk_requirements.contains(&chunks[i].content), "Chunk {} requirements should contain chunk content", chunk_id);
        
        // Verify git repository is functional
        let git_status = tokio::process::Command::new("git")
            .args(["status"])
            .current_dir(chunk_dir)
            .output()
            .await?;
        assert!(git_status.status.success(), "Git status should work in chunk {} directory", chunk_id);
        
        // Verify git log shows commits
        let git_log = tokio::process::Command::new("git")
            .args(["log", "--oneline"])
            .current_dir(chunk_dir)
            .output()
            .await?;
        assert!(git_log.status.success(), "Git log should work in chunk {} directory", chunk_id);
        
        let log_output = String::from_utf8_lossy(&git_log.stdout);
        assert!(!log_output.trim().is_empty(), "Chunk {} should have git history", chunk_id);
    }
    
    println!("✅ Workspace creation with git validation test completed successfully!");
    println!("   - {} chunk directories created", chunk_dirs.len());
    println!("   - All directories have functional git repositories");
    println!("   - All files copied correctly");
    
    Ok(())
}

#[tokio::test]
async fn test_chunk_completeness_validation_detailed() -> Result<()> {
    // Test chunk completeness validation as mentioned in coach feedback
    let decomposer = flock::RequirementsDecomposer::new();
    
    let original_requirements = r#"# E-commerce Platform
    
Build a comprehensive e-commerce platform with the following requirements:
    
## Architecture
Implement microservices architecture with proper service boundaries.

## Security
Implement OAuth2 authentication and role-based authorization.

## Database
Use PostgreSQL with proper indexing and query optimization.

## API
Create RESTful APIs with OpenAPI documentation.

## Performance
Optimize for sub-200ms response times.

## Testing
Implement comprehensive test coverage including unit, integration, and e2e tests.
"#;
    
    // Test with good chunks that preserve foundational instructions
    let good_chunks = vec![
        flock::RequirementChunk {
            id: 1,
            summary: "Backend services with authentication".to_string(),
            content: r#"# Backend Services
            
## Architecture
Implement microservices architecture for user management and product catalog.

## Security
Implement OAuth2 authentication with JWT tokens.

## Database
Design PostgreSQL schemas for users and products with proper indexing.

## API
Create RESTful APIs for user management with OpenAPI documentation.

## Testing
Implement unit and integration tests for all services.
"#.to_string(),
        },
        flock::RequirementChunk {
            id: 2,
            summary: "Frontend and performance optimization".to_string(),
            content: r#"# Frontend and Performance
            
## Architecture
Implement responsive frontend with component-based architecture.

## Performance
Optimize for sub-200ms response times with caching strategies.

## Security
Implement secure authentication flows and CSRF protection.

## Testing
Implement e2e tests and performance testing.
"#.to_string(),
        },
    ];
    
    // This should pass validation
    let result = decomposer.validate_chunk_completeness(&good_chunks, original_requirements);
    assert!(result.is_ok(), "Good chunks should pass validation");
    
    // Test with bad chunks that don't preserve foundational instructions
    let bad_chunks = vec![
        flock::RequirementChunk {
            id: 1,
            summary: "Incomplete chunk".to_string(),
            content: "# Simple Task\nJust do something basic.".to_string(), // Too short, missing foundational elements
        },
    ];
    
    // This should fail validation due to insufficient content
    let result = decomposer.validate_chunk_completeness(&bad_chunks, original_requirements);
    assert!(result.is_err(), "Bad chunks should fail validation");
    
    // Test with empty chunks
    let empty_chunks = vec![];
    let result = decomposer.validate_chunk_completeness(&empty_chunks, original_requirements);
    assert!(result.is_err(), "Empty chunks should fail validation");
    
    // Test with chunks missing summaries
    let chunks_no_summary = vec![
        flock::RequirementChunk {
            id: 1,
            summary: "".to_string(), // Empty summary
            content: r#"# Valid Content
            
## Architecture
Implement microservices architecture.

## Security
Implement authentication.

## Testing
Implement comprehensive tests.
"#.to_string(),
        },
    ];
    
    let result = decomposer.validate_chunk_completeness(&chunks_no_summary, original_requirements);
    assert!(result.is_err(), "Chunks with empty summaries should fail validation");
    
    println!("✅ Chunk completeness validation test completed successfully!");
    println!("   - Good chunks passed validation");
    println!("   - Bad chunks failed validation as expected");
    println!("   - Empty chunks failed validation as expected");
    println!("   - Chunks with empty summaries failed validation as expected");
    
    Ok(())
}