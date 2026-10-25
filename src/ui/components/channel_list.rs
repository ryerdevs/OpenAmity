use crate::storage::db::Profile;
use crate::ui::avatar::avatar_to_data_url;
use dioxus::prelude::*;

#[component]
pub fn ChannelList(active_server: String, on_open_settings: EventHandler<()>) -> Element {
    let mut servers = consume_context::<Signal<Vec<crate::app::ServerData>>>();
    let mut active_channel = consume_context::<Signal<String>>();
    let profile = use_context::<Signal<Profile>>();
    
    // Find the current server data
    let server_data = servers.read().iter().find(|s| s.id == active_server).cloned();
    let (server_name, channels_list) = match server_data {
        Some(s) => (s.name.clone(), s.channels.clone()),
        None => ("Desconocido".to_string(), vec![]),
    };

    let (avatar_letter, display_text) = {
        let p = profile.read();
        let letter = p
            .display_name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| {
                p.username
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_else(|| "?".to_string())
            });
        let text = if p.display_name.is_empty() {
            if p.username.is_empty() {
                "Tú".to_string()
            } else {
                p.username.clone()
            }
        } else {
            p.display_name.clone()
        };
        (letter, text)
    };
    rsx! {
        div {
            class: "w-[240px] h-screen bg-[#2B2D31] flex flex-col flex-shrink-0",

            // Header del Servidor
            div { 
                class: "h-12 flex items-center px-4 shadow-[0_1px_2px_rgba(0,0,0,0.2)] hover:bg-[#35373C] cursor-pointer transition-colors z-10 relative",
                onclick: {
                    let s_id = active_server.clone();
                    move |evt| {
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        // Position the menu right below the header
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x - 100.0); // Offset to align nicely
                        state.y.set(coords.y + 20.0);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::ServerHeader { server_id: s_id.clone() });
                    }
                },
                h2 { class: "text-[#F2F3F5] font-bold truncate", "{server_name}" }
                svg { class: "w-4 h-4 text-[#DBDEE1] ml-auto", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                }
            }

            // Lista de Canales
            div { 
                class: "flex-1 overflow-y-auto px-2 py-4 custom-scrollbar",
                oncontextmenu: {
                    let s_id = active_server.clone();
                    let s_name = server_name.clone();
                    move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::ChannelArea { server_id: s_id.clone(), name: s_name.clone() });
                    }
                },
                
                // Categoría Texto
                div { class: "flex items-center text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-1 px-1 justify-between group",
                    div { class: "flex items-center",
                        svg { class: "w-3 h-3 mr-1", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                        }
                        span { class: "text-[11px] font-bold uppercase tracking-wider", "Canales de Texto" }
                    }
                    div { 
                        class: "opacity-0 group-hover:opacity-100 p-1 hover:bg-[#35373C] rounded",
                        onclick: {
                            let s_id = active_server.clone();
                            move |_| {
                                let mut s = servers.write();
                                if let Some(server) = s.iter_mut().find(|s| s.id == s_id) {
                                    let new_channel = format!("canal-{}", server.channels.len() + 1);
                                    server.channels.push(new_channel);
                                }
                                if let Some(storage) = crate::app::STORAGE.get() {
                                    if let Ok(json) = serde_json::to_vec(&*s) {
                                        let _ = storage.save_servers_json(&json);
                                    }
                                }
                            }
                        },
                        svg { class: "w-3 h-3", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                    }
                }

                for (_i, channel) in channels_list.into_iter().enumerate() {
                    div {
                        class: format!("flex items-center px-2 py-1.5 mx-1 rounded cursor-pointer mb-[2px] {}", 
                            if active_channel() == channel { "bg-[#3F4147] text-[#F2F3F5]" } else { "hover:bg-[#35373C] text-[#949BA4] hover:text-[#DBDEE1]" }
                        ),
                        onclick: {
                            let c_name = channel.clone();
                            move |_| {
                                active_channel.set(c_name.clone());
                            }
                        },
                        oncontextmenu: {
                            let c_name = channel.clone();
                            move |evt| {
                                evt.prevent_default();
                                evt.stop_propagation();
                                let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                                let coords = evt.page_coordinates();
                                state.x.set(coords.x);
                                state.y.set(coords.y);
                                state.menu_type.set(crate::ui::components::context_menu::MenuType::Channel { name: c_name.clone() });
                            }
                        },
                        span { class: "text-[#80848E] text-xl mr-1.5 select-none", "#" }
                        span { class: "font-medium truncate", "{channel}" }
                    }
                }
            }

            // Perfil de Usuario (Abajo)
            div { class: "h-[52px] bg-[#232428] flex items-center px-2 gap-2 flex-shrink-0",
                {
                    let p = profile.read();
                    if let Some(ref avatar) = p.avatar {
                        rsx! {
                            img {
                                src: "{avatar_to_data_url(avatar)}",
                                class: "w-8 h-8 rounded-full object-cover flex-shrink-0 cursor-pointer hover:opacity-80 transition-opacity",
                                onclick: move |_| on_open_settings.call(())
                            }
                        }
                    } else {
                        rsx! {
                            div { 
                                class: "w-8 h-8 rounded-full bg-[#5865F2] flex items-center justify-center flex-shrink-0 cursor-pointer hover:opacity-80 transition-opacity",
                                onclick: move |_| on_open_settings.call(()),
                                span { class: "text-white font-bold text-xs", "{avatar_letter}" }
                            }
                        }
                    }
                }
                div { class: "flex flex-col min-w-0 flex-1 py-1 cursor-pointer",
                    div { class: "text-sm font-bold text-[#F2F3F5] truncate leading-tight", "{display_text}" }
                    div { class: "text-xs text-[#949BA4] truncate leading-tight", "En línea" }
                }
                div { class: "flex items-center gap-1",
                    // Botones de micrófono/auriculares (DaisyUI btn-ghost)
                    button {
                        class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
                        onclick: move |_| { tracing::info!("ChannelList: Mic toggled"); },
                        aria_label: "Activar o desactivar micrófono",
                        title: "Activar o desactivar micrófono",
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" }
                        }
                    }
                    button {
                        class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
                        onclick: move |_| on_open_settings.call(()),
                        aria_label: "Ajustes de usuario",
                        title: "Ajustes de usuario",
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" }
                        }
                    }
                }
            }
        }
    }
}
