use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use serde::Serialize;

use crate::api;
use crate::auth_context::{AuthContext, AuthResponse};

#[derive(Serialize)]
struct SignupBody {
    email: String,
    password: String,
}

#[component]
pub fn SignupPage() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (password_confirm, set_password_confirm) = signal(String::new());
    let (error, set_error) = signal(Option::<String>::None);
    let (loading, set_loading) = signal(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();

        let email_val = email.get();
        let password_val = password.get();
        let password_confirm_val = password_confirm.get();

        if email_val.is_empty() || password_val.is_empty() || password_confirm_val.is_empty() {
            set_error.set(Some("すべての項目を入力してください".into()));
            return;
        }

        if !email_val.contains('@') || !email_val.contains('.') {
            set_error.set(Some("有効なメールアドレスを入力してください".into()));
            return;
        }

        if password_val.len() < 8 {
            set_error.set(Some("パスワードは8文字以上で入力してください".into()));
            return;
        }

        if password_val != password_confirm_val {
            set_error.set(Some("パスワードが一致しません".into()));
            return;
        }

        set_error.set(None);
        set_loading.set(true);

        let auth = expect_context::<AuthContext>();
        let navigate = use_navigate();
        wasm_bindgen_futures::spawn_local(async move {
            let body = SignupBody {
                email: email_val,
                password: password_val,
            };
            match api::post_json::<_, AuthResponse>("/api/v1/auth/signup", &body).await {
                Ok(resp) => {
                    auth.set_user(resp.user);
                    navigate("/", NavigateOptions::default());
                }
                Err(err) => {
                    set_error.set(Some(err));
                    set_loading.set(false);
                }
            }
        });
    };

    view! {
        <main class="flex items-center justify-center min-h-screen bg-gray-100">
            <div class="w-full max-w-md bg-white rounded-lg shadow-md p-8">
                <h1 class="text-2xl font-bold text-gray-800 mb-6 text-center">"Sign Up"</h1>

                <Show when=move || error.get().is_some()>
                    <div class="mb-4 p-3 bg-red-100 border border-red-400 text-red-700 rounded">
                        {move || error.get().unwrap_or_default()}
                    </div>
                </Show>

                <form on:submit=on_submit>
                    <div class="mb-4">
                        <label class="block text-gray-700 text-sm font-bold mb-2" for="email">
                            "Email"
                        </label>
                        <input
                            id="email"
                            type="email"
                            class="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:border-blue-500"
                            placeholder="you@example.com"
                            prop:value=move || email.get()
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="mb-4">
                        <label class="block text-gray-700 text-sm font-bold mb-2" for="password">
                            "Password"
                        </label>
                        <input
                            id="password"
                            type="password"
                            class="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:border-blue-500"
                            placeholder="8文字以上"
                            prop:value=move || password.get()
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="mb-6">
                        <label class="block text-gray-700 text-sm font-bold mb-2" for="password-confirm">
                            "Password (確認)"
                        </label>
                        <input
                            id="password-confirm"
                            type="password"
                            class="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:border-blue-500"
                            placeholder="もう一度入力"
                            prop:value=move || password_confirm.get()
                            on:input=move |ev| set_password_confirm.set(event_target_value(&ev))
                        />
                    </div>

                    <button
                        type="submit"
                        class="w-full py-2 px-4 bg-blue-600 text-white font-bold rounded hover:bg-blue-700 active:bg-blue-800 disabled:opacity-50"
                        disabled=move || loading.get()
                    >
                        {move || if loading.get() { "Signing up..." } else { "Sign Up" }}
                    </button>
                </form>

                <div class="mt-6 border-t border-gray-200 pt-6">
                    <p class="text-center text-sm text-gray-500 mb-4">"または"</p>
                    <div class="flex flex-col gap-3">
                        <a
                            href=format!("{}/api/v1/oauth/google", api::base_url())
                            class="w-full py-2 px-4 bg-white border border-gray-300 text-gray-700 font-medium rounded hover:bg-gray-50 text-center"
                        >
                            "Sign up with Google"
                        </a>
                        <a
                            href=format!("{}/api/v1/oauth/facebook", api::base_url())
                            class="w-full py-2 px-4 bg-blue-800 text-white font-medium rounded hover:bg-blue-900 text-center"
                        >
                            "Sign up with Facebook"
                        </a>
                    </div>
                </div>

                <p class="mt-4 text-center text-sm text-gray-600">
                    "すでにアカウントをお持ちですか？ "
                    <A href="/login" attr:class="text-blue-600 hover:underline">"Sign In"</A>
                </p>
            </div>
        </main>
    }
}
