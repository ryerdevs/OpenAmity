use crate::storage::db::Profile;
use crate::ui::avatar::avatar_to_data_url;
use dioxus::prelude::*;

#[component]
pub fn CreateServerModal(on_close: EventHandler<()>) -> Element {
    let mut server_name = use_signal(String::new);

    rsx! {
        div { class: "fixed inset-0 z-50 flex items-center justify-center bg-black/70 animate-fade-in",
            // Click outside to close
            div { class: "absolute inset-0 cursor-pointer", onclick: move |_| on_close.call(()) }

            div { class: "relative bg-[#313338] rounded-xl w-[440px] shadow-2xl overflow-hidden flex flex-col transform transition-transform animate-scale-up",
                div { class: "p-6 text-center",
                    h2 { class: "text-2xl font-bold text-[#F2F3F5] mb-2", "Personaliza tu servidor" }
                    p { class: "text-[#B5BAC1] text-sm px-4", "Ponle un nombre a tu nuevo servidor y añade un icono. Siempre podrás cambiarlo más tarde." }

                    div { class: "flex justify-center mt-6 mb-4",
                        div { class: "relative group cursor-pointer",
                            div { class: "w-20 h-20 rounded-full bg-[#1E1F22] border border-dashed border-[#5865F2]/50 flex items-center justify-center overflow-hidden transition-colors group-hover:border-[#5865F2] group-hover:bg-[#2B2D31]",
                                svg { class: "w-8 h-8 text-[#5865F2]", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M3 9a2 2 0 012-2h.93a2 2 0 001.664-.89l.812-1.22A2 2 0 0110.07 4h3.86a2 2 0 011.664.89l.812 1.22A2 2 0 0018.07 7H19a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2V9z" }
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M15 13a3 3 0 11-6 0 3 3 0 016 0z" }
                                }
                            }
                            div { class: "absolute top-0 right-0 bg-[#5865F2] rounded-full p-1 border-2 border-[#313338]",
                                svg { class: "w-3 h-3 text-white", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "3",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 4v16m8-8H4" }
                                }
                            }
                        }
                    }

                    div { class: "text-left mt-4",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "Nombre del Servidor *" }
                        input {
                            type: "text",
                            class: "w-full bg-[#1E1F22] text-[#F2F3F5] px-3 py-2.5 rounded text-sm outline-none focus:ring-2 focus:ring-[#5865F2] transition-all",
                            placeholder: "El servidor de CyberPunk99",
                            value: "{server_name}",
                            oninput: move |evt| server_name.set(evt.value().clone())
                        }
                    }
                }

                div { class: "bg-[#2B2D31] p-4 flex justify-between items-center",
                    button { class: "text-[#F2F3F5] text-sm hover:underline font-medium px-4 py-2",
                        onclick: move |_| on_close.call(()),
                        "Atrás"
                    }
                    button { class: "bg-[#5865F2] hover:bg-[#4752C4] text-white px-6 py-2.5 rounded font-medium text-sm transition-colors disabled:opacity-50",
                        disabled: server_name().trim().is_empty(),
                        onclick: move |_| {
                            if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                                let _ = bridge.tx.try_send(crate::network::NetworkMessage::CreateServer {
                                    name: server_name().clone(),
                                });
                            }
                            on_close.call(());
                        },
                        "Crear"
                    }
                }
                div { class: "bg-[#2B2D31] p-4 text-center border-t border-[#1E1F22]",
                    h3 { class: "text-[#F2F3F5] text-lg font-bold mb-2", "¿Ya tienes una invitación?" }
                    button { class: "text-[#B5BAC1] text-sm hover:underline bg-[#4E5058] hover:bg-[#6D6F78] w-full py-2 rounded transition-colors",
                        onclick: move |_| {
                            let mut modal = consume_context::<Signal<crate::ui::screens::main_layout::ModalState>>();
                            modal.set(crate::ui::screens::main_layout::ModalState::JoinServer);
                        },
                        "Unirse a un servidor"
                    }
                }
            }
        }
    }
}

#[component]
pub fn JoinServerModal(on_close: EventHandler<()>) -> Element {
    let mut ticket = use_signal(String::new);

    rsx! {
        div { class: "fixed inset-0 z-50 flex items-center justify-center bg-black/70 animate-fade-in",
            // Click outside to close
            div { class: "absolute inset-0 cursor-pointer", onclick: move |_| on_close.call(()) }

            div { class: "relative bg-[#313338] rounded-xl w-[440px] shadow-2xl overflow-hidden flex flex-col transform transition-transform animate-scale-up",
                div { class: "p-6 text-center",
                    h2 { class: "text-2xl font-bold text-[#F2F3F5] mb-2", "Unirse a un servidor" }
                    p { class: "text-[#B5BAC1] text-sm px-4 mb-6", "Ingresa una invitación debajo para unirte a un servidor existente." }

                    div { class: "text-left",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "ENLACE DE INVITACIÓN *" }
                        input {
                            type: "text",
                            class: "w-full bg-[#1E1F22] text-[#F2F3F5] px-3 py-2.5 rounded text-sm outline-none focus:ring-2 focus:ring-[#5865F2] transition-all",
                            placeholder: "amity-node-...",
                            value: "{ticket}",
                            oninput: move |evt| ticket.set(evt.value().clone())
                        }
                    }
                }

                div { class: "bg-[#2B2D31] p-4 flex justify-between items-center",
                    button { class: "text-[#F2F3F5] text-sm hover:underline font-medium px-4 py-2",
                        onclick: move |_| {
                            let mut modal = consume_context::<Signal<crate::ui::screens::main_layout::ModalState>>();
                            modal.set(crate::ui::screens::main_layout::ModalState::CreateServer);
                        },
                        "Atrás"
                    }
                    button { class: "bg-[#5865F2] hover:bg-[#4752C4] text-white px-6 py-2.5 rounded font-medium text-sm transition-colors disabled:opacity-50",
                        disabled: ticket().trim().is_empty(),
                        onclick: move |_| {
                            if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                                let _ = bridge.tx.try_send(crate::network::NetworkMessage::JoinServer {
                                    ticket_str: ticket().clone(),
                                });
                            }
                            on_close.call(());
                        },
                        "Unirse al servidor"
                    }
                }
            }
        }
    }
}

#[component]
pub fn UserSettingsModal(on_close: EventHandler<()>) -> Element {
    let profile = use_context::<Signal<Profile>>();
    let mut editing_field = use_signal(|| None::<String>);
    let mut edit_value = use_signal(String::new);
    let mut error_msg = use_signal(|| Option::<String>::None);

    let avatar_letter = {
        let p = profile.read();
        p.display_name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| {
                p.username
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_else(|| "?".to_string())
            })
    };

    let display_name_display = {
        let p = profile.read();
        if p.display_name.is_empty() {
            "-".to_string()
        } else {
            p.display_name.clone()
        }
    };
    let username_display = {
        let p = profile.read();
        if p.username.is_empty() {
            "-".to_string()
        } else {
            p.username.clone()
        }
    };

    rsx! {
        div { class: "fixed inset-0 z-50 flex bg-[#313338] animate-fade-in",
            // Sidebar Settings
            div { class: "w-1/3 min-w-[250px] max-w-[300px] bg-[#2B2D31] h-full flex flex-col items-end py-14 px-4 overflow-y-auto",
                div { class: "w-48 flex flex-col gap-1",
                    h3 { class: "text-xs font-bold text-[#949BA4] uppercase tracking-wider mb-2 px-2", "Ajustes de Usuario" }

                    div { class: "px-2 py-1.5 bg-[#404249] text-[#F2F3F5] rounded font-medium cursor-pointer mb-1", "Mi Cuenta" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Perfiles" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Privacidad y Seguridad" }

                    div { class: "w-full h-px bg-[#3F4147] my-3" }

                    h3 { class: "text-xs font-bold text-[#949BA4] uppercase tracking-wider mb-2 px-2", "Ajustes de Aplicación" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Voz y Video" }
                    div { class: "px-2 py-1.5 text-[#B5BAC1] hover:bg-[#35373C] hover:text-[#DBDEE1] rounded font-medium cursor-pointer mb-1", "Apariencia" }

                    div { class: "w-full h-px bg-[#3F4147] my-3" }

                    div { class: "px-2 py-1.5 text-[#F23F43] hover:bg-[#F23F43]/10 rounded font-medium cursor-pointer", "Cerrar Sesión" }
                }
            }

            // Content
            div { class: "flex-1 h-full py-14 px-10 overflow-y-auto relative",
                div { class: "max-w-[740px]",
                    h2 { class: "text-xl font-bold text-[#F2F3F5] mb-6", "Mi Cuenta" }

                    div { class: "bg-[#1E1F22] rounded-xl overflow-hidden mb-6",
                        div { class: "h-24 bg-[#5865F2] w-full relative" }
                        div { class: "px-4 pb-4 relative",
                            div { class: "flex justify-between items-start",
                                div { class: "flex flex-col items-start",
                                        div { class: "w-20 h-20 rounded-full bg-[#1E1F22] p-1.5 -mt-10 relative cursor-pointer group",
                                            onclick: {
                                                let mut profile = profile;
                                                move |_| {
                                                    tracing::info!("Avatar click: Opening file dialog");
                                                    if let Some(path) = rfd::FileDialog::new()
                                                        .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
                                                        .pick_file()
                                                    {
                                                        tracing::info!("Selected avatar file: {:?}", path);
                                                        match image::open(&path) {
                                                            Ok(img) => {
                                                                let resized = img.resize(
                                                                    128,
                                                                    128,
                                                                    image::imageops::FilterType::Lanczos3,
                                                                );
                                                                let mut png_bytes = Vec::new();
                                                                if let Err(e) = resized.write_to(
                                                                    &mut std::io::Cursor::new(&mut png_bytes),
                                                                    image::ImageFormat::Png,
                                                                ) {
                                                                    tracing::error!("Failed to write resized image: {}", e);
                                                                } else {
                                                                    let Some(storage) = crate::app::STORAGE.get() else {
                                                                        tracing::error!("STORAGE not initialized");
                                                                        return;
                                                                    };
                                                                    let Some(session_key) = crate::app::SESSION_KEY.get() else {
                                                                        tracing::error!("SESSION_KEY not initialized");
                                                                        return;
                                                                    };
                                                                    let mut current = profile.read().clone();
                                                                    current.avatar = Some(png_bytes);
                                                                    if let Err(e) = storage.save_profile(session_key.expose(), &current) {
                                                                        tracing::error!("Failed to save profile: {}", e);
                                                                    } else {
                                                                        profile.set(current);
                                                                        tracing::info!("Avatar updated successfully");
                                                                    }
                                                                }
                                                            }
                                                            Err(e) => {
                                                                tracing::error!("Failed to open image {:?}: {}", path, e);
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                            {
                                                let p = profile.read();
                                                if let Some(ref avatar) = p.avatar {
                                                    rsx! {
                                                        img {
                                                            src: "{avatar_to_data_url(avatar)}",
                                                            class: "w-full h-full rounded-full object-cover border-2 border-transparent group-hover:opacity-75 transition-opacity"
                                                        }
                                                        div { class: "absolute inset-0 m-1.5 rounded-full flex items-center justify-center bg-black/50 opacity-0 group-hover:opacity-100 transition-opacity",
                                                            span { class: "text-white text-xs font-bold uppercase", "Cambiar" }
                                                        }
                                                    }
                                                } else {
                                                    rsx! {
                                                        div { class: "w-full h-full rounded-full bg-[#5865F2] flex items-center justify-center text-white font-bold text-2xl border-2 border-transparent group-hover:opacity-75 transition-opacity",
                                                            "{avatar_letter}"
                                                        }
                                                        div { class: "absolute inset-0 m-1.5 rounded-full flex items-center justify-center bg-black/50 opacity-0 group-hover:opacity-100 transition-opacity",
                                                            span { class: "text-white text-[10px] font-bold uppercase text-center", "Subir\navatar" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                }
                                button {
                                    class: "mt-4 bg-[#5865F2] hover:bg-[#4752C4] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                    onclick: move |_| {
                                        if editing_field().is_some() {
                                            editing_field.set(None);
                                        } else {
                                            editing_field.set(Some("all".to_string()));
                                        }
                                    },
                                    if editing_field().as_deref() == Some("all") { "Cancelar" } else { "Editar Perfil de Usuario" }
                                }
                            }

                            div { class: "mt-4 bg-[#2B2D31] rounded-lg p-4 flex flex-col gap-4",
                                // Display Name field
                                div { class: "flex justify-between items-center",
                                    div {
                                        div { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Nombre a Mostrar" }
                                        if editing_field().as_deref() == Some("display_name")
                                            || editing_field().as_deref() == Some("all")
                                        {
                                            input {
                                                class: "w-full bg-[#1E1F22] text-[#F2F3F5] px-3 py-1.5 rounded text-sm outline-none focus:ring-2 focus:ring-[#5865F2] mt-1",
                                                value: "{edit_value}",
                                                oninput: move |evt| edit_value.set(evt.value().clone())
                                            }
                                        } else {
                                            div { class: "text-[#F2F3F5] text-base", "{display_name_display}" }
                                        }
                                    }
                                    {
                                        let current_editing = editing_field();
                                        let is_editing_dn = current_editing.as_deref() == Some("display_name")
                                            || current_editing.as_deref() == Some("all");
                                        if is_editing_dn {
                                            rsx! {
                                                div { class: "flex gap-2",
                                                    button {
                                                        class: "bg-[#F23F43] hover:bg-[#D13338] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                        onclick: move |_| {
                                                            editing_field.set(None);
                                                            error_msg.set(None);
                                                        },
                                                        "Cancelar"
                                                    }
                                                    button {
                                                        class: "bg-[#23A55A] hover:bg-[#1C8649] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                        onclick: {
                                                            let mut profile = profile;
                                                            let edit_value = edit_value;
                                                            let mut editing_field = editing_field;
                                                            let mut error_msg = error_msg;
                                                            move |_| {
                                                                let new_value = edit_value().trim().to_string();
                                                                if new_value.is_empty() {
                                                                    return;
                                                                }
                                                                let Some(storage) = crate::app::STORAGE.get() else {
                                                                    error_msg.set(Some("Almacenamiento no disponible".into()));
                                                                    return;
                                                                };
                                                                let Some(session_key) = crate::app::SESSION_KEY.get() else {
                                                                    error_msg.set(Some("Sesión no inicializada".into()));
                                                                    return;
                                                                };
                                                                let mut current = profile.read().clone();
                                                                current.display_name = new_value;
                                                                match storage.save_profile(session_key.expose(), &current) {
                                                                    Ok(()) => {
                                                                        profile.set(current);
                                                                        editing_field.set(None);
                                                                        error_msg.set(None);
                                                                    }
                                                                    Err(e) => error_msg.set(Some(e.into())),
                                                                }
                                                            }
                                                        },
                                                        "Guardar"
                                                    }
                                                }
                                            }
                                        } else {
                                            rsx! {
                                                button {
                                                    class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                    onclick: move |_| {
                                                        let p = profile.read();
                                                        edit_value.set(p.display_name.clone());
                                                        editing_field.set(Some("display_name".to_string()));
                                                    },
                                                    "Editar"
                                                }
                                            }
                                        }
                                    }
                                }

                                // Username field
                                div { class: "flex justify-between items-center",
                                    div {
                                        div { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Nombre de Usuario" }
                                        if editing_field().as_deref() == Some("username")
                                            || editing_field().as_deref() == Some("all")
                                        {
                                            input {
                                                class: "w-full bg-[#1E1F22] text-[#F2F3F5] px-3 py-1.5 rounded text-sm outline-none focus:ring-2 focus:ring-[#5865F2] mt-1",
                                                value: "{edit_value}",
                                                oninput: move |evt| edit_value.set(evt.value().clone())
                                            }
                                        } else {
                                            div { class: "text-[#F2F3F5] text-base", "{username_display}" }
                                        }
                                    }
                                    {
                                        let current_editing = editing_field();
                                        let is_editing_un = current_editing.as_deref() == Some("username")
                                            || current_editing.as_deref() == Some("all");
                                        if is_editing_un {
                                            rsx! {
                                                div { class: "flex gap-2",
                                                    button {
                                                        class: "bg-[#F23F43] hover:bg-[#D13338] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                        onclick: move |_| {
                                                            editing_field.set(None);
                                                            error_msg.set(None);
                                                        },
                                                        "Cancelar"
                                                    }
                                                    button {
                                                        class: "bg-[#23A55A] hover:bg-[#1C8649] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                        onclick: {
                                                            let mut profile = profile;
                                                            let edit_value = edit_value;
                                                            let mut editing_field = editing_field;
                                                            let mut error_msg = error_msg;
                                                            move |_| {
                                                                let new_value = edit_value().trim().to_string();
                                                                if new_value.is_empty() {
                                                                    return;
                                                                }
                                                                let Some(storage) = crate::app::STORAGE.get() else {
                                                                    error_msg.set(Some("Almacenamiento no disponible".into()));
                                                                    return;
                                                                };
                                                                let Some(session_key) = crate::app::SESSION_KEY.get() else {
                                                                    error_msg.set(Some("Sesión no inicializada".into()));
                                                                    return;
                                                                };
                                                                let mut current = profile.read().clone();
                                                                current.username = new_value;
                                                                match storage.save_profile(session_key.expose(), &current) {
                                                                    Ok(()) => {
                                                                        profile.set(current);
                                                                        editing_field.set(None);
                                                                        error_msg.set(None);
                                                                    }
                                                                    Err(e) => error_msg.set(Some(e.into())),
                                                                }
                                                            }
                                                        },
                                                        "Guardar"
                                                    }
                                                }
                                            }
                                        } else {
                                            rsx! {
                                                button {
                                                    class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-1.5 rounded text-sm font-medium transition-colors",
                                                    onclick: move |_| {
                                                        let p = profile.read();
                                                        edit_value.set(p.username.clone());
                                                        editing_field.set(Some("username".to_string()));
                                                    },
                                                    "Editar"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(err) = error_msg() {
                        div { class: "alert alert-error mb-4 shadow-sm",
                            svg { class: "stroke-current shrink-0 h-6 w-6", fill: "none", view_box: "0 0 24 24", stroke_width: "2",
                                path { stroke_linecap: "round", stroke_linejoin: "round", d: "M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z" }
                            }
                            span { "{err}" }
                        }
                    }

                    h3 { class: "text-xs font-bold text-[#B5BAC1] uppercase tracking-wider mb-2", "Autenticación Local" }
                    div { class: "bg-[#2B2D31] p-4 rounded-lg flex justify-between items-center",
                        div {
                            div { class: "text-[#F2F3F5] font-medium mb-1", "Contraseña Local" }
                            div { class: "text-sm text-[#949BA4]", "Tu contraseña cifra tu semilla localmente." }
                        }
                        button { class: "bg-[#4E5058] hover:bg-[#6D6F78] text-white px-4 py-2 rounded text-sm font-medium transition-colors", "Cambiar Contraseña" }
                    }
                }

                // Close button
                div { class: "absolute top-14 right-10 flex flex-col items-center gap-2 cursor-pointer group",
                    onclick: move |_| on_close.call(()),
                    div { class: "w-9 h-9 rounded-full border-2 border-[#B5BAC1] flex items-center justify-center group-hover:bg-[#35373C] transition-colors",
                        svg { class: "w-5 h-5 text-[#B5BAC1]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M6 18L18 6M6 6l12 12" }
                        }
                    }
                    span { class: "text-xs font-bold text-[#B5BAC1] uppercase", "Esc" }
                }
            }
        }
    }
}

#[component]
pub fn InviteModal(server_id: String, on_close: EventHandler<()>) -> Element {
    let servers = consume_context::<Signal<Vec<crate::app::ServerData>>>();
    let mut copied = use_signal(|| false);

    let (server_name, invite_code) = {
        let s = servers.read();
        if let Some(s_data) = s.iter().find(|s| s.id == server_id) {
            (s_data.name.clone(), s_data.ticket.clone())
        } else {
            ("Desconocido".to_string(), "No disponible".to_string())
        }
    };

    rsx! {
        div { class: "fixed inset-0 z-[200] flex items-center justify-center bg-black/70 animate-fade-in",
            // Click outside to close
            div { class: "absolute inset-0 cursor-pointer", onclick: move |_| on_close.call(()) }

            div { class: "relative bg-[#313338] rounded-xl w-[440px] shadow-2xl overflow-hidden flex flex-col transform transition-transform animate-scale-up",
                // Close button (X) top right
                button {
                    class: "absolute top-4 right-4 text-[#949BA4] hover:text-[#DBDEE1] transition-colors",
                    onclick: move |_| on_close.call(()),
                    svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                    }
                }
                div { class: "p-6",
                    h2 { class: "text-xl font-bold text-[#F2F3F5] mb-2", "Invitar amigos a {server_name}" }
                    div { class: "text-left mt-4",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "O ENVIAR ESTE ENLACE DE INVITACIÓN" }
                        div { class: "flex items-center bg-[#1E1F22] rounded-md p-1 pr-1.5 focus-within:ring-1 focus-within:ring-[#5865F2]",
                            input {
                                type: "text",
                                readonly: true,
                                class: "w-full bg-transparent text-[#F2F3F5] px-3 py-2 text-sm outline-none border-none",
                                value: "{invite_code}"
                            }
                            button {
                                class: format!(
                                    "px-4 py-1.5 rounded font-medium text-sm transition-colors whitespace-nowrap {}",
                                    if copied() {
                                        "bg-[#23A559] hover:bg-[#1D8246] text-white"
                                    } else {
                                        "bg-[#5865F2] hover:bg-[#4752C4] text-white"
                                    }
                                ),
                                onclick: {
                                    let code = invite_code.clone();
                                    move |_| {
                                        if let Ok(mut clipboard) = arboard::Clipboard::new() {
                                            let _ = clipboard.set_text(code.clone());
                                        }
                                        copied.set(true);
                                        tracing::info!("InviteModal: Copy invite code - {}", code);
                                        
                                        // Reset "Copiado" state after 2 seconds
                                        let mut copied_sig = copied;
                                        spawn(async move {
                                            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                                            copied_sig.set(false);
                                        });
                                    }
                                },
                                if copied() { "¡Copiado!" } else { "Copiar" }
                            }
                        }
                        div { class: "text-xs text-[#949BA4] mt-2", "Tus invitaciones no caducan." }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CreateChannelModal(server_id: String, on_close: EventHandler<()>) -> Element {
    let mut channel_name = use_signal(|| "".to_string());
    let mut is_voice = use_signal(|| false);

    rsx! {
        div { class: "fixed inset-0 z-50 flex items-center justify-center bg-black/70 animate-fade-in",
            div { class: "absolute inset-0 cursor-pointer", onclick: move |_| on_close.call(()) }

            div { class: "relative bg-[#313338] rounded-xl w-[440px] shadow-2xl overflow-hidden flex flex-col transform transition-transform animate-scale-up",
                div { class: "p-6",
                    h2 { class: "text-xl font-bold text-[#F2F3F5] mb-4", "Crear canal" }
                    
                    div { class: "mb-6",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "Tipo de canal" }
                        div { class: format!("bg-[#2B2D31] rounded-lg p-2 mb-2 cursor-pointer flex items-center gap-3 transition-colors hover:bg-[#35373C] {}", if !is_voice() { "bg-[#4E5058]" } else { "" }),
                            onclick: move |_| is_voice.set(false),
                            div { class: "w-10 h-10 rounded-full bg-[#1E1F22] flex items-center justify-center flex-shrink-0 text-[#B5BAC1]",
                                span { class: "text-xl font-light", "#" }
                            }
                            div { class: "flex-1",
                                div { class: "text-[#F2F3F5] font-medium text-base", "Texto" }
                                div { class: "text-[#949BA4] text-xs leading-snug", "Envía mensajes, imágenes, emojis, opiniones y bromas." }
                            }
                            div { class: "mr-2 w-5 h-5 rounded-full border-2 border-[#5865F2] flex items-center justify-center",
                                if !is_voice() {
                                    div { class: "w-2.5 h-2.5 rounded-full bg-[#5865F2]" }
                                }
                            }
                        }
                        
                        div { class: format!("bg-[#2B2D31] rounded-lg p-2 cursor-pointer flex items-center gap-3 transition-colors hover:bg-[#35373C] {}", if is_voice() { "bg-[#4E5058]" } else { "" }),
                            onclick: move |_| is_voice.set(true),
                            div { class: "w-10 h-10 rounded-full bg-[#1E1F22] flex items-center justify-center flex-shrink-0 text-[#B5BAC1]",
                                span { class: "text-xl font-light", "🔊" }
                            }
                            div { class: "flex-1",
                                div { class: "text-[#F2F3F5] font-medium text-base", "Voz" }
                                div { class: "text-[#949BA4] text-xs leading-snug", "Reúnete con tus amigos usando la voz." }
                            }
                            div { class: "mr-2 w-5 h-5 rounded-full border-2 border-[#5865F2] flex items-center justify-center",
                                if is_voice() {
                                    div { class: "w-2.5 h-2.5 rounded-full bg-[#5865F2]" }
                                }
                            }
                        }
                    }

                    div { class: "text-left mb-2",
                        label { class: "block text-xs font-bold text-[#B5BAC1] uppercase tracking-wide mb-2", "Nombre del canal" }
                        div { class: "relative",
                            span { class: "absolute left-3 top-2.5 text-[#949BA4] select-none text-lg leading-none font-light", if is_voice() { "🔊" } else { "#" } }
                            input {
                                type: "text",
                                class: "w-full bg-[#1E1F22] text-[#F2F3F5] pl-9 pr-3 py-2.5 rounded text-sm outline-none focus:ring-1 focus:ring-[#5865F2] transition-all",
                                placeholder: "nuevo-canal",
                                value: "{channel_name}",
                                oninput: move |evt| channel_name.set(evt.value().clone())
                            }
                        }
                    }
                }

                div { class: "bg-[#2B2D31] p-4 flex justify-between items-center",
                    button { class: "text-[#F2F3F5] text-sm hover:underline font-medium px-4 py-2",
                        onclick: move |_| on_close.call(()),
                        "Cancelar"
                    }
                    button { class: "bg-[#5865F2] hover:bg-[#4752C4] text-white px-6 py-2.5 rounded font-medium text-sm transition-colors disabled:opacity-50",
                        disabled: channel_name().trim().is_empty(),
                        onclick: {
                            let s_id = server_id.clone();
                            move |_| {
                                let mut servers_signal = consume_context::<Signal<Vec<crate::app::ServerData>>>();
                                let mut servers = servers_signal.write();
                                if let Some(server) = servers.iter_mut().find(|server| server.id == s_id) {
                                    let sanitized = channel_name().trim().to_lowercase().replace(" ", "-");
                                    let new_channel = if is_voice() {
                                        format!("v-{}", sanitized)
                                    } else {
                                        sanitized
                                    };
                                    if !server.channels.contains(&new_channel) {
                                        server.channels.push(new_channel);
                                    }
                                }
                                
                                if let Some(storage) = crate::app::STORAGE.get() {
                                    if let Ok(json) = serde_json::to_vec(&*servers) {
                                        let _ = storage.save_servers_json(&json);
                                    }
                                }
                                
                                on_close.call(());
                            }
                        },
                        "Crear canal"
                    }
                }
            }
        }
    }
}
