use anyhow::Result;
use futures::StreamExt;
use iroh::{endpoint::presets, protocol::Router, Endpoint};
use iroh_docs::{AuthorId, DocTicket, NamespaceId};
use std::str::FromStr;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum NetworkMessage {
    // Commands from UI
    CreateChannel,
    JoinChannel {
        ticket_str: String,
    },
    SendMessage {
        channel_id: String,
        content: String,
    },

    // Events to UI
    ChannelCreated {
        channel_id: String,
        ticket_str: String,
    },
    ChannelJoined {
        channel_id: String,
    },
    MessageReceived {
        channel_id: String,
        author: String,
        content: String,
    },
    Error {
        message: String,
    },
}

pub struct NetworkManager {
    endpoint: Endpoint,
    author: AuthorId,
    ui_tx: mpsc::Sender<NetworkMessage>,
    ui_rx: mpsc::Receiver<NetworkMessage>,
    // TODO: Hold the fully initialized `iroh-docs` state (e.g. `Docs` or `MemStore`) here
}

impl NetworkManager {
    pub async fn new(
        ui_tx: mpsc::Sender<NetworkMessage>,
        ui_rx: mpsc::Receiver<NetworkMessage>,
    ) -> Result<Self> {
        // Create the Iroh Endpoint (handles connections and NAT traversal)
        let endpoint = Endpoint::builder(presets::N0).bind().await?;

        // Build the Router and spawn it (spawn() is not a future, so we remove .await)
        // TODO: Chain `.accept(iroh_docs::ALPN, docs_handler)` before calling `.spawn()`
        let _router = Router::builder(endpoint.clone()).spawn();

        // Use a generic author until the Docs module is fully wired
        let author =
            AuthorId::from_str("0000000000000000000000000000000000000000000000000000000000000000")?;

        Ok(Self {
            endpoint,
            author,
            ui_tx,
            ui_rx,
        })
    }

    pub async fn run(mut self) {
        loop {
            tokio::select! {
                Some(msg) = self.ui_rx.recv() => {
                    if let Err(e) = self.handle_ui_message(msg).await {
                        let _ = self.ui_tx.send(NetworkMessage::Error { message: e.to_string() }).await;
                    }
                }
            }
        }
    }

    async fn handle_ui_message(&mut self, msg: NetworkMessage) -> Result<()> {
        match msg {
            NetworkMessage::CreateChannel => {
                // TODO: use docs().create()
                let dummy_namespace = NamespaceId::from_str(
                    "0000000000000000000000000000000000000000000000000000000000000000",
                )?;
                let channel_id = dummy_namespace.to_string();
                let ticket_str = "dummy_ticket".to_string();

                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ChannelCreated {
                        channel_id: channel_id.clone(),
                        ticket_str,
                    })
                    .await;

                self.spawn_doc_listener(channel_id);
            }
            NetworkMessage::JoinChannel { ticket_str } => {
                // TODO: use docs().import()
                let dummy_namespace = NamespaceId::from_str(
                    "0000000000000000000000000000000000000000000000000000000000000000",
                )?;
                let channel_id = dummy_namespace.to_string();

                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ChannelJoined {
                        channel_id: channel_id.clone(),
                    })
                    .await;

                self.spawn_doc_listener(channel_id);
            }
            NetworkMessage::SendMessage {
                channel_id,
                content,
            } => {
                // TODO: use doc.set_bytes()
                println!(
                    "Network layer sending message to {}: {}",
                    channel_id, content
                );
            }
            _ => {}
        }
        Ok(())
    }

    fn spawn_doc_listener(&self, channel_id: String) {
        let _ui_tx = self.ui_tx.clone();
        tokio::spawn(async move {
            // TODO: subscribe to document live events and forward to `_ui_tx`
        });
    }
}
