use dioxus::prelude::*;
use crate::ui::screens::main_layout::ModalState;

#[derive(Clone, PartialEq)]
pub enum MenuType {
    None,
    Server { name: String },
    ServerHeader { server_id: String },
    Channel { name: String },
    ChannelArea { server_id: String, name: String },
    Message { id: String },
    User { name: String },
}

#[derive(Clone, Copy)]
pub struct ContextMenuState {
    pub menu_type: Signal<MenuType>,
    pub x: Signal<f64>,
    pub y: Signal<f64>,
}

impl Default for ContextMenuState {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextMenuState {
    pub fn new() -> Self {
        Self {
            menu_type: Signal::new(MenuType::None),
            x: Signal::new(0.0),
            y: Signal::new(0.0),
        }
    }

    pub fn close(&mut self) {
        self.menu_type.set(MenuType::None);
    }
}

#[component]
pub fn ContextMenuRoot() -> Element {
    let mut state = use_context::<ContextMenuState>();
    let mut modal_state = use_context::<Signal<crate::ui::screens::main_layout::ModalState>>();

    let menu = (state.menu_type)();

    if menu == MenuType::None {
        return rsx! { div {} };
    }

    let x = (state.x)();
    let y = (state.y)();

    // Prevent menu from going off-screen (basic approximation)
    let safe_x = if x > 1000.0 { x - 200.0 } else { x };
    let safe_y = if y > 800.0 { y - 250.0 } else { y };

    rsx! {
        // Invisible backdrop to catch clicks and close the menu
        div {
            class: "fixed inset-0 z-[100]",
            onclick: move |evt| {
                evt.stop_propagation();
                state.close();
            },
            oncontextmenu: move |evt| {
                evt.prevent_default();
                state.close();
            },

            // The actual menu
            div {
                class: "absolute bg-[#111214] w-[220px] rounded shadow-[0_8px_16px_rgba(0,0,0,0.24)] border border-[#1E1F22] py-1.5 flex flex-col z-[101] animate-fade-in",
                style: "left: {safe_x}px; top: {safe_y}px;",
                onclick: move |evt| evt.stop_propagation(),
                oncontextmenu: move |evt| evt.prevent_default(),

                match menu {
                    MenuType::Server { name } => rsx! {
                        div { class: "px-2 py-1.5 mx-2 text-[#DBDEE1] text-xs font-bold uppercase truncate border-b border-[#2B2D31] mb-1", "{name}" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Marcar como leído" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                            span { "Invitar gente" }
                            span { class: "text-xs opacity-70", "👤+" }
                        }
                        div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#F23F43] text-[#F23F43] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors", "Abandonar servidor" }
                    },
                    MenuType::ChannelArea { server_id, name: _ } => {
                        rsx! {
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; let s_id = server_id.clone(); move |_| { modal_state.set(ModalState::CreateChannel(s_id.clone())); s.close(); } },
                                span { "Crear canal" }
                                span { class: "text-xs opacity-70", "➕" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Crear categoría"); s.close(); } },
                                span { "Crear categoría" }
                                span { class: "text-xs opacity-70", "📁" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Crear evento"); s.close(); } },
                                span { "Crear evento" }
                                span { class: "text-xs opacity-70", "📅" }
                            }
                            div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Mostrar canales silenciados"); s.close(); } },
                                span { "Mostrar canales silenciados" }
                                div { class: "w-4 h-4 border border-[#80848E] rounded flex items-center justify-center bg-transparent" }
                            }
                        }
                    }
                    MenuType::ServerHeader { server_id } => {
                        let s_id_for_invite = server_id.clone();
                        rsx! {
                            div { class: "px-2 py-1.5 mx-2 text-[#5865F2] hover:bg-[#5865F2] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: move |_| {
                                    modal_state.set(ModalState::InvitePeople(s_id_for_invite.clone()));
                                    state.close();
                                },
                                span { "Invitar gente" }
                                span { class: "text-xs opacity-80", "👤+" }
                            }
                            div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Ajustes del servidor"); s.close(); } },
                                span { "Ajustes del servidor" }
                                span { class: "text-xs opacity-70", "⚙️" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Gestión de roles"); s.close(); } },
                                span { "Gestión de roles" }
                                span { class: "text-xs opacity-70", "🛡️" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; let s_id = server_id.clone(); move |_| { modal_state.set(ModalState::CreateChannel(s_id.clone())); s.close(); } },
                                span { "Crear canal" }
                                span { class: "text-xs opacity-70", "➕" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Crear categoría"); s.close(); } },
                                span { "Crear categoría" }
                                span { class: "text-xs opacity-70", "📁" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Crear evento"); s.close(); } },
                                span { "Crear evento" }
                                span { class: "text-xs opacity-70", "📅" }
                            }
                            div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Notificaciones"); s.close(); } },
                                span { "Notificaciones" }
                                span { class: "text-xs opacity-70", "🔔" }
                            }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; move |_| { tracing::info!("Ajustes de privacidad"); s.close(); } },
                                span { "Ajustes de privacidad" }
                                span { class: "text-xs opacity-70", "🔒" }
                            }
                            div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                            div { class: "px-2 py-1.5 mx-2 hover:bg-[#F23F43] text-[#F23F43] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors flex justify-between items-center",
                                onclick: { let mut s = state; let sid = server_id.clone(); move |_| { tracing::info!("Abandonar servidor {}", sid); s.close(); } },
                                span { "Abandonar servidor" }
                                span { class: "text-xs opacity-70", "🚪" }
                            }
                        }
                    },
                    MenuType::Channel { name } => rsx! {
                        div { class: "px-2 py-1.5 mx-2 text-[#DBDEE1] text-xs font-bold uppercase truncate border-b border-[#2B2D31] mb-1", "#{name}" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Marcar como leído" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Editar canal" }
                        div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#F23F43] text-[#F23F43] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors", "Eliminar canal" }
                    },
                    MenuType::User { name } => rsx! {
                        div { class: "px-2 py-1.5 mx-2 text-[#DBDEE1] text-xs font-bold uppercase truncate border-b border-[#2B2D31] mb-1", "{name}" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Perfil" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Mensaje" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Llamar" }
                        div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#F23F43] text-[#F23F43] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors", "Bloquear" }
                    },
                    MenuType::Message { id: _ } => rsx! {
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Responder" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Editar" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#5865F2] hover:text-white text-[#DBDEE1] text-sm font-medium rounded cursor-pointer transition-colors", "Fijar mensaje" }
                        div { class: "w-full h-[1px] bg-[#2B2D31] my-1" }
                        div { class: "px-2 py-1.5 mx-2 hover:bg-[#F23F43] text-[#F23F43] hover:text-white text-sm font-medium rounded cursor-pointer transition-colors", "Eliminar mensaje" }
                    },
                    MenuType::None => rsx! { div {} }
                }
            }
        }
    }
}
