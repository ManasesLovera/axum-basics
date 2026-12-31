use crate::models::Task;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<Mutex<u32>>
}

impl AppState {
    pub fn new() -> Self {
        let seed = vec![
            Task { id: 1, title: "Learn Rust".to_string(), done: false, },
            Task { id: 2, title: "Learn Axum".to_string(), done: false, },
            Task { id: 3, title: "Learn Computer Science".to_string(), done: false, },
        ];

        let current_id = seed.len() as u32;

        println!("Current id is: {}", current_id);

        Self {
            tasks: Arc::new(Mutex::new(seed)),
            next_id: Arc::new(Mutex::new(current_id + 1))
        }
    }
}
