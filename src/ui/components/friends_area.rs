use dioxus::prelude::*;

#[component]
pub fn FriendsArea() -> Element {
    let mut tab = use_signal(|| "Online");
    let friends = consume_context::<Signal<Vec<crate::app::FriendData>>>();

    rsx! {
        div {
            class: "flex-1 h-screen flex flex-col bg-[#313338] min-w-0",

            // Header
            div { class: "h-12 flex items-center px-4 border-b border-[#1E1F22] shadow-[0_1px_2px_rgba(0,0,0,0.2)] z-10 flex-shrink-0 gap-4",
                div { class: "flex items-center gap-2 text-[#F2F3F5] border-r border-[#3F4147] pr-4",
                    svg { class: "w-6 h-6 text-[#949BA4]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" }
                    }
                    h3 { class: "font-bold text-base", "Amigos" }
                }

                div { class: "flex items-center gap-4 text-sm font-medium text-[#B5BAC1]",
                    button {
                        class: format!("px-2 py-1 rounded transition-colors {}", if tab() == "Online" { "bg-[#404249] text-[#F2F3F5]" } else { "hover:bg-[#35373C] hover:text-[#DBDEE1]" }),
                        onclick: move |_| tab.set("Online"),
                        "En línea"
                    }
                    button {
                        class: format!("px-2 py-1 rounded transition-colors {}", if tab() == "All" { "bg-[#404249] text-[#F2F3F5]" } else { "hover:bg-[#35373C] hover:text-[#DBDEE1]" }),
                        onclick: move |_| tab.set("All"),
                        "Todos"
                    }
                    button {
                        class: format!("px-2 py-1 rounded transition-colors {}", if tab() == "Pending" { "bg-[#404249] text-[#F2F3F5]" } else { "hover:bg-[#35373C] hover:text-[#DBDEE1]" }),
                        onclick: move |_| tab.set("Pending"),
                        "Pendientes"
                    }
                    button {
                        class: format!("px-2 py-1 rounded transition-colors {}", if tab() == "AddFriend" { "text-[#23A55A] bg-transparent" } else { "bg-[#23A55A] hover:bg-[#1A7D44] text-white" }),
                        onclick: move |_| tab.set("AddFriend"),
                        "Añadir amigo"
                    }
                }
            }

            // Content
            div { class: "flex-1 flex overflow-hidden",
                // Left side: List or Add Friend
                div { class: "flex-1 flex flex-col p-6 min-w-0 border-r border-[#3F4147]",
                    if tab() == "AddFriend" {
                        div { class: "flex flex-col gap-4",
                            h2 { class: "text-lg font-bold text-[#F2F3F5]", "Añadir amigo" }
                            p { class: "text-sm text-[#B5BAC1]", "Puedes añadir a un amigo usando su ID pública P2P (OpenAmity ID)." }
                            div { class: "flex items-center gap-3 bg-[#1E1F22] p-2 rounded-lg border border-[#1E1F22] focus-within:border-[#5865F2] transition-colors",
                                input {
                                    type: "text",
                                    class: "flex-1 bg-transparent text-[#DBDEE1] px-2 outline-none",
                                    placeholder: "Ingresa el ID de usuario P2P..."
                                }
                                button {
                                    class: "bg-[#5865F2] hover:bg-[#4752C4] text-white px-4 py-2 rounded text-sm font-medium transition-colors cursor-pointer",
                                    onclick: move |_| {
                                        tracing::info!("FriendsArea: Add friend submitted");
                                    },
                                    "Enviar petición de amistad"
                                }
                            }
                            div { class: "w-full h-[1px] bg-[#3F4147] my-4" }
                            h3 { class: "text-base font-bold text-[#F2F3F5] mb-2", "Otros lugares para hacer amigos" }
                            div { class: "flex items-center justify-between p-4 bg-[#2B2D31] rounded-lg border border-[#1E1F22] cursor-pointer hover:bg-[#35373C] transition-colors",
                                div { class: "flex items-center gap-4",
                                    div { class: "w-10 h-10 bg-[#5865F2] rounded-lg flex items-center justify-center text-white",
                                        svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" }
                                        }
                                    }
                                    span { class: "text-[#F2F3F5] font-medium", "Explorar servidores públicos" }
                                }
                                svg { class: "w-5 h-5 text-[#B5BAC1]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 5l7 7-7 7" }
                                }
                            }
                        }
                    } else {
                        div { class: "relative mb-6",
                            input {
                                type: "text",
                                class: "w-full bg-[#1E1F22] text-[#DBDEE1] px-3 py-2 rounded outline-none focus:ring-1 focus:ring-[#5865F2] transition-all",
                                placeholder: "Buscar"
                            }
                        }

                            h2 { class: "text-xs font-bold text-[#B5BAC1] uppercase tracking-wider mb-4", "Todos los Amigos — {friends.read().len()}" }

                            div { class: "flex-1 overflow-y-auto custom-scrollbar border-t border-[#3F4147]",
                                for friend in friends.read().iter() {
                                    div {
                                        key: "{friend.id}",
                                        class: "flex items-center justify-between p-3 border-b border-[#3F4147] hover:bg-[#35373C] rounded group cursor-pointer transition-colors",
                                        oncontextmenu: {
                                            let username = friend.username.clone();
                                            move |evt| {
                                                evt.prevent_default();
                                                let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                                                let coords = evt.page_coordinates();
                                                state.x.set(coords.x);
                                                state.y.set(coords.y);
                                                state.menu_type.set(crate::ui::components::context_menu::MenuType::User { name: username.clone() });
                                            }
                                        },
                                        div { class: "flex items-center gap-3 min-w-0",
                                            div { class: "relative",
                                                div { class: "w-8 h-8 rounded-full bg-[#5865F2] flex items-center justify-center text-white font-bold text-xs",
                                                    "{friend.username.chars().next().unwrap_or('?')}"
                                                }
                                                div { class: "absolute -bottom-0.5 -right-0.5 w-3.5 h-3.5 bg-[#313338] group-hover:bg-[#35373C] rounded-full flex items-center justify-center transition-colors",
                                                    div { class: format!("w-2.5 h-2.5 rounded-full {}", if friend.status == "Online" { "bg-[#23A55A]" } else { "bg-[#80848E]" }) }
                                                }
                                            }
                                            div { class: "flex flex-col min-w-0",
                                                div { class: "flex items-baseline gap-1.5",
                                                    span { class: "text-[#F2F3F5] font-bold text-base truncate", "{friend.username}" }
                                                    span { class: "text-[#B5BAC1] text-sm hidden group-hover:block", "{friend.id}" }
                                                }
                                                span { class: "text-[#B5BAC1] text-xs truncate", "ID: {friend.id}" }
                                            }
                                        }

                                        // Action Buttons
                                        div { class: "flex items-center gap-2",
                                            button { class: "w-9 h-9 rounded-full bg-[#2B2D31] group-hover:bg-[#1E1F22] text-[#B5BAC1] hover:text-[#DBDEE1] flex items-center justify-center transition-colors shadow-sm",
                                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24", stroke_width: "2",
                                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" }
                                                }
                                            }
                                        }
                                    }
                                }
                                
                                if friends.read().is_empty() {
                                    div { class: "flex flex-col items-center justify-center h-full text-[#949BA4]",
                                        svg { class: "w-16 h-16 mb-4 text-[#3F4147]", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z" }
                                        }
                                        p { class: "text-sm", "Aún no tienes amigos." }
                                    }
                                }
                            }
                    }
                }

                // Right side: Active Now
                div { class: "w-[360px] bg-[#313338] p-4 flex flex-col overflow-y-auto custom-scrollbar flex-shrink-0 hidden xl:flex",
                    h2 { class: "text-xl font-bold text-[#F2F3F5] mb-4", "Actividad Reciente" }

                    div { class: "bg-[#2B2D31] rounded-lg p-4 border border-[#1E1F22]",
                        p { class: "text-[#949BA4] text-sm text-center", "No hay actividad reciente." }
                    }
                }
            }
        }
    }
}
