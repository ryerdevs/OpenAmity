use crate::storage::db::Profile;
use crate::ui::avatar::avatar_to_data_url;
use dioxus::prelude::*;

#[component]
pub fn DmSidebar(on_open_settings: EventHandler<()>) -> Element {
    let profile = use_context::<Signal<Profile>>();
    tracing::info!(
        "DmSidebar: profile display_name='{}' avatar_len={}",
        profile.read().display_name,
        profile.read().avatar.as_ref().map(|a| a.len()).unwrap_or(0)
    );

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

            // Search / Top Bar
            div { class: "h-12 flex items-center px-2.5 shadow-[0_1px_2px_rgba(0,0,0,0.2)] z-10",
                button {
                    class: "w-full bg-[#1E1F22] text-[#949BA4] text-xs text-left px-2 py-1.5 rounded outline-none hover:bg-[#35373C] transition-colors",
                    onclick: move |_| {
                        tracing::info!("DmSidebar: Search clicked");
                    },
                    "Buscar o iniciar una conversación"
                }
            }

            // DM List
            div { class: "flex-1 overflow-y-auto px-2 py-2 custom-scrollbar",

                // Amigos Button (Active)
                div { class: "flex items-center px-2 py-2 mx-1 rounded bg-[#35373C] text-[#F2F3F5] cursor-pointer mb-4",
                    svg { class: "w-6 h-6 mr-3 text-[#DBDEE1]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" }
                    }
                    span { class: "font-medium", "Amigos" }
                }

                // Mensajes Directos Header
                div { class: "flex items-center text-[#949BA4] mb-1 px-1 justify-between",
                    span { class: "text-[11px] font-bold uppercase tracking-wider", "Mensajes Directos" }
                    button {
                        class: "text-lg mr-1 cursor-pointer hover:text-[#F2F3F5] transition-colors",
                        aria_label: "Nuevo mensaje directo",
                        title: "Nuevo mensaje directo",
                        onclick: move |_| {
                            tracing::info!("DmSidebar: New DM clicked");
                        },
                        "+"
                    }
                }

                // DM 1
                div {
                    class: "flex items-center px-2 py-1.5 mx-1 rounded hover:bg-[#35373C] text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-0.5 group",
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::User { name: "Alice".to_string() });
                    },
                    div { class: "relative mr-3",
                        div { class: "w-8 h-8 rounded-full bg-[#5865F2] flex items-center justify-center text-white font-bold text-xs", "A" }
                        div { class: "absolute -bottom-0.5 -right-0.5 w-3.5 h-3.5 bg-[#2B2D31] group-hover:bg-[#35373C] rounded-full flex items-center justify-center transition-colors",
                            div { class: "w-2.5 h-2.5 bg-[#23A55A] rounded-full" }
                        }
                    }
                    div { class: "flex flex-col min-w-0 flex-1",
                        span { class: "font-medium truncate", "Alice" }
                    }
                }

                // DM 2
                div {
                    class: "flex items-center px-2 py-1.5 mx-1 rounded hover:bg-[#35373C] text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-0.5 group",
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::User { name: "Bob".to_string() });
                    },
                    div { class: "relative mr-3",
                        div { class: "w-8 h-8 rounded-full bg-[#23A55A] flex items-center justify-center text-white font-bold text-xs", "B" }
                        div { class: "absolute -bottom-0.5 -right-0.5 w-3.5 h-3.5 bg-[#2B2D31] group-hover:bg-[#35373C] rounded-full flex items-center justify-center transition-colors",
                            div { class: "w-2.5 h-2.5 bg-[#F0B232] rounded-full" }
                        }
                    }
                    div { class: "flex flex-col min-w-0 flex-1",
                        span { class: "font-medium truncate", "Bob" }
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
                div {
                    class: "flex flex-col min-w-0 flex-1 py-1 cursor-pointer",
                    onclick: move |_| on_open_settings.call(()),
                    div { class: "text-sm font-bold text-[#F2F3F5] truncate leading-tight", "{display_text}" }
                    div { class: "text-[11px] text-[#949BA4] truncate leading-tight", "En línea" }
                }
                div { class: "flex items-center gap-1",
                    button {
                        class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
                        aria_label: "Silenciar micrófono",
                        title: "Silenciar micrófono",
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" }
                        }
                    }
                    button {
                        class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
                        aria_label: "Ajustes de usuario",
                        title: "Ajustes de usuario",
                        onclick: move |_| on_open_settings.call(()),
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" }
                        }
                    }
                }
            }
        }
    }
}
