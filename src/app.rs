use crate::identity::keys::SessionKey;
use crate::network::NetworkMessage;
use crate::storage::db::Storage;
use crate::ui::components::chat_area::Message;
use crate::ui::screens::main_layout::MainApp;
use crate::ui::screens::onboarding::Onboarding;
use crate::ui::screens::profile_setup::ProfileSetup;
use dioxus::prelude::*;
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::mpsc;

#[derive(Clone, PartialEq)]
pub enum AppState {
    Onboarding,
    ProfileSetup,
    MainApp,
}

pub struct UiBridge {
    pub tx: mpsc::Sender<NetworkMessage>,
    pub rx_slot: Arc<Mutex<Option<mpsc::Receiver<NetworkMessage>>>>,
}

pub static UI_BRIDGE: OnceLock<UiBridge> = OnceLock::new();

pub static STORAGE: OnceLock<Arc<Storage>> = OnceLock::new();

pub static SESSION_KEY: OnceLock<SessionKey> = OnceLock::new();

#[component]
pub fn App() -> Element {
    let state = use_signal(|| AppState::Onboarding);
    let messages = use_context_provider(|| Signal::new(Vec::<Message>::new()));

    use_resource(move || {
        let mut messages = messages;
        async move {
            let Some(bridge) = UI_BRIDGE.get() else {
                tracing::error!("UI_BRIDGE not initialized before App launch");
                return;
            };
            let rx = bridge
                .rx_slot
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            let Some(mut rx) = rx else {
                tracing::warn!("ui_rx already taken — drain coroutine not started");
                return;
            };
            while let Some(msg) = rx.recv().await {
                let mut guard = messages.write();
                apply_received_message(&mut guard, &msg);
            }
            tracing::warn!("ui_rx closed — drain coroutine exiting");
        }
    });

    rsx! {
        match state() {
            AppState::Onboarding => rsx! { Onboarding { state } },
            AppState::ProfileSetup => rsx! { ProfileSetup { state } },
            AppState::MainApp => rsx! { MainApp { state } },
        }
    }
}

pub fn apply_received_message(state: &mut Vec<Message>, msg: &NetworkMessage) {
    if let NetworkMessage::MessageReceived {
        author, content, ..
    } = msg
    {
        let next_id = format!("msg_{}", state.len());
        state.push(Message {
            id: next_id,
            author: author.clone(),
            content: content.clone(),
            timestamp: "Recibido".to_string(),
            is_bot: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::NetworkMessage;

    // given a MessageReceived event and an empty state vector,
    // when apply_received_message runs,
    // then exactly one Message is appended with the event's author/content.
    #[test]
    fn apply_received_message_appends_to_state() {
        let mut state: Vec<Message> = Vec::new();
        let msg = NetworkMessage::MessageReceived {
            channel_id: "general".to_string(),
            author: "alice".to_string(),
            content: "hola".to_string(),
        };
        apply_received_message(&mut state, &msg);
        assert_eq!(state.len(), 1);
        assert_eq!(state[0].author, "alice");
        assert_eq!(state[0].content, "hola");
        assert!(!state[0].is_bot);
    }

    // given a non-MessageReceived event,
    // when apply_received_message runs,
    // then the state vector is unchanged.
    #[test]
    fn non_received_messages_are_ignored() {
        let mut state: Vec<Message> = Vec::new();
        let msg = NetworkMessage::Error {
            message: "boom".to_string(),
        };
        apply_received_message(&mut state, &msg);
        assert!(state.is_empty());
    }
}
