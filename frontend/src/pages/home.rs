use leptos::prelude::*;
use leptos_router::components::A;

use crate::api;
use crate::auth_context::AuthContext;

#[component]
pub fn HomePage() -> impl IntoView {
    let auth = expect_context::<AuthContext>();

    let on_logout = move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = api::post_empty("/api/v1/auth/logout").await;
            let auth = expect_context::<AuthContext>();
            auth.clear_user();
        });
    };

    view! {
        <main class="flex flex-col items-center justify-center min-h-screen bg-gray-100">
            <h1 class="text-4xl font-bold text-gray-800 mb-8">"Hello, World!"</h1>

            <Show
                when=move || auth.is_authenticated()
                fallback=move || view! {
                    <div class="flex gap-4">
                        <A href="/login" attr:class="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700">
                            "Sign In"
                        </A>
                        <A href="/signup" attr:class="px-4 py-2 bg-gray-600 text-white rounded hover:bg-gray-700">
                            "Sign Up"
                        </A>
                    </div>
                }
            >
                <div class="flex flex-col items-center gap-4">
                    <p class="text-lg text-gray-700">
                        "ログイン中: "
                        {move || auth.user.get().map(|u| u.email).unwrap_or_default()}
                    </p>
                    <button
                        class="px-4 py-2 bg-red-600 text-white rounded hover:bg-red-700 active:bg-red-800"
                        on:click=on_logout
                    >
                        "Logout"
                    </button>
                </div>
            </Show>
        </main>
    }
}
