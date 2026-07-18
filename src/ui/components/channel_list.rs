use dioxus::prelude::*;

#[component]
pub fn ChannelList(on_open_settings: EventHandler<()>) -> Element {
    rsx! {
        div {
            class: "w-[240px] h-screen bg-[#2B2D31] flex flex-col flex-shrink-0",

            // Header del Servidor
            div { class: "h-12 flex items-center px-4 shadow-[0_1px_2px_rgba(0,0,0,0.2)] hover:bg-[#35373C] cursor-pointer transition-colors z-10",
                h2 { class: "text-[#F2F3F5] font-bold truncate", "OpenAmity Community" }
                svg { class: "w-4 h-4 text-[#DBDEE1] ml-auto", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                }
            }

            // Lista de Canales
            div { class: "flex-1 overflow-y-auto px-2 py-4 custom-scrollbar",

                // Categoría Texto
                div { class: "flex items-center text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-1 px-1",
                    svg { class: "w-3 h-3 mr-1", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                    }
                    span { class: "text-[11px] font-bold uppercase tracking-wider", "Canales de Texto" }
                }

                // Canal Activo
                div {
                    class: "flex items-center px-2 py-1.5 mx-1 rounded bg-[#3F4147] text-[#F2F3F5] cursor-pointer mb-[2px]",
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::Channel { name: "general".to_string() });
                    },
                    span { class: "text-[#80848E] text-xl mr-1.5 select-none", "#" }
                    span { class: "font-medium truncate", "general" }
                }

                // Canal Inactivo
                div {
                    class: "flex items-center px-2 py-1.5 mx-1 rounded hover:bg-[#35373C] text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-4",
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::Channel { name: "desarrollo".to_string() });
                    },
                    span { class: "text-[#80848E] text-xl mr-1.5 select-none", "#" }
                    span { class: "font-medium truncate", "desarrollo" }
                }

                // Categoría Voz
                div { class: "flex items-center text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-1 px-1",
                    svg { class: "w-3 h-3 mr-1", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                    }
                    span { class: "text-[11px] font-bold uppercase tracking-wider", "Canales de Voz" }
                }

                // Canal Voz
                div {
                    class: "flex items-center px-2 py-1.5 mx-1 rounded hover:bg-[#35373C] text-[#949BA4] hover:text-[#DBDEE1] cursor-pointer mb-[2px]",
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                        let coords = evt.page_coordinates();
                        state.x.set(coords.x);
                        state.y.set(coords.y);
                        state.menu_type.set(crate::ui::components::context_menu::MenuType::Channel { name: "sala-reuniones".to_string() });
                    },
                    span { class: "text-[#80848E] text-lg mr-1.5 select-none", "🔊" }
                    span { class: "font-medium truncate", "sala-reuniones" }
                }
            }

            // Perfil de Usuario (Abajo)
            div { class: "h-[52px] bg-[#232428] flex items-center px-2 gap-2 flex-shrink-0",
                div { class: "w-8 h-8 rounded-full bg-[#5865F2] flex items-center justify-center flex-shrink-0 cursor-pointer hover:opacity-80 transition-opacity",
                    span { class: "text-white font-bold text-xs", "YO" }
                }
                div { class: "flex flex-col min-w-0 flex-1 py-1 cursor-pointer",
                    div { class: "text-sm font-bold text-[#F2F3F5] truncate leading-tight", "Tú (Usuario)" }
                    div { class: "text-xs text-[#949BA4] truncate leading-tight", "En línea" }
                }
                div { class: "flex items-center gap-1",
                    // Botones de micrófono/auriculares (DaisyUI btn-ghost)
                    button { class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" }
                        }
                    }
                    button {
                        class: "btn btn-ghost btn-sm btn-square min-h-0 h-8 w-8 text-[#B5BAC1] hover:text-[#DBDEE1] hover:bg-[#35373C]",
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
