#!/bin/bash

# Demo script for flock

set -e

echo "=== Flock Demo ==="
echo

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "Error: Please run this script from the flock project directory"
    exit 1
fi

echo "1. Building flock..."
cargo build --release
echo "✅ Build complete"
echo

echo "2. Creating demo workspace..."
DEMO_WORKSPACE="/tmp/flock_demo_$(date +%s)"
mkdir -p "$DEMO_WORKSPACE"
cd "$DEMO_WORKSPACE"

# Initialize git
git init
git config user.email "demo@example.com"
git config user.name "Demo User"

# Create a comprehensive requirements file
cat > flock_requirements.md << 'EOF'
# Task Management System

Build a comprehensive task management system with modern web technologies.

## Core Task Management
- Create, read, update, and delete tasks
- Task categorization and tagging
- Priority levels (low, medium, high, urgent)
- Due date management and reminders
- Task status tracking (todo, in-progress, completed)
- Subtask support with hierarchical organization

## User Management and Authentication
- User registration and login system
- Password reset functionality
- User profile management
- Role-based access control (admin, manager, user)
- Team and workspace management
- User activity tracking and audit logs

## Collaboration Features
- Task assignment to team members
- Comments and discussion threads on tasks
- File attachments and document sharing
- Real-time notifications and updates
- Activity feeds and timeline views
- @mentions and team communication

## Reporting and Analytics
- Task completion statistics
- Team productivity metrics
- Time tracking and reporting
- Custom dashboard creation
- Export functionality (PDF, CSV, Excel)
- Burndown charts and progress visualization

## API and Integration
- RESTful API for third-party integrations
- Webhook support for external notifications
- Calendar integration (Google Calendar, Outlook)
- Email notifications and digests
- Mobile app API endpoints
- Import/export from other task management tools

## Technical Infrastructure
- Database design and optimization
- Caching strategy implementation
- Search functionality with full-text search
- Backup and disaster recovery procedures
- Security implementation and data protection
- Performance monitoring and optimization
EOF

# Create some project files
cat > package.json << 'EOF'
{
  "name": "task-management-system",
  "version": "1.0.0",
  "description": "A comprehensive task management system",
  "main": "index.js",
  "scripts": {
    "start": "node index.js",
    "test": "jest"
  },
  "dependencies": {
    "express": "^4.18.0",
    "mongoose": "^6.0.0"
  }
}
EOF

cat > index.js << 'EOF'
const express = require('express');
const app = express();

app.get('/', (req, res) => {
  res.json({ message: 'Task Management System API' });
});

const PORT = process.env.PORT || 3000;
app.listen(PORT, () => {
  console.log(`Server running on port ${PORT}`);
});
EOF

mkdir -p src/{models,routes,controllers,middleware}
echo "// User model placeholder" > src/models/User.js
echo "// Task model placeholder" > src/models/Task.js
echo "// Auth routes placeholder" > src/routes/auth.js
echo "// Task routes placeholder" > src/routes/tasks.js

# Add to git
git add .
git commit -m "Initial project setup"

echo "✅ Demo workspace created at: $DEMO_WORKSPACE"
echo

echo "3. Workspace contents:"
ls -la
echo

echo "4. Requirements file preview:"
head -20 flock_requirements.md
echo "... (truncated)"
echo

echo "5. Running flock with 4 chunks..."
echo "Command: $(dirname "$0")/target/release/flock --workspace $DEMO_WORKSPACE --chunks 4"
echo

# Note: This would actually run flock, but since G3 might not be available,
# we'll just show what would happen
echo "Note: This demo shows the setup. To actually run flock, ensure:"
echo "- G3 is installed at ~/src/g3"
echo "- G3 has a working 'make build' command"
echo "- Then run: $(dirname "$0")/target/release/flock --workspace $DEMO_WORKSPACE --chunks 4"
echo

echo "Expected output structure would be:"
echo "~/workspaces/flock/task_management_system/"
echo "├── chunk_1/ (Core Task Management)"
echo "├── chunk_2/ (User Management and Authentication)"  
echo "├── chunk_3/ (Collaboration Features + Reporting)"
echo "└── chunk_4/ (API + Technical Infrastructure)"
echo

echo "Each chunk directory would contain:"
echo "- Complete copy of the workspace"
echo "- requirements.md with chunk-specific requirements"
echo "- Git repository for tracking changes"
echo "- G3 autonomous execution results"
echo

echo "=== Demo Complete ==="
echo "Workspace preserved at: $DEMO_WORKSPACE"