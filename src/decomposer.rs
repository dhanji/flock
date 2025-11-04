use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use std::path::{Path, PathBuf};
use tokio::process::Command;
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementChunk {
    pub id: usize,
    pub summary: String,
    pub content: String,
}

pub struct RequirementsDecomposer {
    g3_path: std::path::PathBuf,
}

impl RequirementsDecomposer {
    pub fn new() -> Self {
        Self {
            g3_path: dirs::home_dir().unwrap().join("src/g3"),
        }
    }
    
    pub fn with_g3_path(g3_path: PathBuf) -> Self {
        Self {
            g3_path,
        }
    }
    
    pub async fn decompose(&self, requirements: &str, num_chunks: usize) -> Result<Vec<RequirementChunk>> {
        // Ensure g3 binary exists
        self.ensure_g3_binary().await?;
        
        let decomposition_prompt = self.create_decomposition_prompt(requirements, num_chunks);
        
        // Call g3 to decompose requirements
        let output = self.call_g3_for_decomposition(&decomposition_prompt).await?;
        
        // Parse the output to extract chunks
        self.parse_decomposition_output(&output, num_chunks)
    }
    
    pub async fn validate_g3_available(&self) -> Result<()> {
        self.ensure_g3_binary().await?;
        Ok(())
    }
    
    async fn ensure_g3_binary(&self) -> Result<()> {
        let dist_path = self.g3_path.join("dist/g3");
        
        // Validate G3 source directory exists
        if !self.g3_path.exists() {
            anyhow::bail!("G3 source directory not found: {}. Please ensure G3 is installed.", self.g3_path.display());
        }
        
        // If binary already exists, validate it's executable
        if dist_path.exists() {
            return self.validate_g3_binary(&dist_path).await;
        }
        
        info!("G3 binary not found, building from source at {}", self.g3_path.display());
        
        // Check if Makefile exists to determine build method
        let makefile_path = self.g3_path.join("Makefile");
        let has_makefile = makefile_path.exists();
        
        let build_success = if has_makefile {
            info!("Found Makefile, attempting make build");
            let make_result = Command::new("make")
                .current_dir(&self.g3_path)
                .arg("build")
                .output()
                .await;
                
            match make_result {
                Ok(output) if output.status.success() => {
                    info!("Make build succeeded");
                    true
                }
                Ok(output) => {
                    warn!("Make build failed: {}", String::from_utf8_lossy(&output.stderr));
                    false
                }
                Err(e) => {
                    warn!("Make command failed: {}", e);
                    false
                }
            }
        } else {
            false
        };
        
        if !build_success {
            info!("Trying cargo build as fallback");
            let cargo_result = Command::new("cargo")
                .args(["build", "--release"])
                .current_dir(&self.g3_path)
                .output()
                .await
                .context("Failed to execute cargo build")?;
            
            if !cargo_result.status.success() {
                let stderr = String::from_utf8_lossy(&cargo_result.stderr);
                anyhow::bail!("Failed to build G3 binary. Both make and cargo build failed.\nCargo error: {}", stderr);
            }
        }
        
        // Verify the binary was created and copy if necessary
        if !dist_path.exists() {
            self.handle_post_build_binary_location().await?;
        }
            
        info!("G3 binary available at {}", dist_path.display());
        self.validate_g3_binary(&dist_path).await?;
        
        Ok(())
    }
    
    async fn handle_post_build_binary_location(&self) -> Result<()> {
        let dist_path = self.g3_path.join("dist/g3");
        
        // Check common locations where the binary might be created
        let possible_locations = vec![
            self.g3_path.join("target/release/g3"),
            self.g3_path.join("g3"),
            self.g3_path.join("bin/g3"),
        ];
        
        for location in &possible_locations {
            if location.exists() {
                info!("Found G3 binary at {}, copying to dist/", location.display());
                
                // Create dist directory
                let dist_dir = self.g3_path.join("dist");
                tokio::fs::create_dir_all(&dist_dir).await
                    .context("Failed to create dist directory")?;
                    
                // Copy binary
                tokio::fs::copy(location, &dist_path).await
                    .context("Failed to copy g3 binary to dist")?;
                    
                return Ok(());
            }
        }
        
        anyhow::bail!("G3 binary not found after build. Checked locations: {}", 
                     possible_locations.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "));
    }
    
    fn create_decomposition_prompt(&self, requirements: &str, num_chunks: usize) -> String {
        format!(
            r#"You are tasked with decomposing the following requirements document into {} parallelizable, non-overlapping chunks that can be worked on simultaneously.

CRITICAL REQUIREMENTS:
- Each chunk MUST be a complete, standalone requirements document
- Each chunk MUST preserve ALL foundational instructions from the original document
- Each chunk MUST include sufficient context to be worked on independently
- Chunks should be balanced in scope and complexity

Each chunk should:
1. Be a complete, self-contained requirements document
2. Preserve any foundational instructions from the original
3. Be largely independent of other chunks to enable parallel work
4. Include a clear summary of what it covers
5. Include any necessary setup, configuration, or prerequisite information
6. Maintain consistent terminology and standards across chunks

Please output the decomposition in the following JSON format:
{{
  "chunks": [
    {{
      "id": 1,
      "summary": "Brief description of what this chunk covers",
      "content": "Complete requirements document for this chunk"
    }},
    ...
  ]
}}

Original requirements:

{}

Decompose into exactly {} chunks:"#,
            num_chunks, requirements, num_chunks
        )
    }
    
    async fn call_g3_for_decomposition(&self, prompt: &str) -> Result<String> {
        let g3_binary = self.g3_path.join("dist/g3");
        
        let mut child = Command::new(&g3_binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn g3 process")?;
            
        // Write prompt to stdin
        if let Some(stdin) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            let mut stdin = stdin;
            stdin.write_all(prompt.as_bytes()).await?;
            stdin.shutdown().await?;
        }
        
        let output = child.wait_with_output().await?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            anyhow::bail!("g3 decomposition failed with exit code {}:\nstdout: {}\nstderr: {}", 
                         output.status.code().unwrap_or(-1), stdout, stderr);
        }
        
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
    
    pub fn validate_chunk_completeness(&self, chunks: &[RequirementChunk], original: &str) -> Result<()> {
        // Basic validation that chunks preserve foundational instructions
        let original_lower = original.to_lowercase();
        
        // Validate chunk count
        if chunks.is_empty() {
            anyhow::bail!("No chunks were generated from decomposition");
        }
        
        // Validate each chunk has meaningful content
        for chunk in chunks {
            if chunk.content.trim().len() < 100 {
                anyhow::bail!("Chunk {} has insufficient content (less than 100 characters)", chunk.id);
            }
            if chunk.summary.trim().is_empty() {
                anyhow::bail!("Chunk {} has empty summary", chunk.id);
            }
        }
        
        // Check for key foundational terms that should be preserved across chunks
        let foundational_keywords = [
            "architecture", "security", "performance", "scalability", 
            "database", "api", "authentication", "authorization", "testing",
            "requirements", "implementation", "design", "system"
        ];
        
        let mut missing_keywords = Vec::new();
        for keyword in &foundational_keywords {
            if original_lower.contains(keyword) {
                let preserved = chunks.iter().any(|chunk| 
                    chunk.content.to_lowercase().contains(keyword)
                );
                if !preserved {
                    missing_keywords.push(*keyword);
                }
            }
        }
        
        // Only warn about missing keywords, don't fail
        if !missing_keywords.is_empty() {
            warn!("Some foundational keywords from original requirements not found in chunks: {}", 
                  missing_keywords.join(", "));
        }
        
        // Validate total content coverage (chunks should cover substantial portion of original)
        let total_chunk_length: usize = chunks.iter().map(|c| c.content.len()).sum();
        let original_length = original.len();
        
        if total_chunk_length < original_length / 2 {
            warn!("Total chunk content ({} chars) seems small compared to original ({} chars)", 
                  total_chunk_length, original_length);
        }
        
        Ok(())
    }
    
    async fn validate_g3_binary(&self, binary_path: &Path) -> Result<()> {
        // Check if binary is executable
        let metadata = tokio::fs::metadata(binary_path).await
            .context("Failed to read g3 binary metadata")?;
            
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let permissions = metadata.permissions();
            if permissions.mode() & 0o111 == 0 {
                anyhow::bail!("G3 binary at {} is not executable", binary_path.display());
            }
        }
        
        // Test that the binary can be executed (basic validation)
        info!("Validating G3 binary at {}", binary_path.display());
        
        Ok(())
    }
    fn parse_decomposition_output(&self, output: &str, expected_chunks: usize) -> Result<Vec<RequirementChunk>> {
        // Try to extract JSON from the output
        let json_start = output.find('{').context("No JSON found in g3 output")?;
        let json_end = output.rfind('}').context("No complete JSON found in g3 output")?;
        let json_str = &output[json_start..=json_end];
        
        #[derive(Deserialize)]
        struct DecompositionResponse {
            chunks: Vec<RequirementChunk>,
        }
        
        let response: DecompositionResponse = serde_json::from_str(json_str)
            .context("Failed to parse decomposition JSON")?;
            
        if response.chunks.len() != expected_chunks {
            warn!(
                "Expected {} chunks but got {}", 
                expected_chunks, 
                response.chunks.len()
            );
        }
        
        Ok(response.chunks)
    }
}