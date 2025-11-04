# Flock - G3 Parallel Harness

Flock is a Rust CLI application that runs multiple G3 instances in parallel by decomposing requirements documents into smaller, parallelizable chunks.

## Features

- **Requirements Decomposition**: Automatically breaks down large requirements documents into smaller, independent chunks
- **Parallel Execution**: Runs multiple G3 instances simultaneously for faster completion
- **Workspace Management**: Creates isolated workspace copies for each chunk
- **Progress Monitoring**: Real-time progress tracking and logging
- **Git Integration**: Validates git repositories and tracks changes
- **Comprehensive Logging**: JSON-based event logging for observability

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/flock`.

## Usage

```bash
flock --workspace <WORKSPACE_PATH> --chunks <NUMBER_OF_CHUNKS>
```

### Arguments

- `--workspace`: Path to the workspace directory containing `flock_requirements.md`
- `--chunks`: Number of chunks to decompose the requirements into

### Prerequisites

1. **Git Repository**: The workspace must be a git repository
2. **G3 Installation**: G3 must be available at `~/src/g3`
3. **Requirements File**: A `flock_requirements.md` file must exist in the workspace

## Workflow

1. **Validation**: Flock validates that the workspace is a git repository
2. **Requirements Reading**: Reads `flock_requirements.md` from the workspace
3. **Project Name Extraction**: Extracts project name from the document title
4. **Decomposition**: Uses G3 to break requirements into specified number of chunks
5. **Workspace Creation**: Creates isolated workspace copies in `~/workspaces/flock/{project_name}/`
6. **Parallel Execution**: Runs G3 with `--autonomous` flag in each chunk directory
7. **Progress Monitoring**: Tracks and reports progress from all instances
8. **Final Report**: Generates comprehensive report with results and git diffs

## Example

```bash
# Create a test workspace
mkdir my_project
cd my_project
git init

# Create requirements file
cat > flock_requirements.md << 'EOF'
# My Web Application

## User Authentication
- Login and registration system
- Password reset functionality
- Role-based access control

## Content Management
- CRUD operations for articles
- File upload system
- Content categorization

## API Development
- RESTful endpoints
- Authentication middleware
- Rate limiting
EOF

git add . && git commit -m "Initial commit"

# Run flock
flock --workspace . --chunks 3
```

## Output Structure

Flock creates the following structure:

```
~/workspaces/flock/{project_name}/
├── chunk_1/
│   ├── requirements.md    # Chunk 1 requirements
│   ├── .git/             # Git repository
│   └── ...               # Copied workspace files
├── chunk_2/
│   ├── requirements.md    # Chunk 2 requirements
│   ├── .git/             # Git repository
│   └── ...               # Copied workspace files
└── chunk_3/
    ├── requirements.md    # Chunk 3 requirements
    ├── .git/             # Git repository
    └── ...               # Copied workspace files
```

## Logging

Flock maintains comprehensive logs:

- **Console Output**: Real-time progress and summaries
- **JSON Logs**: Detailed event logs in `~/.g3/flock_{project}_{timestamp}.jsonl`

### Log Events

- `chunk_start`: When a chunk begins execution
- `chunk_complete`: When a chunk finishes (with success/failure status)
- Progress updates and error information

## Testing

Run the test suite:

```bash
cargo test
```

Run integration tests with a sample workspace:

```bash
./simple_test.sh
```

## Requirements File Format

The `flock_requirements.md` file should:

1. Start with a title (# or ##) for project name extraction
2. Contain clear, decomposable requirements
3. Use markdown formatting
4. Include sufficient detail for autonomous G3 execution

### Example Requirements File

```markdown
# E-commerce Platform

Build a modern e-commerce platform with the following features:

## User Management
- User registration and authentication
- Profile management
- Order history

## Product Catalog
- Product listing and search
- Category management
- Inventory tracking

## Shopping Cart
- Add/remove items
- Checkout process
- Payment integration

## Admin Panel
- Order management
- User administration
- Analytics dashboard
```

## Error Handling

Flock handles various error conditions:

- **Missing G3**: Automatically builds G3 if `dist/g3` doesn't exist
- **Invalid Git Repo**: Fails fast with clear error message
- **Missing Requirements**: Reports missing `flock_requirements.md`
- **Decomposition Failures**: Logs G3 decomposition errors
- **Execution Failures**: Tracks and reports chunk execution failures

## Architecture

Flock is built with several key modules:

- **CLI**: Command-line argument parsing
- **Decomposer**: Requirements decomposition using G3
- **Workspace Manager**: Workspace copying and git management
- **Executor**: Parallel G3 execution and monitoring
- **Logger**: Event logging and observability

## Dependencies

- **Rust 2024 Edition**
- **Tokio**: Async runtime for parallel execution
- **Clap**: Command-line argument parsing
- **Serde**: JSON serialization for logging
- **Anyhow**: Error handling
- **Chrono**: Timestamp generation
- **UUID**: Unique execution identifiers

## Contributing

1. Ensure all tests pass: `cargo test`
2. Run clippy: `cargo clippy`
3. Format code: `cargo fmt`
4. Test with sample workspaces

## License

This project is part of the G3 ecosystem.