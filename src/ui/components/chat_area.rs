use dioxus::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub id: String,
    pub author: String,
    pub content: String,
    pub timestamp: String,
    pub is_bot: bool,
}

#[component]
pub fn ChatArea() -> Element {
    let mut show_members = use_signal(|| true);
    // Ensure the parent provides the Signal<Vec<Message>> in its context
    let mut messages = consume_context::<Signal<Vec<Message>>>();
    let mut current_input = use_signal(|| String::new());

    let mut send_msg = move |_| {
        let text = current_input().trim().to_string();
        if !text.is_empty() {
            if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                let _ = bridge
                    .tx
                    .try_send(crate::network::NetworkMessage::SendMessage {
                        channel_id: "general".to_string(),
                        content: text.clone(),
                    });
            }
            let next_id = format!("msg_{}", messages().len());
            messages.write().push(Message {
                id: next_id,
                author: "Tú".to_string(),
                content: text,
                timestamp: "Ahora".to_string(),
                is_bot: false,
            });
            current_input.set(String::new());
        }
    };

    rsx! {
        div {
            class: "flex-1 h-screen flex flex-col bg-base-100 min-w-0 font-sans",

            // Header del Canal
            div { class: "h-12 flex items-center px-4 border-b border-base-300 shadow-sm z-10 flex-shrink-0 bg-base-100",
                span { class: "text-base-content/50 text-2xl mr-2 select-none", "#" }
                h3 { class: "font-bold text-base", "general" }

                div { class: "ml-auto flex items-center gap-4 text-base-content/70",
                    // Members Toggle Button
                    svg {
                        class: format!("w-6 h-6 cursor-pointer transition-colors {}", if show_members() { "text-base-content" } else { "hover:text-base-content/90" }),
                        fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        onclick: move |_| show_members.set(!show_members()),
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z" }
                    }
                    div { class: "relative",
                        input {
                            type: "text",
                            class: "input input-sm input-bordered bg-base-200 w-36 focus:w-60 transition-all",
                            placeholder: "Buscar"
                        }
                    }
                }
            }

            // Main Content Area (Messages + Sidebar)
            div { class: "flex-1 flex overflow-hidden",

                // Chat Messages & Input
                div { class: "flex-1 flex flex-col min-w-0 bg-base-100",
                    // Área de Mensajes
                    div { class: "flex-1 overflow-y-auto flex flex-col-reverse p-4 custom-scrollbar",
                        // Iterate over global messages context
                        {messages.read().clone().into_iter().rev().map(|msg| {
                            let msg_id = msg.id.clone();
                            rsx! {
                                div {
                                    key: "{msg.id}",
                                    class: "mt-4 hover:bg-base-200/50 p-2 rounded -mx-2 flex gap-4 group",
                                    oncontextmenu: move |evt| {
                                        evt.prevent_default();
                                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                                        let coords = evt.page_coordinates();
                                        state.x.set(coords.x);
                                        state.y.set(coords.y);
                                        state.menu_type.set(crate::ui::components::context_menu::MenuType::Message { id: msg_id.clone() });
                                    },
                                    div { class: "avatar placeholder flex-shrink-0 cursor-pointer mt-0.5 shadow-sm hover:scale-105 transition-transform",
                                        div { class: format!("bg-{} text-{} rounded-full w-10 h-10 font-bold", if msg.is_bot { "primary" } else { "neutral" }, if msg.is_bot { "primary-content" } else { "neutral-content" }),
                                            "{msg.author.chars().next().unwrap_or('?')}"
                                        }
                                    }
                                    div { class: "flex flex-col min-w-0 flex-1",
                                        div { class: "flex items-baseline gap-2",
                                            span { class: "font-medium hover:underline cursor-pointer", "{msg.author}" }
                                            if msg.is_bot {
                                                span { class: "badge badge-primary badge-sm font-bold uppercase tracking-wider text-[10px]", "BOT" }
                                            }
                                            span { class: "text-xs text-base-content/60", "{msg.timestamp}" }
                                        }
                                        div { class: "text-base-content/90 leading-relaxed break-words", "{msg.content}" }
                                    }
                                }
                            }
                        })}

                        div { class: "mt-auto mb-4",
                            div { class: "w-16 h-16 rounded-full bg-base-300 flex items-center justify-center mb-4",
                                span { class: "text-3xl font-bold", "#" }
                            }
                            h1 { class: "text-3xl font-bold mb-2", "¡Te damos la bienvenida a #general!" }
                            p { class: "text-base-content/70", "Este es el inicio del canal #general." }
                        }
                    }

                    // Caja de Input
                    div { class: "px-4 pb-6 pt-2 flex-shrink-0",
                        div { class: "bg-base-200 rounded-lg flex items-start px-4 py-2.5 shadow-inner",
                            button { class: "btn btn-circle btn-xs btn-neutral mr-4 mt-1.5 flex-shrink-0",
                                "+"
                            }
                            textarea {
                                class: "flex-1 bg-transparent text-base-content placeholder-base-content/50 outline-none resize-none max-h-[50vh] overflow-hidden leading-relaxed",
                                rows: "1",
                                placeholder: "Enviar mensaje a #general",
                                value: "{current_input}",
                                oninput: move |evt| current_input.set(evt.value().clone()),
                                onkeydown: move |evt| {
                                    if evt.key() == Key::Enter && !evt.modifiers().shift() {
                                        evt.prevent_default();
                                        send_msg(());
                                    }
                                }
                            }
                            div { class: "flex items-center gap-3 ml-4 mt-1 text-base-content/60",
                                span { class: "cursor-pointer hover:text-base-content transition-transform hover:scale-110", "🎁" }
                                span { class: "cursor-pointer hover:text-base-content transition-transform hover:scale-110", "😊" }
                            }
                        }
                    }
                }

                // Member List (Right Sidebar)
                if show_members() {
                    div { class: "w-[240px] bg-base-200 flex flex-col flex-shrink-0 animate-fade-in custom-scrollbar overflow-y-auto border-l border-base-300",
                        div { class: "p-4",
                            h3 { class: "text-[11px] font-bold text-base-content/60 uppercase tracking-wider mb-2", "Conectados — 2" }

                            // Member 1
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-base-300 rounded cursor-pointer group mb-1",
                                div { class: "avatar placeholder indicator",
                                    span { class: "indicator-item indicator-bottom indicator-end badge badge-success badge-xs" }
                                    div { class: "bg-primary text-primary-content rounded-full w-8 h-8 shadow-sm", "A" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "font-medium text-sm truncate", "Alice" }
                                    span { class: "text-base-content/60 text-xs truncate", "Jugando Rust" }
                                }
                            }

                            // Member 2
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-base-300 rounded cursor-pointer group mb-4",
                                div { class: "avatar placeholder indicator",
                                    span { class: "indicator-item indicator-bottom indicator-end badge badge-warning badge-xs" }
                                    div { class: "bg-secondary text-secondary-content rounded-full w-8 h-8 shadow-sm", "B" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "font-medium text-sm truncate", "Bob" }
                                    span { class: "text-base-content/60 text-xs truncate", "Ausente" }
                                }
                            }

                            h3 { class: "text-[11px] font-bold text-base-content/60 uppercase tracking-wider mb-2 mt-4", "Desconectados — 1" }

                            // Member 3 (Offline)
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-base-300 rounded cursor-pointer group opacity-50",
                                div { class: "avatar placeholder",
                                    div { class: "bg-neutral text-neutral-content rounded-full w-8 h-8 shadow-sm", "C" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "text-base-content/70 font-medium text-sm truncate", "Charlie" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
