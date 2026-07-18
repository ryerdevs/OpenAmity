use crate::app::AppState;
use crate::ui::components::channel_list::ChannelList;
use crate::ui::components::chat_area::ChatArea;
use crate::ui::components::context_menu::{ContextMenuRoot, ContextMenuState};
use crate::ui::components::dm_sidebar::DmSidebar;
use crate::ui::components::friends_area::FriendsArea;
use crate::ui::components::modals::{CreateServerModal, UserSettingsModal};
use crate::ui::components::server_rail::ServerRail;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
enum ModalState {
    None,
    CreateServer,
    UserSettings,
}

#[derive(Clone, PartialEq)]
enum MainView {
    Home,
    Server(String),
}

#[component]
pub fn MainApp(mut state: Signal<AppState>) -> Element {
    let mut modal = use_signal(|| ModalState::None);
    let mut view = use_signal(|| MainView::Home);

    // Provide the Context Menu State to all children
    use_context_provider(|| ContextMenuState::new());

    let close_modal = move |_| modal.set(ModalState::None);

    rsx! {
        // We use fixed inset-0 to prevent the entire body from scrolling
        div { class: "fixed inset-0 flex w-screen h-screen overflow-hidden bg-[#313338] selection:bg-[#5865F2] selection:text-white font-sans text-base",

            ServerRail {
                on_add_server: move |_| modal.set(ModalState::CreateServer),
                on_navigate_home: move |_| view.set(MainView::Home),
                on_navigate_server: move |server: String| view.set(MainView::Server(server.clone())),
                active_server: match view() {
                    MainView::Home => None,
                    MainView::Server(s) => Some(s),
                }
            }

            match view() {
                MainView::Home => rsx! {
                    DmSidebar {
                        on_open_settings: move |_| modal.set(ModalState::UserSettings)
                    }
                    FriendsArea {}
                },
                MainView::Server(_) => rsx! {
                    ChannelList {
                        on_open_settings: move |_| modal.set(ModalState::UserSettings)
                    }
                    ChatArea {}
                }
            }

            // Render Modals over the UI
            match modal() {
                ModalState::CreateServer => rsx! { CreateServerModal { on_close: close_modal } },
                ModalState::UserSettings => rsx! { UserSettingsModal { on_close: close_modal } },
                ModalState::None => rsx! { div {} },
            }

            // Global Context Menu
            ContextMenuRoot {}
        }
    }
}
