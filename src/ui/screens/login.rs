use crate::app::{AppState, SESSION_KEY, STORAGE};
use crate::identity::keys;
use dioxus::prelude::*;

#[component]
pub fn Login(mut state: Signal<AppState>) -> Element {
    let mut password = use_signal(String::new);
    let mut error_msg = use_signal(|| Option::<String>::None);

    let mut do_login = move || {
        error_msg.set(None);
        match keys::derive_encryption_key(&password()) {
            Ok(enc_key) => {
                let storage = STORAGE.get().expect("STORAGE must be initialized");
                match storage.load_decrypted_seed(&enc_key) {
                    Ok(_) => {
                        // Seed is valid! Restore session key
                        let _ = SESSION_KEY.set(keys::SessionKey::new(enc_key));
                        
                        // Check if profile exists
                        if let Ok(Some(_)) = storage.load_profile(&enc_key) {
                            state.set(AppState::MainApp);
                        } else {
                            state.set(AppState::ProfileSetup);
                        }
                    }
                    Err(_) => {
                        error_msg.set(Some("Contraseña incorrecta.".into()));
                    }
                }
            }
            Err(e) => error_msg.set(Some(e.into())),
        }
    };

    rsx! {
        div { class: "min-h-screen bg-base-300 flex items-center justify-center p-4 font-sans",
            div { class: "w-full max-w-[400px] card bg-base-100 shadow-2xl flex flex-col p-8 animate-fade-in",
                div { class: "flex flex-col items-center text-center",
                    div { class: "avatar placeholder mb-6",
                        div { class: "bg-primary text-primary-content rounded-full w-20 shadow-xl",
                            svg { class: "w-10 h-10", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" }
                            }
                        }
                    }
                    h1 { class: "text-2xl font-bold mb-2", "Desbloquear Sesión" }
                    p { class: "text-base-content/70 mb-6", "Ingresa tu contraseña local." }

                    input {
                        type: "password",
                        class: "input input-bordered input-primary w-full mb-4",
                        placeholder: "Contraseña",
                        value: "{password}",
                        oninput: move |evt| password.set(evt.value().clone()),
                        onkeydown: move |evt| {
                            if evt.key() == Key::Enter {
                                do_login();
                            }
                        }
                    }

                    if let Some(err) = error_msg() {
                        div { class: "alert alert-error mb-4",
                            span { "{err}" }
                        }
                    }

                    button {
                        class: "btn btn-primary w-full shadow-md",
                        disabled: password().is_empty(),
                        onclick: move |_| do_login(),
                        "Entrar"
                    }
                }
            }
        }
    }
}
