use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum MenuType {
    None,
    Server { name: String },
    Channel { name: String },
    Message { id: String },
    User { name: String },
}

#[derive(Clone, Copy)]
pub struct ContextMenuState {
    pub menu_type: Signal<MenuType>,
    pub x: Signal<f64>,
    pub y: Signal<f64>,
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
