use dioxus::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Attachment {
    pub file_name: String,
    pub file_size: u64,
    pub blob_hash: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub id: String,
    pub server_id: String,
    pub channel_name: String,
    pub author: String,
    pub content: String,
    pub timestamp: String,
    pub is_bot: bool,
    pub attachment: Option<Attachment>,
}

#[component]
pub fn ChatArea(active_server: String) -> Element {
    let mut show_members = use_signal(|| true);
    let mut show_emojis = use_signal(|| false);
    // Ensure the parent provides the Signal<Vec<Message>> in its context
    let messages = use_context::<Signal<Vec<Message>>>();
    let active_channel = use_context::<Signal<String>>();
    let profile = use_context::<Signal<crate::storage::db::Profile>>();
    let mut current_input = use_signal(String::new);

    let server_id_clone = active_server.clone();
    let channel_clone = active_channel().clone();
    let server_id_file = active_server.clone();
    let channel_file = active_channel().clone();
    let mut send_msg = move |_| {
        let text = current_input().trim().to_string();
        if !text.is_empty() {
            if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                let _ = bridge
                    .tx
                    .try_send(crate::network::NetworkMessage::SendMessage {
                        server_id: server_id_clone.clone(),
                        channel_name: channel_clone.clone(),
                        content: text.clone(),
                    });
            }
            // No local echo — the iroh-docs InsertLocal event delivers the
            // message back instantly via the doc listener / drain coroutine.
            current_input.set(String::new());
        }
    };

    rsx! {
        div {
            class: "flex-1 h-screen flex flex-col bg-[#313338] min-w-0 font-sans",

            // Header del Canal
            div { class: "h-12 flex items-center px-4 border-b border-[#1E1F22] shadow-sm z-10 flex-shrink-0 bg-[#313338]",
                span { class: "text-[#949BA4] text-2xl mr-2 select-none font-light", "#" }
                h3 { class: "font-semibold text-base text-[#F2F3F5]", "{active_channel}" }

                div { class: "ml-auto flex items-center gap-4 text-[#B5BAC1]",
                    // Members Toggle Button
                    button {
                        class: format!("focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2] rounded cursor-pointer transition-colors {}", if show_members() { "text-[#F2F3F5]" } else { "hover:text-[#DBDEE1]" }),
                        onclick: move |_| show_members.set(!show_members()),
                        aria_label: "Alternar lista de miembros",
                        aria_expanded: "{show_members()}",
                        svg {
                            class: "w-6 h-6",
                            fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z" }
                        }
                    }
                    div { class: "relative",
                        input {
                            type: "text",
                            class: "input input-sm border-none bg-[#1E1F22] text-[#F2F3F5] placeholder-[#949BA4] focus:ring-1 focus:ring-[#5865F2] w-36 focus:w-60 transition-all rounded",
                            placeholder: "Buscar",
                            aria_label: "Buscar en el canal",
                            oninput: move |evt| {
                                tracing::info!("ChatArea: Search query - {}", evt.value());
                            }
                        }
                    }
                }
            }

            // Main Content Area (Messages + Sidebar)
            div { class: "flex-1 flex overflow-hidden",

                // Chat Messages & Input
                div { class: "flex-1 flex flex-col min-w-0 bg-[#313338]",
                    // Área de Mensajes
                    div { class: "flex-1 overflow-y-auto flex flex-col-reverse p-4 custom-scrollbar",
                        // Iterate over global messages context
                        {messages.read().clone().into_iter().rev().filter(|m| m.server_id == active_server && m.channel_name == active_channel()).map(|msg| {
                            let msg_id = msg.id.clone();
                            // Format the author for display: own messages show "Tú",
                            // long hex ids (52-char iroh AuthorId) are truncated to 8 chars.
                            let author_display: String = {
                                let is_own = crate::app::LOCAL_AUTHOR_ID
                                    .get()
                                    .map(|id| id == &msg.author)
                                    .unwrap_or(false);
                                if is_own {
                                    let p = profile.read();
                                    if p.display_name.is_empty() {
                                        "Tú".to_string()
                                    } else {
                                        p.display_name.clone()
                                    }
                                } else if msg.author.len() > 20 {
                                    format!("{}…", &msg.author[..8])
                                } else {
                                    msg.author.clone()
                                }
                            };
                            let is_own = crate::app::LOCAL_AUTHOR_ID
                                .get()
                                .map(|id| id == &msg.author)
                                .unwrap_or(false);
                            
                            let avatar_letter = author_display.chars().next().unwrap_or('?');
                            rsx! {
                                div {
                                    key: "{msg.id}",
                                    class: "mt-4 hover:bg-[#2B2D31] p-2 rounded-md -mx-2 flex gap-4 group transition-colors",
                                    oncontextmenu: move |evt| {
                                        evt.prevent_default();
                                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                                        let coords = evt.page_coordinates();
                                        state.x.set(coords.x);
                                        state.y.set(coords.y);
                                        state.menu_type.set(crate::ui::components::context_menu::MenuType::Message { id: msg_id.clone() });
                                    },
                                    div { class: "flex-shrink-0 cursor-pointer mt-0.5",
                                        {
                                            let p = profile.read();
                                            if is_own && p.avatar.is_some() {
                                                rsx! {
                                                    img {
                                                        src: "{crate::ui::avatar::avatar_to_data_url(p.avatar.as_ref().unwrap())}",
                                                        class: "w-10 h-10 rounded-full object-cover"
                                                    }
                                                }
                                            } else {
                                                rsx! {
                                                    div { class: "avatar placeholder",
                                                        div { class: format!("bg-{} text-{} rounded-full w-10 h-10 font-bold", if msg.is_bot { "primary" } else { "neutral" }, if msg.is_bot { "primary-content" } else { "neutral-content" }),
                                                            "{avatar_letter}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "flex flex-col min-w-0 flex-1",
                                        div { class: "flex items-baseline gap-2",
                                            span { class: "font-medium hover:underline cursor-pointer text-[#F2F3F5]", "{author_display}" }
                                            if msg.is_bot {
                                                span { class: "bg-[#5865F2] text-white rounded px-1 text-[10px] font-bold uppercase tracking-wider", "BOT" }
                                            }
                                            span { class: "text-xs text-[#949BA4]", "{msg.timestamp}" }
                                        }
                                        div { class: "text-[#DBDEE1] leading-relaxed break-words", "{msg.content}" }
                                        if let Some(ref attachment) = msg.attachment {
                                            div {
                                                class: "mt-2 bg-[#2B2D31] border border-[#1E1F22] rounded-lg p-3 flex items-center gap-3 max-w-sm",
                                                div { class: "flex-1 min-w-0",
                                                    div { class: "font-medium text-sm truncate text-[#F2F3F5]", "{attachment.file_name}" }
                                                    div { class: "text-xs text-[#949BA4]",
                                                        if attachment.file_size > 0 {
                                                            "{attachment.file_size} bytes"
                                                        }
                                                    }
                                                }
                                                button {
                                                    class: "px-3 py-1.5 rounded bg-[#4E5058] hover:bg-[#6D6F78] text-[#F2F3F5] text-xs font-medium transition-colors",
                                                    onclick: {
                                                        let b_hash = attachment.blob_hash.clone();
                                                        let f_name = attachment.file_name.clone();
                                                        move |_| {
                                                            if let Some(path) = rfd::FileDialog::new().set_file_name(&f_name).save_file() {
                                                                if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                                                                    let _ = bridge.tx.try_send(
                                                                        crate::network::NetworkMessage::ExportBlob {
                                                                            blob_hash: b_hash.clone(),
                                                                            destination_path: path.to_string_lossy().to_string(),
                                                                        },
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    },
                                                    "Descargar"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        })}

                        div { class: "mt-auto mb-4",
                            div { class: "w-16 h-16 rounded-full bg-[#4E5058] flex items-center justify-center mb-4",
                                span { class: "text-3xl font-bold text-[#F2F3F5]", "#" }
                            }
                            h1 { class: "text-3xl font-bold mb-2 text-[#F2F3F5]", "¡Te damos la bienvenida a #{active_channel}!" }
                            p { class: "text-[#949BA4]", "Este es el inicio del canal #{active_channel}." }
                        }
                    }

                    // Caja de Input
                    div { class: "px-4 pb-6 pt-2 flex-shrink-0",
                        div { class: "bg-[#2B2D31] rounded-2xl flex items-center p-1.5 pr-3 focus-within:ring-1 focus-within:ring-[#5865F2] transition-shadow",
                            button {
                                class: "w-8 h-8 rounded-full bg-[#1E1F22] hover:bg-[#35373C] text-[#B5BAC1] hover:text-[#F2F3F5] mx-2 flex-shrink-0 flex items-center justify-center font-medium transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2]",
                                aria_label: "Añadir más opciones",
                                "+"
                            }
                            textarea {
                                class: "flex-1 bg-transparent text-[#F2F3F5] placeholder-[#949BA4] px-2 py-2 text-sm outline-none border-none resize-none max-h-[50vh] overflow-hidden leading-relaxed",
                                style: "background-color: transparent !important; box-shadow: none !important; outline: none !important; border: none !important;",
                                rows: "1",
                                placeholder: "Enviar mensaje a #{active_channel}",
                                value: "{current_input}",
                                oninput: move |evt| current_input.set(evt.value().clone()),
                                onkeydown: move |evt| {
                                    if evt.key() == Key::Enter && !evt.modifiers().shift() {
                                        evt.prevent_default();
                                        send_msg(());
                                    }
                                }
                            }
                            div { class: "flex items-center gap-3 ml-2 text-[#B5BAC1]",
                                button {
                                    class: "cursor-pointer hover:text-[#F2F3F5] transition-transform hover:scale-110 focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2] rounded",
                                    title: "Adjuntar archivo",
                                    aria_label: "Adjuntar archivo",
                                    onclick: move |_| {
                                        if let Some(path) = rfd::FileDialog::new().pick_file() {
                                            let file_name = path
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| "unknown".to_string());
                                            if let Ok(file_bytes) = std::fs::read(&path) {
                                                let _file_size = file_bytes.len() as u64;
                                                if let Some(bridge) = crate::app::UI_BRIDGE.get() {
                                                    let _ = bridge.tx.try_send(
                                                        crate::network::NetworkMessage::SendBlob {
                                                            server_id: server_id_file.clone(),
                                                            channel_name: channel_file.clone(),
                                                            file_name: file_name.clone(),
                                                            file_bytes,
                                                        },
                                                    );
                                                }
                                                // No local echo — the iroh-docs InsertLocal event
                                                // delivers the blob message back via the doc listener.
                                            }
                                        }
                                    },
                                    svg {
                                        class: "w-5 h-5",
                                        fill: "none",
                                        stroke: "currentColor",
                                        view_box: "0 0 24 24",
                                        path {
                                            stroke_linecap: "round",
                                            stroke_linejoin: "round",
                                            stroke_width: "2",
                                            d: "M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13"
                                        }
                                    }
                                }
                                button {
                                    class: "cursor-pointer hover:text-[#F2F3F5] transition-transform hover:scale-110 text-lg focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2] rounded",
                                    aria_label: "Enviar un regalo",
                                    onclick: move |_| { tracing::info!("ChatArea: Gift clicked"); },
                                    "🎁"
                                }
                                div { class: "relative",
                                    button {
                                        class: "cursor-pointer hover:text-[#F2F3F5] transition-transform hover:scale-110 text-lg focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2] rounded",
                                        aria_label: "Selector de emojis",
                                        aria_expanded: "{show_emojis()}",
                                        onclick: move |_| { show_emojis.set(!show_emojis()); },
                                        "😊"
                                    }
                                    if show_emojis() {
                                        div {
                                            class: "absolute bottom-full right-0 mb-4 bg-[#2B2D31] border border-[#1E1F22] rounded-lg shadow-xl p-3 w-64 z-50 animate-scale-up",
                                            div { class: "grid grid-cols-6 gap-2 text-xl",
                                                for emoji in ["😀","😂","😅","😍","🥰","😎","🤔","🙄","😴","😷","🤯","🥳","❤️","🔥","👍","👏","🙌","✨"].iter() {
                                                    button {
                                                        class: "cursor-pointer hover:bg-[#35373C] hover:scale-125 transition-transform rounded flex items-center justify-center p-1 focus:outline-none focus-visible:ring-2 focus-visible:ring-[#5865F2]",
                                                        aria_label: "Emoji {emoji}",
                                                        onclick: {
                                                            let e = emoji.to_string();
                                                            move |_| {
                                                                current_input.set(format!("{}{}", current_input(), e));
                                                                show_emojis.set(false);
                                                            }
                                                        },
                                                        "{emoji}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Member List (Right Sidebar)
                if show_members() {
                    div { class: "w-[240px] bg-[#2B2D31] flex flex-col flex-shrink-0 animate-fade-in custom-scrollbar overflow-y-auto",
                        div { class: "p-4",
                            h3 { class: "text-[11px] font-bold text-[#949BA4] uppercase tracking-wider mb-2", "Conectados — 2" }

                            // Member 1
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-[#35373C] rounded cursor-pointer group mb-1",
                                div { class: "relative",
                                    div { class: "bg-[#5865F2] text-white rounded-full w-8 h-8 flex items-center justify-center font-bold text-sm", "A" }
                                    div { class: "absolute bottom-0 right-0 w-3 h-3 bg-[#23A559] border-2 border-[#2B2D31] rounded-full" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "font-medium text-sm text-[#F2F3F5] truncate", "Alice" }
                                    span { class: "text-[10px] text-[#949BA4] truncate", "Jugando a Rust" }
                                }
                            }

                            // Member 2
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-[#35373C] rounded cursor-pointer group mb-4",
                                div { class: "relative",
                                    div { class: "bg-[#E3A014] text-white rounded-full w-8 h-8 flex items-center justify-center font-bold text-sm", "B" }
                                    div { class: "absolute bottom-0 right-0 w-3 h-3 bg-[#F0B232] border-2 border-[#2B2D31] rounded-full" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "font-medium text-sm text-[#F2F3F5] truncate", "Bob" }
                                    span { class: "text-[10px] text-[#949BA4] truncate", "Ausente" }
                                }
                            }

                            h3 { class: "text-[11px] font-bold text-[#949BA4] uppercase tracking-wider mb-2 mt-4", "Desconectados — 1" }

                            // Member 3 (Offline)
                            div {
                                class: "flex items-center gap-3 p-2 hover:bg-[#35373C] rounded cursor-pointer group opacity-50",
                                div { class: "relative",
                                    div { class: "bg-[#80848E] text-white rounded-full w-8 h-8 flex items-center justify-center font-bold text-sm", "C" }
                                    div { class: "absolute bottom-0 right-0 w-3 h-3 bg-[#80848E] border-2 border-[#2B2D31] rounded-full" }
                                }
                                div { class: "flex flex-col min-w-0",
                                    span { class: "font-medium text-sm text-[#949BA4] truncate", "Charlie" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
