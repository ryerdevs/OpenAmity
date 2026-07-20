use crate::identity::keys::SessionKey;
use crate::network::NetworkMessage;
use crate::storage::db::{Profile, Storage};
use crate::ui::components::chat_area::{Attachment, Message};
use crate::ui::screens::login::Login;
use crate::ui::screens::main_layout::MainApp;
use crate::ui::screens::onboarding::Onboarding;
use crate::ui::screens::profile_setup::ProfileSetup;
use dioxus::prelude::*;
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::mpsc;

#[derive(Clone, PartialEq)]
pub enum AppState {
    Onboarding,
    Login,
    ProfileSetup,
    MainApp,
}

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct ServerData {
    pub id: String,
    pub name: String,
    pub ticket: String,
    pub channels: Vec<String>,
}

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct FriendData {
    pub id: String, // P2P public key / ticket
    pub username: String,
    pub status: String, // e.g. "Online", "Offline"
    pub has_unread: bool,
}

pub struct UiBridge {
    pub tx: mpsc::Sender<NetworkMessage>,
    pub rx_slot: Arc<Mutex<Option<mpsc::Receiver<NetworkMessage>>>>,
}

pub static UI_BRIDGE: OnceLock<UiBridge> = OnceLock::new();

pub static STORAGE: OnceLock<Arc<Storage>> = OnceLock::new();

pub static SESSION_KEY: OnceLock<SessionKey> = OnceLock::new();

/// Set after NetworkManager initialization — the local node's iroh AuthorId hex string.
/// Used by the UI to detect own messages and render "Tú" instead of the raw hex id.
pub static LOCAL_AUTHOR_ID: OnceLock<String> = OnceLock::new();

#[component]
pub fn App() -> Element {
    let state = use_signal(|| {
        if let Some(storage) = STORAGE.get() {
            if storage.has_encrypted_seed() {
                return AppState::Login;
            }
        }
        AppState::Onboarding
    });
    let messages = use_context_provider(|| Signal::new(Vec::<Message>::new()));
    // Load initial servers list
    let initial_servers: Vec<ServerData> = if let Some(storage) = STORAGE.get() {
        storage
            .load_servers_json()
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let servers = use_context_provider(|| Signal::new(initial_servers));

    let initial_friends: Vec<FriendData> = if let Some(storage) = STORAGE.get() {
        storage
            .load_friends_json()
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let _friends = use_context_provider(|| Signal::new(initial_friends));

    // Load profile from storage if available, otherwise default empty
    let initial_profile = match (STORAGE.get(), SESSION_KEY.get()) {
        (Some(storage), Some(session_key)) => storage
            .load_profile(session_key.expose())
            .ok()
            .flatten()
            .unwrap_or_else(|| Profile {
                display_name: String::new(),
                username: String::new(),
                avatar: None,
            }),
        _ => Profile {
            display_name: String::new(),
            username: String::new(),
            avatar: None,
        },
    };
    let _profile = use_context_provider(|| Signal::new(initial_profile));

    use_hook(move || {
        let mut messages = messages;
        let mut servers = servers;
        spawn(async move {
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

            // Tell NetworkManager to load persisted servers
            let current_servers = servers.read().clone();
            for srv in current_servers {
                let _ = bridge
                    .tx
                    .try_send(crate::network::NetworkMessage::LoadServer {
                        server_id: srv.id.clone(),
                    });
            }

            while let Some(msg) = rx.recv().await {
                let mut guard_msgs = messages.write();
                let mut guard_srvs = servers.write();
                let changed = apply_received_message(&mut guard_msgs, &mut guard_srvs, &msg);
                if changed {
                    if let Some(storage) = STORAGE.get() {
                        if let Ok(json) = serde_json::to_vec(&*guard_srvs) {
                            let _ = storage.save_servers_json(&json);
                        }
                    }
                }
            }
            tracing::warn!("ui_rx closed — drain coroutine exiting");
        });
    });

    rsx! {
        match state() {
            AppState::Onboarding => rsx! { Onboarding { state } },
            AppState::Login => rsx! { Login { state } },
            AppState::ProfileSetup => rsx! { ProfileSetup { state } },
            AppState::MainApp => rsx! { MainApp { state } },
        }
    }
}

pub fn apply_received_message(
    messages: &mut Vec<Message>,
    servers: &mut Vec<ServerData>,
    msg: &NetworkMessage,
) -> bool {
    let mut servers_changed = false;
    match msg {
        NetworkMessage::MessageReceived {
            server_id,
            channel_name,
            author,
            content,
        } => {
            let next_id = format!("msg_{}", messages.len());
            messages.push(Message {
                id: next_id,
                server_id: server_id.clone(),
                channel_name: channel_name.clone(),
                author: author.clone(),
                content: content.clone(),
                timestamp: "Recibido".to_string(),
                is_bot: false,
                attachment: None,
            });
        }
        NetworkMessage::BlobReceived {
            server_id,
            channel_name,
            author,
            file_name,
            file_size,
            blob_hash,
        } => {
            let next_id = format!("msg_{}", messages.len());
            messages.push(Message {
                id: next_id,
                server_id: server_id.clone(),
                channel_name: channel_name.clone(),
                author: author.clone(),
                content: String::new(),
                timestamp: "Recibido".to_string(),
                is_bot: false,
                attachment: Some(Attachment {
                    file_name: file_name.clone(),
                    file_size: *file_size,
                    blob_hash: blob_hash.clone(),
                }),
            });
        }
        NetworkMessage::ServerCreated {
            server_id,
            name,
            ticket_str,
        } => {
            servers.push(ServerData {
                id: server_id.clone(),
                name: name.clone(),
                ticket: ticket_str.clone(),
                channels: vec!["general".to_string()],
            });
            servers_changed = true;
        }
        NetworkMessage::ServerJoined { server_id }
            if !servers.iter().any(|s| s.id == *server_id) =>
        {
            servers.push(ServerData {
                id: server_id.clone(),
                name: "Servidor Nuevo".to_string(),
                ticket: "".to_string(),
                channels: vec!["general".to_string()],
            });
            servers_changed = true;
        }
        NetworkMessage::ServerJoined { .. } => {}
        _ => {}
    }
    servers_changed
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
        let mut msgs: Vec<Message> = Vec::new();
        let mut srvs: Vec<ServerData> = Vec::new();
        let msg = NetworkMessage::MessageReceived {
            server_id: "server1".to_string(),
            channel_name: "general".to_string(),
            author: "alice".to_string(),
            content: "hola".to_string(),
        };
        apply_received_message(&mut msgs, &mut srvs, &msg);
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].author, "alice");
        assert_eq!(msgs[0].content, "hola");
        assert!(!msgs[0].is_bot);
        assert!(msgs[0].attachment.is_none());
    }

    // given a non-MessageReceived event,
    // when apply_received_message runs,
    // then the state vector is unchanged.
    #[test]
    fn non_received_messages_are_ignored() {
        let mut msgs: Vec<Message> = Vec::new();
        let mut srvs: Vec<ServerData> = Vec::new();
        let msg = NetworkMessage::Error {
            message: "boom".to_string(),
        };
        apply_received_message(&mut msgs, &mut srvs, &msg);
        assert!(msgs.is_empty());
        assert!(srvs.is_empty());
    }
}
