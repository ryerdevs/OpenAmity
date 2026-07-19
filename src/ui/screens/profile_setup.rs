use crate::app::{AppState, SESSION_KEY, STORAGE};
use crate::storage::db::Profile;
use crate::ui::avatar::avatar_to_data_url;
use dioxus::prelude::*;

#[component]
pub fn ProfileSetup(mut state: Signal<AppState>) -> Element {
    let mut username = use_signal(String::new);
    let mut display_name = use_signal(String::new);
    let avatar_bytes = use_signal(|| None::<Vec<u8>>);
    let mut error_msg = use_signal(|| Option::<String>::None);

    // Access the shared profile signal so we can update it after save.
    let mut profile_signal = use_context::<Signal<Profile>>();

    rsx! {
        div { class: "min-h-screen bg-base-300 flex items-center justify-center p-4 font-sans",
            div { class: "w-full max-w-[600px] card bg-base-100 shadow-2xl flex flex-col overflow-hidden relative animate-fade-in",

                // Header Banner
                div { class: "h-32 bg-primary relative w-full overflow-hidden",
                    div { class: "absolute inset-0 opacity-20 text-primary-content",
                        svg { class: "w-full h-full", preserve_aspect_ratio: "none", view_box: "0 0 100 100",
                            path { d: "M0 100 C 20 0 50 0 100 100 Z", fill: "currentColor" }
                        }
                    }
                }

                div { class: "card-body px-8 pb-8 pt-4 relative",
                    // Avatar uploader
                    div { class: "flex justify-center -mt-16 mb-6",
                        div { class: "relative group cursor-pointer",
                            onclick: {
                                let mut avatar_bytes = avatar_bytes;
                                move |_| {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
                                        .pick_file()
                                    {
                                        if let Ok(img) = image::open(&path) {
                                            let resized = img.resize(
                                                128,
                                                128,
                                                image::imageops::FilterType::Lanczos3,
                                            );
                                            let mut png_bytes = Vec::new();
                                            if resized
                                                .write_to(
                                                    &mut std::io::Cursor::new(&mut png_bytes),
                                                    image::ImageFormat::Png,
                                                )
                                                .is_ok()
                                            {
                                                avatar_bytes.set(Some(png_bytes));
                                            }
                                        }
                                    }
                                }
                            },
                            div { class: "w-28 h-28 rounded-full bg-base-100 p-1.5 shadow-xl",
                                div { class: "w-full h-full rounded-full bg-base-200 flex items-center justify-center overflow-hidden group-hover:bg-base-300 transition-colors border-2 border-dashed border-primary/50 group-hover:border-primary",
                                    if let Some(ref bytes) = *avatar_bytes.read() {
                                        img {
                                            src: "{avatar_to_data_url(bytes)}",
                                            class: "w-full h-full rounded-full object-cover"
                                        }
                                    } else {
                                        svg { class: "w-10 h-10 text-primary", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M3 9a2 2 0 012-2h.93a2 2 0 001.664-.89l.812-1.22A2 2 0 0110.07 4h3.86a2 2 0 011.664.89l.812 1.22A2 2 0 0018.07 7H19a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2V9z" }
                                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M15 13a3 3 0 11-6 0 3 3 0 016 0z" }
                                        }
                                    }
                                }
                            }
                            div { class: "absolute bottom-1 right-1 w-8 h-8 bg-primary rounded-full flex items-center justify-center border-4 border-base-100 shadow-md group-hover:scale-110 transition-transform",
                                svg { class: "w-4 h-4 text-primary-content", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "3",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 4v16m8-8H4" }
                                }
                            }
                        }
                    }

                    div { class: "text-center mb-8",
                        h2 { class: "card-title justify-center text-2xl font-bold mb-1", "Personaliza tu Perfil" }
                        p { class: "text-base-content/70 text-sm", "Así es como te verán los demás en OpenAmity." }
                    }

                    div { class: "flex flex-col gap-5",
                        div { class: "form-control",
                            label { class: "label", span { class: "label-text font-bold uppercase tracking-wide", "Nombre a Mostrar *" } }
                            input {
                                type: "text",
                                class: "input input-bordered input-primary w-full",
                                placeholder: "Ej: CyberPunk99",
                                value: "{display_name}",
                                oninput: move |evt| display_name.set(evt.value().clone())
                            }
                            label { class: "label", span { class: "label-text-alt text-base-content/60", "Tu nombre visible en los chats y servidores." } }
                        }

                        div { class: "form-control",
                            label { class: "label", span { class: "label-text font-bold uppercase tracking-wide", "Nombre de Usuario *" } }
                            input {
                                type: "text",
                                class: "input input-bordered input-primary w-full",
                                placeholder: "Ej: cyberpunk_oficial",
                                value: "{username}",
                                oninput: move |evt| {
                                    let mut val = evt.value().clone().to_lowercase();
                                    val.retain(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
                                    username.set(val);
                                }
                            }
                            label { class: "label", span { class: "label-text-alt text-base-content/60", "Identificador único. Solo letras minúsculas, números, puntos o guiones bajos." } }
                        }
                    }

                    if let Some(err) = error_msg() {
                        div { class: "alert alert-error mb-4 shadow-sm",
                            svg { class: "stroke-current shrink-0 h-6 w-6", fill: "none", view_box: "0 0 24 24", stroke_width: "2", path { stroke_linecap: "round", stroke_linejoin: "round", d: "M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z" } }
                            span { "{err}" }
                        }
                    }

                    div { class: "card-actions mt-8",
                        button {
                            class: "btn btn-primary w-full text-lg shadow-md",
                            disabled: display_name().trim().is_empty() || username().trim().is_empty(),
                            onclick: move |_| {
                                error_msg.set(None);
                                let Some(storage) = STORAGE.get() else {
                                    error_msg.set(Some(
                                        "Sesión no inicializada. Reinicia la app.".into(),
                                    ));
                                    return;
                                };
                                let Some(session_key) = SESSION_KEY.get() else {
                                    error_msg.set(Some(
                                        "Sesión no inicializada. Reinicia la app.".into(),
                                    ));
                                    return;
                                };
                                let profile = Profile {
                                    display_name: display_name().trim().to_string(),
                                    username: username().trim().to_string(),
                                    avatar: avatar_bytes(),
                                };
                                match storage.save_profile(session_key.expose(), &profile) {
                                    Ok(()) => {
                                        tracing::info!(
                                            "ProfileSetup: saved profile display_name='{}' avatar_len={}",
                                            profile.display_name,
                                            profile.avatar.as_ref().map(|a| a.len()).unwrap_or(0)
                                        );
                                        profile_signal.set(profile.clone());
                                        tracing::info!(
                                            "ProfileSetup: signal now avatar_len={}",
                                            profile_signal.read().avatar.as_ref().map(|a| a.len()).unwrap_or(0)
                                        );
                                        state.set(AppState::MainApp);
                                    }
                                    Err(e) => error_msg.set(Some(e.into())),
                                }
                            },
                            "Finalizar Configuración"
                        }
                    }
                }
            }
        }
    }
}
