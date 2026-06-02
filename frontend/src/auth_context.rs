use leptos::prelude::*;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AuthResponse {
    pub user: UserInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, Copy)]
pub struct AuthContext {
    pub user: RwSignal<Option<UserInfo>>,
}

impl AuthContext {
    pub fn new() -> Self {
        Self {
            user: RwSignal::new(None),
        }
    }

    pub fn is_authenticated(&self) -> bool {
        self.user.get().is_some()
    }

    pub fn set_user(&self, user: UserInfo) {
        self.user.set(Some(user));
    }

    pub fn clear_user(&self) {
        self.user.set(None);
    }
}
