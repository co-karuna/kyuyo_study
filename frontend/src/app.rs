use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::api;
use crate::auth_context::{AuthContext, AuthResponse};
use crate::pages::{HomePage, LoginPage, SignupPage};

#[component]
pub fn App() -> impl IntoView {
    let auth = AuthContext::new();
    provide_context(auth);

    // Restore auth state from cookie on page load
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(resp) = api::get_json::<AuthResponse>("/api/v1/auth/me").await {
            auth.set_user(resp.user);
        }
    });

    view! {
        <Router>
            <Routes fallback=|| view! {
                <main class="flex flex-col items-center justify-center min-h-screen bg-gray-100">
                    <h1 class="text-4xl font-bold text-gray-800 mb-4">"404"</h1>
                    <p class="text-xl text-gray-600">"Page Not Found"</p>
                </main>
            }>
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/login") view=LoginPage />
                <Route path=path!("/signup") view=SignupPage />
            </Routes>
        </Router>
    }
}
