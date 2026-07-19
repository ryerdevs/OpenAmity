use crate::app::AppState;
use crate::ui::components::channel_list::ChannelList;
use crate::ui::components::chat_area::ChatArea;
use crate::ui::components::context_menu::{ContextMenuRoot, ContextMenuState};
use crate::ui::components::dm_sidebar::DmSidebar;
use crate::ui::components::friends_area::FriendsArea;
use crate::ui::components::modals::{CreateServerModal, UserSettingsModal, InviteModal};
use crate::ui::components::server_rail::ServerRail;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum ModalState {
    None,
    CreateServer,
    JoinServer,
    UserSettings,
    InvitePeople(String),
    CreateChannel(String),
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
    
    // Provide a state for active channel
    let active_channel = use_signal(|| "general".to_string());
    use_context_provider(|| active_channel);

    // Provide the Context Menu State to all children
    use_context_provider(ContextMenuState::new);
    
    // Provide ModalState so deeply nested components can open modals
    use_context_provider(|| modal);
    
    // Provide a state for the servers list, starts empty for new accounts
    // (This context is actually already provided in App, so we don't need to provide it again here)
    // Wait, if it's provided in App, providing it again here shadows it!
    // Let's remove both servers and channels context providers from MainApp so it inherits App's.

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
                MainView::Server(server_id) => rsx! {
                    ChannelList {
                        active_server: server_id.clone(),
                        on_open_settings: move |_| modal.set(ModalState::UserSettings)
                    }
                    ChatArea {
                        active_server: server_id
                    }
                }
            }

            // Render Modals over the UI
            match modal() {
                ModalState::CreateServer => rsx! { CreateServerModal { on_close: close_modal } },
                ModalState::JoinServer => rsx! { crate::ui::components::modals::JoinServerModal { on_close: close_modal } },
                ModalState::UserSettings => rsx! { UserSettingsModal { on_close: close_modal } },
                ModalState::InvitePeople(server_id) => rsx! { InviteModal { server_id, on_close: close_modal } },
                ModalState::CreateChannel(server_id) => rsx! { crate::ui::components::modals::CreateChannelModal { server_id, on_close: close_modal } },
                ModalState::None => rsx! { div {} },
            }

            // Global Context Menu
            ContextMenuRoot {}
        }
    }
}
