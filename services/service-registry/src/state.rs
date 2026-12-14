use std::sync::{Arc, Mutex};

use crate::models::Service;

#[derive(Clone)]
pub struct AppState {
    pub services: Arc<Mutex<Vec<Service>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            services: Arc::new(Mutex::new(Vec::new())),
        }
    }
}
