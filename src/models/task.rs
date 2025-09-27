use serde::{Deserialize, Serialize};
use uuid::Uuid;

// =============================================================================
// CORE ENTITY
// =============================================================================

/// Task entity - our main business object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Task {
    /// Create a new task with generated ID and timestamps
    pub fn new(title: String, description: Option<String>) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            completed: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Update the task with new values, updating the timestamp
    pub fn update(&mut self, req: UpdateTaskRequest) {
        if let Some(title) = req.title {
            self.title = title;
        }

        if let Some(description) = req.description {
            self.description = if description.is_empty() {
                None
            } else {
                Some(description)
            };
        }

        if let Some(completed) = req.completed {
            self.completed = completed;
        }

        self.updated_at = chrono::Utc::now();
    }
}

// =============================================================================
// REQUEST DTOs (Data Transfer Objects)
// =============================================================================

/// Request to create a new task
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
}

impl CreateTaskRequest {
    #[allow(dead_code)]
    /// Validate the create request
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err("Title cannot be empty".to_string());
        }

        if self.title.len() > 255 {
            return Err("Title cannot be longer than 255 characters".to_string());
        }

        if let Some(ref desc) = self.description {
            if desc.len() > 1000 {
                return Err("Description cannot be longer than 1000 characters".to_string());
            }
        }

        Ok(())
    }

    /// Convert to clean values for task creation
    pub fn into_clean(self) -> (String, Option<String>) {
        let title = self.title.trim().to_string();
        let description = self
            .description
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty());

        (title, description)
    }
}

/// Request to update an existing task (PATCH semantics)
/// #[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
}

impl UpdateTaskRequest {
    /// Validate the update request
    pub fn validate(&self) -> Result<(), String> {
        if let Some(ref title) = self.title {
            if title.trim().is_empty() {
                return Err("Title cannot be empty".to_string());
            }

            if title.len() > 255 {
                return Err("Title cannot be longer than 255 characters".to_string());
            }
        }

        if let Some(ref desc) = self.description {
            if desc.len() > 1000 {
                return Err("Description cannot be longer than 1000 characters".to_string());
            }
        }

        Ok(())
    }

    /// Check if the request actually updates anything
    pub fn has_updates(&self) -> bool {
        self.title.is_some() || self.description.is_some() || self.completed.is_some()
    }

    /// Convert to clean values
    pub fn into_clean(self) -> Self {
        Self {
            title: self
                .title
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty()),
            description: self.description.map(|d| d.trim().to_string()),
            completed: self.completed,
        }
    }
}

// =============================================================================
// RESPONSE DTOs
// =============================================================================

/// Single task response wrapper
#[derive(Debug, Serialize)]
pub struct TaskResponse {
    pub task: Task,
}

impl TaskResponse {
    /// Create a new task response
    pub fn new(task: Task) -> Self {
        Self { task }
    }

    /// Get the task ID for convenience
    pub fn id(&self) -> Uuid {
        self.task.id
    }

    /// Check if the task is completed
    pub fn is_completed(&self) -> bool {
        self.task.completed
    }
}

/// Multiple tasks response wrapper
#[derive(Debug, Serialize)]
pub struct TaskListResponse {
    // Better name - distinguishes from single task
    pub tasks: Vec<Task>,
    pub total: usize,
    pub completed: usize, // Additional metadata
    pub pending: usize,   // Additional metadata
}

impl TaskListResponse {
    pub fn new(tasks: Vec<Task>) -> Self {
        let total = tasks.len();
        let completed = tasks.iter().filter(|x| x.completed).count();
        let pending = total - completed;

        Self {
            tasks,
            total,
            completed,
            pending,
        }
    }

    pub fn empty_new() -> Self {
        Self {
            tasks: Vec::new(),
            total: 0,
            completed: 0,
            pending: 0,
        }
    }

    pub fn completed_tasks(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|x| x.completed).collect()
    }

    pub fn pending_tasks(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|x| !x.completed).collect()
    }
}
