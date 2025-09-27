use dashmap::DashMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::config::Config;
use crate::models::Task;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub task: Arc<DashMap<Uuid, Task>>,
}

impl AppState {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            config,
            task: Arc::new(DashMap::new()),
        })
    }

    pub fn get_all_task(&self) -> Vec<Task> {
        self.task
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn insert_task(&self, task: Task) {
        self.task.insert(task.id, task);
    }

    pub fn task_count(&self) -> usize {
        self.task.len()
    }

    pub fn get_task(&self, id: &Uuid) -> Option<Task> {
        self.task.get(id).map(|entry| entry.value().clone())
    }

    pub fn remove_task(&self, id: &Uuid) -> Option<Task> {
        self.task.remove(id).map(|(_, task)| task)
    }

    pub fn update_task<F>(&self, id: &Uuid, updater: F) -> bool
    where
        F: FnOnce(&mut Task),
    {
        if let Some(mut entry) = self.task.get_mut(id) {
            updater(entry.value_mut());
            true
        } else {
            false
        }
    }
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("config", &self.config)
            .field("task_count", &self.task_count())
            .finish()
    }
}
