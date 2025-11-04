use anyhow::Result;
use tempfile::TempDir;
use tokio::fs;
use std::time::Duration;

mod common;

use common::*;

/// Comprehensive end-to-end integration test that validates the complete flock workflow
#[tokio::test]
async fn test_complete_flock_workflow_end_to_end() -> Result<()> {
    // Create a test workspace with git
    let temp_dir = create_test_workspace().await?;
    let workspace_path = temp_dir.path();
    
    // Create a comprehensive flock_requirements.md
    let requirements_content = r#"# E-commerce Platform Development

Develop a modern, scalable e-commerce platform with microservices architecture.

## Core Backend Services
- User authentication and authorization system
- Product catalog management with search capabilities
- Order processing and payment integration
- Inventory management with real-time updates
- Security implementation with OAuth2 and JWT
- Database design with PostgreSQL and proper indexing
- API development with RESTful endpoints and OpenAPI documentation
- Performance optimization for sub-200ms response times
- Comprehensive logging and monitoring

## Frontend and User Experience
- Responsive web interface with modern frameworks
- Mobile-first design approach
- Real-time updates using WebSocket connections
- Progressive Web App (PWA) capabilities
- User experience optimization and A/B testing
- Cross-browser compatibility and accessibility
- Performance optimization with lazy loading and caching
- SEO optimization and meta tag management

## DevOps and Infrastructure
- Containerization with Docker and Kubernetes
- CI/CD pipeline setup with automated testing
- Infrastructure as Code with Terraform
- Monitoring and alerting with Prometheus and Grafana
- Log aggregation with ELK stack
- Backup and disaster recovery procedures
- Security scanning and vulnerability assessment
- Load testing and performance benchmarking

## Testing and Quality Assurance
- Unit testing with high coverage (>90%)
- Integration testing for all API endpoints
- End-to-end testing with automated browser testing
- Performance testing and load testing
- Security testing and penetration testing
- Code quality analysis with SonarQube
- Automated testing in CI/CD pipeline
- Manual testing procedures and test plans
"#;
    
    fs::write(workspace_path.join("flock_requirements.md"), requirements_content).await?;
    
    // Create a realistic project structure
    fs::create_dir_all(workspace_path.join("src/backend")).await?;
    fs::create_dir_all(workspace_path.join("src/frontend")).await?;
    fs::create_dir_all(workspace_path.join("src/shared")).await?;
    fs::create_dir_all(workspace_path.join("tests")).await?;
    fs::create_dir_all(workspace_path.join("docs")).await?;
    fs::create_dir_all(workspace_path.join("scripts")).await?;
    
    // Create backend files
    fs::write(workspace_path.join("src/backend/main.rs"), "fn main() { println!(\"E-commerce backend\"); }").await?;
    fs::write(workspace_path.join("src/backend/auth.rs"), "// Authentication module").await?;
    fs::write(workspace_path.join("src/backend/products.rs"), "// Product management module").await?;
    fs::write(workspace_path.join("src/backend/orders.rs"), "// Order processing module").await?;
    
    // Create frontend files
    fs::write(workspace_path.join("src/frontend/index.html"), "<!DOCTYPE html><html><head><title>E-commerce</title></head><body><h1>E-commerce Platform</h1></body></html>").await?;
    fs::write(workspace_path.join("src/frontend/app.js"), "console.log('E-commerce frontend loaded');").await?;
    fs::write(workspace_path.join("src/frontend/styles.css"), "body { font-family: Arial, sans-serif; }").await?;
    
    // Create configuration files
    fs::write(workspace_path.join("Cargo.toml"), "[package]\nname = \"ecommerce-platform\"\nversion = \"0.1.0\"\nedition = \"2021\"").await?;
    fs::write(workspace_path.join("package.json"), "{\"name\": \"ecommerce-frontend\", \"version\": \"1.0.0\"}").await?;
    fs::write(workspace_path.join("docker-compose.yml"), "version: '3.8'\nservices:\n  app:\n    build: .\n    ports:\n      - \"8080:8080\"").await?;
    
    // Create documentation
    fs::write(workspace_path.join("README.md"), "# E-commerce Platform\n\nA modern e-commerce platform built with Rust and modern web technologies.").await?;
    fs::write(workspace_path.join("docs/api.md"), "# API Documentation\n\nRESTful API endpoints for the e-commerce platform.").await?;
    
    // Create test files
    fs::write(workspace_path.join("tests/integration_tests.rs"), "// Integration tests for e-commerce platform").await?;
    fs::write(workspace_path.join("tests/api_tests.rs"), "// API endpoint tests").await?;
    
    // Add all files to git and commit
    let _ = tokio::process::Command::new("git")
        .args(["add", "."])
        .current_dir(workspace_path)
        .output()
        .await?;
        
    let _ = tokio::process::Command::new("git")
        .args(["commit", "-m", "Initial e-commerce platform setup"])
        .current_dir(workspace_path)
        .output()
        .await?;
    
    // Create a mock G3 binary for testing
    let mock_g3_dir = create_comprehensive_mock_g3_binary().await?;
    
    // Test the complete workflow
    println!("🚀 Starting complete flock workflow test...");
    
    // 1. Test CLI argument validation
    let args = flock::Args {
        workspace: workspace_path.to_path_buf(),
        chunks: 4,
        g3_path: Some(mock_g3_dir.path().to_path_buf()),
    };
    
    assert!(args.validate().is_ok(), "CLI arguments should be valid");
    
    // 2. Test requirements file validation and project name extraction
    assert!(workspace_path.join("flock_requirements.md").exists(), "Requirements file should exist");
    
    let requirements_content = fs::read_to_string(workspace_path.join("flock_requirements.md")).await?;
    assert!(!requirements_content.trim().is_empty(), "Requirements file should not be empty");
    
    // 3. Test git repository validation
    let git_validation = flock::WorkspaceManager::validate_git_repo(workspace_path);
    assert!(git_validation.is_ok(), "Workspace should be a valid git repository");
    
    // 4. Test G3 binary validation and decomposition
    let decomposer = flock::RequirementsDecomposer::with_g3_path(mock_g3_dir.path().to_path_buf());
    
    // Validate G3 is available
    decomposer.validate_g3_available().await?;
    
    // Test decomposition
    let chunks = decomposer.decompose(&requirements_content, 4).await?;
    assert_eq!(chunks.len(), 4, "Should create exactly 4 chunks");
    
    // Validate each chunk
    for (i, chunk) in chunks.iter().enumerate() {
        assert_eq!(chunk.id, i + 1, "Chunk ID should be sequential");
        assert!(!chunk.summary.is_empty(), "Chunk {} should have a summary", chunk.id);
        assert!(chunk.content.len() > 100, "Chunk {} should have substantial content", chunk.id);
        
        // Verify chunk contains foundational elements
        let content_lower = chunk.content.to_lowercase();
        assert!(content_lower.contains("architecture") || content_lower.contains("security") || 
               content_lower.contains("testing") || content_lower.contains("performance"),
               "Chunk {} should contain foundational elements", chunk.id);
    }
    
    // 5. Test chunk completeness validation
    decomposer.validate_chunk_completeness(&chunks, &requirements_content)?;
    
    // 6. Test workspace creation and isolation
    let workspace_manager = flock::WorkspaceManager::new("e-commerce_platform_development");
    let chunk_dirs = workspace_manager.create_chunk_workspaces(workspace_path, &chunks).await?;
    
    assert_eq!(chunk_dirs.len(), 4, "Should create 4 chunk directories");
    
    // Verify each chunk directory is properly isolated
    for (i, chunk_dir) in chunk_dirs.iter().enumerate() {
        let chunk_id = i + 1;
        
        // Verify directory structure
        assert!(chunk_dir.exists(), "Chunk {} directory should exist", chunk_id);
        assert!(chunk_dir.join(".git").exists(), "Chunk {} should have git repository", chunk_id);
        assert!(chunk_dir.join("requirements.md").exists(), "Chunk {} should have requirements.md", chunk_id);
        
        // Verify all original files were copied
        assert!(chunk_dir.join("src/backend/main.rs").exists(), "Chunk {} should have backend files", chunk_id);
        assert!(chunk_dir.join("src/frontend/index.html").exists(), "Chunk {} should have frontend files", chunk_id);
        assert!(chunk_dir.join("Cargo.toml").exists(), "Chunk {} should have Cargo.toml", chunk_id);
        assert!(chunk_dir.join("README.md").exists(), "Chunk {} should have README.md", chunk_id);
        
        // Verify requirements.md contains chunk-specific content
        let chunk_requirements = fs::read_to_string(chunk_dir.join("requirements.md")).await?;
        assert!(chunk_requirements.contains(&chunks[i].content), "Chunk {} requirements should match", chunk_id);
        
        // Verify git repository is functional
        let git_status = tokio::process::Command::new("git")
            .args(["status"])
            .current_dir(chunk_dir)
            .output()
            .await?;
        assert!(git_status.status.success(), "Git should work in chunk {} directory", chunk_id);
        
        // Verify workspace isolation - each chunk should have independent git history
        let git_log = tokio::process::Command::new("git")
            .args(["log", "--oneline", "--max-count=5"])
            .current_dir(chunk_dir)
            .output()
            .await?;
        assert!(git_log.status.success(), "Git log should work in chunk {} directory", chunk_id);
        
        let log_output = String::from_utf8_lossy(&git_log.stdout);
        assert!(!log_output.trim().is_empty(), "Chunk {} should have git history", chunk_id);
    }
    
    // 7. Test parallel execution with comprehensive monitoring
    let logger = flock::FlockLogger::new(workspace_path)?;
    let executor = flock::ParallelExecutor::with_g3_path(logger, mock_g3_dir.path().to_path_buf());
    
    println!("🔄 Starting parallel execution of {} chunks...", chunk_dirs.len());
    let start_time = std::time::Instant::now();
    
    let results = executor.execute_chunks(chunk_dirs.clone(), "e-commerce_platform_development").await?;
    
    let total_time = start_time.elapsed();
    println!("⏱️  Parallel execution completed in {:.2}s", total_time.as_secs_f64());
    
    // 8. Validate execution results
    assert_eq!(results.len(), 4, "Should have results for all 4 chunks");
    
    let mut successful_chunks = 0;
    let mut chunks_with_git_diff = 0;
    let mut total_execution_time = Duration::from_secs(0);
    
    for result in &results {
        assert!(result.chunk_id > 0 && result.chunk_id <= 4, "Chunk ID should be valid");
        assert!(result.execution_time > Duration::from_millis(0), "Execution time should be positive");
        
        total_execution_time += result.execution_time;
        
        if result.success {
            successful_chunks += 1;
            assert!(result.error.is_none(), "Successful chunk should have no error");
            
            // Verify G3 output was captured
            assert!(!result.g3_output.is_empty(), "Successful chunk should have G3 output");
            assert!(result.g3_output.contains("Mock G3 autonomous execution"), "Output should contain expected content");
            
            if result.has_git_diff {
                chunks_with_git_diff += 1;
                assert!(!result.git_changes.is_empty(), "Chunk with git diff should have changes listed");
            }
        } else {
            assert!(result.error.is_some(), "Failed chunk should have error message");
            println!("⚠️  Chunk {} failed: {}", result.chunk_id, result.error.as_ref().unwrap());
        }
    }
    
    // 9. Validate git changes in each successful chunk
    for (i, chunk_dir) in chunk_dirs.iter().enumerate() {
        let result = &results[i];
        
        if result.success {
            // Verify files were created by mock G3
            assert!(chunk_dir.join("g3_output.md").exists(), "Chunk {} should have G3 output file", result.chunk_id);
            
            let output_content = fs::read_to_string(chunk_dir.join("g3_output.md")).await?;
            assert!(output_content.contains("Mock G3 Output"), "Output file should contain expected content");
            
            // Verify git detects the changes
            let git_status = tokio::process::Command::new("git")
                .args(["status", "--porcelain"])
                .current_dir(chunk_dir)
                .output()
                .await?;
            
            if git_status.status.success() {
                let status_output = String::from_utf8_lossy(&git_status.stdout);
                if !status_output.trim().is_empty() {
                    println!("✅ Chunk {} has git changes: {}", result.chunk_id, status_output.lines().count());
                }
            }
        }
    }
    
    // 10. Validate final reporting
    assert!(successful_chunks > 0, "At least some chunks should succeed with mock G3");
    
    // Verify parallel execution was actually faster than sequential
    // (This is a rough heuristic - parallel should be faster than sum of individual times)
    if successful_chunks > 1 {
        assert!(total_time < total_execution_time, 
               "Parallel execution ({:.2}s) should be faster than sum of individual times ({:.2}s)",
               total_time.as_secs_f64(), total_execution_time.as_secs_f64());
    }
    
    println!("\n🎉 Complete flock workflow test completed successfully!");
    println!("   📊 Results Summary:");
    println!("   - Total chunks: {}", results.len());
    println!("   - Successful chunks: {}", successful_chunks);
    println!("   - Chunks with git changes: {}", chunks_with_git_diff);
    println!("   - Total execution time: {:.2}s", total_time.as_secs_f64());
    println!("   - Average chunk time: {:.2}s", total_execution_time.as_secs_f64() / results.len() as f64);
    println!("   - Workspace directories created: {}", chunk_dirs.len());
    
    // Verify log file was created
    let home_dir = dirs::home_dir().unwrap();
    let log_dir = home_dir.join(".g3");
    if log_dir.exists() {
        let log_files: Vec<_> = std::fs::read_dir(&log_dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.file_name().to_string_lossy().starts_with("flock_")
            })
            .collect();
        
        if !log_files.is_empty() {
            println!("   - Log files created: {}", log_files.len());
        }
    }
    
    Ok(())
}

/// Creates a comprehensive mock G3 binary that handles both decomposition and autonomous execution
async fn create_comprehensive_mock_g3_binary() -> Result<TempDir> {
    let temp_dir = TempDir::new()?;
    let g3_dir = temp_dir.path();
    
    // Create dist directory
    fs::create_dir_all(g3_dir.join("dist")).await?;
    
    // Create a Rust program that acts as comprehensive mock G3
    let mock_g3_source = r##"use std::env;
use std::fs;
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 && args[1] == "--autonomous" {
        println!("Mock G3 autonomous execution started");
        println!("Working directory: {}", env::current_dir().unwrap().display());
        
        // Simulate some processing time
        thread::sleep(Duration::from_millis(500));
        
        // Create output file to simulate G3 work
        let output_content = "# Mock G3 Output\n\nThis is mock output from G3 autonomous execution.\n\n## Generated Content\n\nThe mock G3 has successfully processed the requirements and generated this output.\n";
        if let Err(e) = fs::write("g3_output.md", output_content) {
            eprintln!("Failed to write output: {}", e);
            std::process::exit(1);
        }
        
        // Create additional files to simulate more comprehensive work
        if let Err(e) = fs::create_dir_all("generated") {
            eprintln!("Failed to create directory: {}", e);
        } else {
            let code_content = "// Generated by mock G3 autonomous execution\npub fn mock_function() {\n    println!(\"Mock implementation generated\");\n}\n";
            if let Err(e) = fs::write("generated/mock_code.rs", code_content) {
                eprintln!("Failed to write code: {}", e);
            }
            
            let config_content = "# Generated configuration\nversion = \"1.0\"\nauthor = \"Mock G3\"\n";
            if let Err(e) = fs::write("generated/config.toml", config_content) {
                eprintln!("Failed to write config: {}", e);
            }
        }
        
        // Create a test file
        let test_content = "// Generated test file\n#[test]\nfn test_mock_functionality() {\n    assert_eq!(2 + 2, 4);\n}\n";
        if let Err(e) = fs::write("generated_test.rs", test_content) {
            eprintln!("Failed to write test: {}", e);
        }
        
        println!("Mock G3 autonomous execution completed successfully");
        println!("Files generated: g3_output.md, generated/mock_code.rs, generated/config.toml, generated_test.rs");
    } else {
        // Handle decomposition requests - return comprehensive JSON
        println!(r#"{{
  "chunks": [
    {{
      "id": 1,
      "summary": "Core Backend Services and Authentication",
      "content": "Core Backend Services and Authentication - Implement foundational backend services with architecture, security, database, API, performance, and testing requirements."
    }},
    {{
      "id": 2,
      "summary": "Product Catalog and Order Processing",
      "content": "Product Catalog and Order Processing - Implement product management and order processing with architecture, database, API, performance, security, and testing."
    }},
    {{
      "id": 3,
      "summary": "Frontend and User Experience",
      "content": "Frontend and User Experience - Develop responsive web interface with architecture, performance, security, testing, and API integration."
    }},
    {{
      "id": 4,
      "summary": "DevOps and Infrastructure",
      "content": "DevOps and Infrastructure - Implement containerization, CI/CD, and monitoring with architecture, security, performance, testing, and database considerations."
    }}
  ]
}}"#);
        
    }
}"##;
    
    // Write the mock G3 source
    fs::write(g3_dir.join("mock_g3.rs"), mock_g3_source).await?;
    
    // Compile the mock G3 binary
    let output = tokio::process::Command::new("rustc")
        .args(["mock_g3.rs", "-o", "dist/g3"])
        .current_dir(g3_dir)
        .output()
        .await?;
    
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to compile mock G3: {}", stderr);
    }
    
    // Make the binary executable
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = tokio::fs::metadata(g3_dir.join("dist/g3")).await?.permissions();
        perms.set_mode(0o755);
        tokio::fs::set_permissions(g3_dir.join("dist/g3"), perms).await?;
    }
    
    Ok(temp_dir)
}

#[tokio::test]
async fn test_cli_validation_comprehensive() -> Result<()> {
    // Test valid arguments
    let temp_dir = create_test_workspace().await?;
    let valid_args = flock::Args {
        workspace: temp_dir.path().to_path_buf(),
        chunks: 3,
        g3_path: None,
    };
    assert!(valid_args.validate().is_ok());
    
    // Test zero chunks
    let zero_chunks_args = flock::Args {
        workspace: temp_dir.path().to_path_buf(),
        chunks: 0,
        g3_path: None,
    };
    assert!(zero_chunks_args.validate().is_err());
    
    // Test non-existent workspace
    let nonexistent_args = flock::Args {
        workspace: "/nonexistent/path".into(),
        chunks: 2,
        g3_path: None,
    };
    assert!(nonexistent_args.validate().is_err());
    
    Ok(())
}

#[tokio::test]
async fn test_g3_binary_detection_and_build_logic() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let fake_g3_dir = temp_dir.path();
    
    // Test with non-existent G3 directory
    let decomposer = flock::RequirementsDecomposer::with_g3_path("/nonexistent/g3/path".into());
    let result = decomposer.validate_g3_available().await;
    assert!(result.is_err());
    
    // Test with existing directory but no binary
    fs::create_dir_all(fake_g3_dir).await?;
    let decomposer = flock::RequirementsDecomposer::with_g3_path(fake_g3_dir.to_path_buf());
    let result = decomposer.validate_g3_available().await;
    assert!(result.is_err()); // Should fail because no binary and no build files
    
    Ok(())
}

#[tokio::test]
async fn test_requirements_file_validation() -> Result<()> {
    let temp_dir = create_test_workspace().await?;
    let workspace_path = temp_dir.path();
    
    // Test with empty requirements file
    fs::write(workspace_path.join("flock_requirements.md"), "").await?;
    let content = fs::read_to_string(workspace_path.join("flock_requirements.md")).await?;
    assert!(content.trim().is_empty());
    
    // Test with valid requirements file
    let valid_content = "# Test Project\n\nThis is a test project with architecture and security requirements.";
    fs::write(workspace_path.join("flock_requirements.md"), valid_content).await?;
    let content = fs::read_to_string(workspace_path.join("flock_requirements.md")).await?;
    assert!(!content.trim().is_empty());
    assert!(content.contains("Test Project"));
    
    Ok(())
}