use crate::app::{AppState, SESSION_KEY, STORAGE};
use crate::identity::keys::{self, SessionKey};
use crate::storage::db;
use dioxus::prelude::*;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
enum Step {
    Welcome,
    SecurityIntro,
    ActionSelect,
    PasswordSetup,
    GenerateSeed,
    ImportSeed,
}

#[component]
pub fn Onboarding(mut state: Signal<AppState>) -> Element {
    let mut step = use_signal(|| Step::Welcome);
    let mut seed = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut confirm_pwd = use_signal(|| String::new());
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut is_import = use_signal(|| false);

    let mut next_step = move |next: Step| {
        error_msg.set(None);
        step.set(next);
    };

    let mut finish_onboarding = move || {
        error_msg.set(None);
        if password().len() < 8 {
            error_msg.set(Some(
                "La contraseña debe tener al menos 8 caracteres.".into(),
            ));
            return;
        }

        match keys::derive_root_key(&seed()) {
            Ok(_) => match keys::derive_encryption_key(&password()) {
                Ok(enc_key) => match db::Storage::new("openamity.redb") {
                    Ok(db) => {
                        if let Err(e) = db.save_encrypted_seed(&enc_key, &seed()) {
                            error_msg.set(Some(e.into()));
                        } else {
                            let _ = SESSION_KEY.set(SessionKey::new(enc_key));
                            let _ = STORAGE.set(Arc::new(db));
                            state.set(AppState::ProfileSetup);
                        }
                    }
                    Err(e) => error_msg.set(Some(e.into())),
                },
                Err(e) => error_msg.set(Some(e.into())),
            },
            Err(e) => error_msg.set(Some(e.into())),
        }
    };

    rsx! {
        div { class: "min-h-screen bg-base-300 flex items-center justify-center p-4 font-sans",
            div { class: "w-full max-w-[560px] card bg-base-100 shadow-2xl flex flex-col overflow-hidden relative",

                // DaisyUI Steps for Progress
                div { class: "bg-base-200 py-4 flex justify-center w-full",
                    ul { class: "steps steps-horizontal w-full px-8",
                        li { class: format!("step {}", if step() != Step::Welcome { "step-primary" } else { "step-primary" }), "Inicio" }
                        li { class: format!("step {}", if step() == Step::Welcome { "" } else { "step-primary" }), "Seguridad" }
                        li { class: format!("step {}", if matches!(step(), Step::Welcome | Step::SecurityIntro | Step::ActionSelect) { "" } else { "step-primary" }), "Clave" }
                        li { class: format!("step {}", if matches!(step(), Step::GenerateSeed | Step::ImportSeed) { "step-primary" } else { "" }), "Semilla" }
                    }
                }

                div { class: "card-body p-8",
                    match step() {
                        Step::Welcome => rsx! {
                            div { class: "flex flex-col items-center text-center animate-fade-in",
                                div { class: "avatar placeholder mb-6",
                                    div { class: "bg-primary text-primary-content rounded-full w-24 shadow-xl",
                                        svg { class: "w-12 h-12", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M21 12a9 9 0 01-9 9m9-9a9 9 0 00-9-9m9 9H3m9 9a9 9 0 01-9-9m9 9c1.657 0 3-4.03 3-9s-1.343-9-3-9m0 18c-1.657 0-3-4.03-3-9s1.343-9 3-9m-9 9a9 9 0 019-9" }
                                        }
                                    }
                                }
                                h1 { class: "text-3xl font-extrabold mb-3 tracking-tight", "Bienvenido a OpenAmity" }
                                p { class: "text-base-content/70 text-lg mb-8 leading-relaxed",
                                    "La plataforma de comunicación donde tú tienes el control total. Sin servidores centrales, sin recolección de datos."
                                }
                                button {
                                    class: "btn btn-primary w-full text-lg shadow-md",
                                    onclick: move |_| next_step(Step::SecurityIntro),
                                    "Comenzar"
                                }
                            }
                        },
                        Step::SecurityIntro => rsx! {
                            div { class: "flex flex-col animate-fade-in",
                                h2 { class: "card-title text-2xl font-bold mb-2", "Tu Identidad, Tu Responsabilidad" }
                                p { class: "text-base-content/70 mb-6 leading-relaxed",
                                    "A diferencia de otras apps, OpenAmity no usa emails ni contraseñas almacenadas en la nube."
                                }

                                div { class: "bg-base-200 rounded-box p-5 mb-6 border border-base-300",
                                    div { class: "flex items-start gap-4 mb-4",
                                        div { class: "text-success mt-1",
                                            svg { class: "w-6 h-6", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" }
                                            }
                                        }
                                        div {
                                            h4 { class: "font-semibold", "Frase Semilla (12 palabras)" }
                                            p { class: "text-base-content/60 text-sm leading-relaxed", "Es tu única llave. Si la pierdes, perderás tu cuenta para siempre. Nadie puede recuperarla por ti." }
                                        }
                                    }
                                    div { class: "flex items-start gap-4",
                                        div { class: "text-warning mt-1",
                                            svg { class: "w-6 h-6", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" }
                                            }
                                        }
                                        div {
                                            h4 { class: "font-semibold", "Contraseña Local" }
                                            p { class: "text-base-content/60 text-sm leading-relaxed", "Protegeremos tu frase semilla en este dispositivo cifrándola con una contraseña. Si alguien roba tu PC, no podrá abrir tu cuenta sin ella." }
                                        }
                                    }
                                }

                                div { class: "flex gap-3",
                                    button { class: "btn btn-ghost",
                                        onclick: move |_| next_step(Step::Welcome),
                                        "Volver"
                                    }
                                    button { class: "btn btn-primary flex-1 shadow-md",
                                        onclick: move |_| next_step(Step::ActionSelect),
                                        "Entendido"
                                    }
                                }
                            }
                        },
                        Step::ActionSelect => rsx! {
                            div { class: "flex flex-col animate-fade-in",
                                h2 { class: "card-title text-2xl font-bold mb-2", "¿Cómo quieres acceder?" }
                                p { class: "text-base-content/70 mb-6", "Crea una nueva identidad o recupera una existente." }

                                div { class: "flex flex-col gap-4 mb-8",
                                    button {
                                        class: "btn h-auto p-4 justify-start bg-base-200 border-base-300 hover:border-primary hover:bg-base-200 group text-left",
                                        onclick: move |_| {
                                            is_import.set(false);
                                            next_step(Step::PasswordSetup);
                                        },
                                        div { class: "w-12 h-12 bg-base-300 group-hover:bg-primary rounded-full flex items-center justify-center transition-colors text-base-content group-hover:text-primary-content shrink-0 mr-4",
                                            svg { class: "w-6 h-6", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 4v16m8-8H4" }
                                            }
                                        }
                                        div { class: "normal-case",
                                            h3 { class: "font-bold text-lg", "Crear nueva cuenta" }
                                            p { class: "text-base-content/60 text-sm mt-0.5 font-normal", "Generaremos una nueva frase semilla segura para ti." }
                                        }
                                    }

                                    button {
                                        class: "btn h-auto p-4 justify-start bg-base-200 border-base-300 hover:border-success hover:bg-base-200 group text-left",
                                        onclick: move |_| {
                                            is_import.set(true);
                                            next_step(Step::PasswordSetup);
                                        },
                                        div { class: "w-12 h-12 bg-base-300 group-hover:bg-success rounded-full flex items-center justify-center transition-colors text-base-content group-hover:text-success-content shrink-0 mr-4",
                                            svg { class: "w-6 h-6", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" }
                                            }
                                        }
                                        div { class: "normal-case",
                                            h3 { class: "font-bold text-lg", "Ya tengo una cuenta" }
                                            p { class: "text-base-content/60 text-sm mt-0.5 font-normal", "Ingresa tu frase semilla de 12 palabras para recuperarla." }
                                        }
                                    }
                                }

                                button { class: "btn btn-ghost w-max mx-auto",
                                    onclick: move |_| next_step(Step::SecurityIntro),
                                    "Atrás"
                                }
                            }
                        },
                        Step::PasswordSetup => rsx! {
                            div { class: "flex flex-col animate-fade-in",
                                h2 { class: "card-title text-2xl font-bold mb-2", "Protege tu cuenta local" }
                                p { class: "text-base-content/70 mb-6", "Establece una contraseña fuerte para cifrar tu sesión en este dispositivo." }

                                div { class: "form-control gap-4 mb-6",
                                    div {
                                        label { class: "label", span { class: "label-text font-bold uppercase tracking-wide", "Contraseña" } }
                                        input {
                                            type: "password",
                                            class: "input input-bordered input-primary w-full",
                                            placeholder: "Mínimo 8 caracteres",
                                            value: "{password}",
                                            oninput: move |evt| password.set(evt.value().clone())
                                        }
                                    }
                                    div {
                                        label { class: "label", span { class: "label-text font-bold uppercase tracking-wide", "Confirmar Contraseña" } }
                                        input {
                                            type: "password",
                                            class: "input input-bordered input-primary w-full",
                                            placeholder: "Repite la contraseña",
                                            value: "{confirm_pwd}",
                                            oninput: move |evt| confirm_pwd.set(evt.value().clone())
                                        }
                                    }
                                }

                                if let Some(err) = error_msg() {
                                    div { class: "alert alert-error mb-4",
                                        svg { class: "stroke-current shrink-0 h-6 w-6", fill: "none", view_box: "0 0 24 24", stroke_width: "2", path { stroke_linecap: "round", stroke_linejoin: "round", d: "M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z" } }
                                        span { "{err}" }
                                    }
                                }

                                div { class: "flex gap-3 mt-auto",
                                    button { class: "btn btn-ghost",
                                        onclick: move |_| next_step(Step::ActionSelect),
                                        "Atrás"
                                    }
                                    button { class: "btn btn-primary flex-1 shadow-md",
                                        disabled: password().is_empty() || password() != confirm_pwd(),
                                        onclick: move |_| {
                                            if password().len() < 8 {
                                                error_msg.set(Some("La contraseña debe tener al menos 8 caracteres.".into()));
                                            } else if password() != confirm_pwd() {
                                                error_msg.set(Some("Las contraseñas no coinciden.".into()));
                                            } else {
                                                error_msg.set(None);
                                                if is_import() {
                                                    next_step(Step::ImportSeed);
                                                } else {
                                                    seed.set(keys::generate_new_seed_phrase());
                                                    next_step(Step::GenerateSeed);
                                                }
                                            }
                                        },
                                        "Continuar"
                                    }
                                }
                            }
                        },
                        Step::GenerateSeed => rsx! {
                            div { class: "flex flex-col animate-fade-in",
                                h2 { class: "card-title text-2xl font-bold mb-2", "Tu Frase Semilla" }
                                div { class: "alert alert-warning mb-6 shadow-sm",
                                    svg { class: "stroke-current shrink-0 h-6 w-6", fill: "none", view_box: "0 0 24 24", stroke_width: "2", path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" } }
                                    span { class: "text-sm", "⚠️ Escribe estas 12 palabras en un papel y guárdalo en un lugar seguro. NO las compartas con nadie." }
                                }

                                div { class: "grid grid-cols-3 gap-3 mb-8 bg-base-200 p-4 rounded-box border border-base-300",
                                    for (i, word) in seed().split_whitespace().enumerate() {
                                        div { class: "flex items-center bg-base-100 rounded px-3 py-2 shadow-sm",
                                            span { class: "text-base-content/50 text-xs font-mono w-5 select-none", "{i + 1}." }
                                            span { class: "font-semibold tracking-wide", "{word}" }
                                        }
                                    }
                                }

                                if let Some(err) = error_msg() {
                                    div { class: "alert alert-error mb-4",
                                        span { "{err}" }
                                    }
                                }

                                div { class: "flex flex-col gap-3",
                                    button { class: "btn btn-success text-white w-full shadow-md",
                                        onclick: move |_| finish_onboarding(),
                                        svg { class: "w-5 h-5", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2", path { stroke_linecap: "round", stroke_linejoin: "round", d: "M5 13l4 4L19 7" } }
                                        "Ya las he guardado, Entrar"
                                    }
                                    button { class: "btn btn-ghost w-full",
                                        onclick: move |_| next_step(Step::PasswordSetup),
                                        "Volver"
                                    }
                                }
                            }
                        },
                        Step::ImportSeed => rsx! {
                            div { class: "flex flex-col animate-fade-in",
                                h2 { class: "card-title text-2xl font-bold mb-2", "Recuperar Cuenta" }
                                p { class: "text-base-content/70 mb-6", "Ingresa tus 12 palabras secretas separadas por espacios." }

                                textarea {
                                    class: "textarea textarea-bordered textarea-primary w-full h-32 mb-6 font-mono text-lg leading-relaxed resize-none",
                                    placeholder: "palabra1 palabra2 palabra3...",
                                    value: "{seed}",
                                    oninput: move |evt| seed.set(evt.value().clone())
                                }

                                if let Some(err) = error_msg() {
                                    div { class: "alert alert-error mb-4",
                                        span { "{err}" }
                                    }
                                }

                                div { class: "flex gap-3 mt-auto",
                                    button { class: "btn btn-ghost",
                                        onclick: move |_| next_step(Step::PasswordSetup),
                                        "Atrás"
                                    }
                                    button { class: "btn btn-primary flex-1 shadow-md",
                                        disabled: seed().is_empty(),
                                        onclick: move |_| {
                                            if !keys::is_valid_seed(&seed()) {
                                                error_msg.set(Some("La frase semilla es inválida. Verifica que sean las 12 palabras correctas.".into()));
                                            } else {
                                                finish_onboarding();
                                            }
                                        },
                                        "Recuperar y Entrar"
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
