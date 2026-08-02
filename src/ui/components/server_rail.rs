use dioxus::prelude::*;

#[component]
pub fn ServerRail(
    on_add_server: EventHandler<()>,
    on_navigate_home: EventHandler<()>,
    on_navigate_server: EventHandler<String>,
    active_server: Option<String>,
) -> Element {
    // Lista de servidores desde el contexto global
    let servers = consume_context::<Signal<Vec<crate::app::ServerData>>>();

    rsx! {
        div {
            class: "w-[72px] h-screen bg-[#1E1F22] flex flex-col items-center py-3 gap-2 flex-shrink-0 z-20 overflow-y-auto overflow-x-hidden",

            // Botón de Mensajes Directos (Home)
            button {
                class: "relative group cursor-pointer border-none bg-transparent p-0 outline-none focus-visible:ring-2 focus-visible:ring-white rounded-[24px]",
                aria_label: "Mensajes directos",
                onclick: move |_| on_navigate_home.call(()),
                // Indicador de selección activo
                div { class: format!("absolute -left-3 top-1/2 -translate-y-1/2 w-2 bg-white rounded-r-full transition-all duration-200 {}",
                    if active_server.is_none() { "h-10" } else { "h-0 group-hover:h-5" }
                ) }
                div { class: format!("w-12 h-12 flex items-center justify-center overflow-hidden transition-all duration-200 {}",
                    if active_server.is_none() { "rounded-[16px] bg-[#5865F2]" } else { "rounded-[24px] bg-[#313338] hover:bg-[#5865F2] hover:rounded-[16px]" }
                ),
                    span { class: "text-white font-bold text-xl", "🏠" }
                }
            }

            // Separador
            div { class: "w-8 h-[2px] bg-[#313338] rounded-full my-1" }

            // Lista de Servidores
            for (i, server) in servers().into_iter().enumerate() {
                button {
                    class: "relative group cursor-pointer border-none bg-transparent p-0 outline-none focus-visible:ring-2 focus-visible:ring-white rounded-[24px]",
                    aria_label: format!("Servidor {}", server.name),
                    onclick: move |_| {
                        if let Some(s) = servers().get(i) {
                            on_navigate_server.call(s.id.clone());
                        }
                    },
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        if let Some(s) = servers().get(i) {
                            let mut state = consume_context::<crate::ui::components::context_menu::ContextMenuState>();
                            let coords = evt.page_coordinates();
                            state.x.set(coords.x);
                            state.y.set(coords.y);
                            state.menu_type.set(crate::ui::components::context_menu::MenuType::Server { name: s.id.clone() });
                        }
                    },

                    // Indicador de selección
                    div { class: format!("absolute -left-3 top-1/2 -translate-y-1/2 w-2 bg-white rounded-r-full transition-all duration-200 {}",
                        if active_server.as_ref() == Some(&server.id) { "h-10" } else { "h-0 group-hover:h-5" }
                    ) }

                    div { class: format!("w-12 h-12 flex items-center justify-center overflow-hidden font-medium text-lg transition-all duration-200 {}",
                        if active_server.as_ref() == Some(&server.id) { "rounded-[16px] bg-[#5865F2] text-white" } else { "rounded-[24px] bg-[#313338] hover:bg-[#5865F2] hover:rounded-[16px] text-[#DBDEE1] hover:text-white" }
                    ),
                        "{server.name.chars().next().unwrap_or('?')}"
                    }
                }
            }

            // Botón Agregar Servidor
            button {
                class: "relative group cursor-pointer mt-2 border-none bg-transparent p-0 outline-none focus-visible:ring-2 focus-visible:ring-white rounded-[24px]",
                aria_label: "Añadir servidor",
                onclick: move |_| on_add_server.call(()),
                div { class: "w-12 h-12 rounded-[24px] bg-[#313338] text-[#23A55A] hover:bg-[#23A55A] hover:text-white hover:rounded-[16px] transition-all duration-200 flex items-center justify-center overflow-hidden",
                    svg { class: "w-6 h-6", fill: "none", view_box: "0 0 24 24", stroke: "currentColor", stroke_width: "2",
                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M12 4v16m8-8H4" }
                    }
                }
            }
        }
    }
}
