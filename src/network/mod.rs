use anyhow::Result;
use futures::StreamExt;
use iroh::{endpoint::presets, protocol::Router, Endpoint};
use iroh_blobs::{store::mem::MemStore, BlobsProtocol, ALPN as BLOBS_ALPN};
use iroh_docs::{
    api::{protocol::ShareMode, Doc},
    engine::LiveEvent,
    protocol::Docs,
    AuthorId, DocTicket, Entry, ALPN as DOCS_ALPN,
};
use iroh_gossip::{net::Gossip, ALPN as GOSSIP_ALPN};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};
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
    #[allow(dead_code)]
    endpoint: Endpoint,
    docs: Docs,
    blobs: MemStore,
    author: AuthorId,
    channels: Arc<RwLock<HashMap<String, Doc>>>,
    ui_tx: mpsc::Sender<NetworkMessage>,
    ui_rx: mpsc::Receiver<NetworkMessage>,
}

impl NetworkManager {
    pub async fn new(
        ui_tx: mpsc::Sender<NetworkMessage>,
        ui_rx: mpsc::Receiver<NetworkMessage>,
        storage_path: Option<PathBuf>,
    ) -> Result<Self> {
        let endpoint = Endpoint::builder(presets::N0).bind().await?;

        let blobs = MemStore::default();
        let gossip = Gossip::builder().spawn(endpoint.clone());

        let docs_builder = match &storage_path {
            None => Docs::memory(),
            Some(dir) => {
                std::fs::create_dir_all(dir).map_err(|e| anyhow::anyhow!("iroh_data mkdir: {e}"))?;
                Docs::persistent(dir.clone())
            }
        };
        let docs = docs_builder
            .spawn(endpoint.clone(), (*blobs).clone(), gossip.clone())
            .await?;

        let _router = Router::builder(endpoint.clone())
            .accept(BLOBS_ALPN, BlobsProtocol::new(&blobs, None))
            .accept(GOSSIP_ALPN, gossip)
            .accept(DOCS_ALPN, docs.clone())
            .spawn();

        let author = docs.author_default().await?;

        Ok(Self {
            endpoint,
            docs,
            blobs,
            author,
            channels: Arc::new(RwLock::new(HashMap::new())),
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
                let doc = self.docs.create().await?;
                let channel_id = doc.id().to_string();
                let ticket = doc.share(ShareMode::Write, Default::default()).await?;
                let events = doc.subscribe().await?;
                doc.start_sync(vec![]).await?;
                self.channels
                    .write()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .insert(channel_id.clone(), doc);
                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ChannelCreated {
                        channel_id: channel_id.clone(),
                        ticket_str: ticket.to_string(),
                    })
                    .await;
                self.spawn_doc_listener(channel_id, events);
            }
            NetworkMessage::JoinChannel { ticket_str } => {
                let ticket: DocTicket = ticket_str.parse()?;
                let doc = self.docs.import(ticket).await?;
                let channel_id = doc.id().to_string();
                let events = doc.subscribe().await?;
                doc.start_sync(vec![]).await?;
                self.channels
                    .write()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .insert(channel_id.clone(), doc);
                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ChannelJoined {
                        channel_id: channel_id.clone(),
                    })
                    .await;
                self.spawn_doc_listener(channel_id, events);
            }
            NetworkMessage::SendMessage {
                channel_id,
                content,
            } => {
                let doc = self
                    .channels
                    .read()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .get(&channel_id)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("channel not found: {}", channel_id))?;
                let key = format!(
                    "msg:{:020}",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos())
                        .unwrap_or_default()
                );
                doc.set_bytes(self.author, key, content.into_bytes())
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    fn spawn_doc_listener(
        &self,
        channel_id: String,
        events: impl futures::Stream<Item = Result<LiveEvent>> + Send + Unpin + 'static,
    ) {
        let ui_tx = self.ui_tx.clone();
        let blobs = self.blobs.clone();
        tokio::spawn(async move {
            let mut events = events;
            while let Some(ev) = events.next().await {
                match ev {
                    Ok(LiveEvent::InsertLocal { entry }) => {
                        if let Some(msg) = decode_entry(&blobs, &entry, &channel_id).await {
                            let _ = ui_tx.send(msg).await;
                        }
                    }
                    Ok(LiveEvent::InsertRemote { entry, .. }) => {
                        if let Some(msg) = decode_entry(&blobs, &entry, &channel_id).await {
                            let _ = ui_tx.send(msg).await;
                        }
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        let _ = ui_tx
                            .send(NetworkMessage::Error {
                                message: format!("subscribe error: {e}"),
                            })
                            .await;
                        return;
                    }
                }
            }
        });
    }
}

async fn decode_entry(blobs: &MemStore, entry: &Entry, channel_id: &str) -> Option<NetworkMessage> {
    let hash = entry.content_hash();
    let bytes = blobs.blobs().get_bytes(hash).await.ok()?;
    let content = String::from_utf8(bytes.to_vec()).ok()?;
    Some(NetworkMessage::MessageReceived {
        channel_id: channel_id.to_string(),
        author: entry.author().to_string(),
        content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;
    use tokio::time::timeout;

    // given a freshly constructed NetworkManager (memory store),
    // when handle_ui_message(CreateChannel) is invoked,
    // then a ChannelCreated event arrives with a non-empty channel_id and a ticket_str
    //      that round-trips through DocTicket::from_str.
    #[tokio::test]
    async fn create_channel_returns_real_ticket() {
        let (ui_tx, mut ui_rx) = mpsc::channel::<NetworkMessage>(100);
        let (_network_tx, network_rx) = mpsc::channel::<NetworkMessage>(100);
        let mut nm = NetworkManager::new(ui_tx, network_rx, None)
            .await
            .expect("nm init");
        nm.handle_ui_message(NetworkMessage::CreateChannel)
            .await
            .expect("create");
        let msg = timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out waiting for ChannelCreated")
            .expect("channel closed");
        match msg {
            NetworkMessage::ChannelCreated {
                channel_id,
                ticket_str,
            } => {
                assert!(
                    !channel_id.is_empty(),
                    "channel_id should be NamespaceId hex"
                );
                let _ticket: DocTicket = ticket_str.parse().expect("parseable DocTicket");
            }
            other => panic!("expected ChannelCreated, got {other:?}"),
        }
    }

    // given a NetworkManager with an open channel,
    // when handle_ui_message(SendMessage{...}) is invoked,
    // then a MessageReceived event is emitted to ui_tx with the same channel_id and content.
    #[tokio::test]
    async fn send_message_emits_message_received() {
        let (ui_tx, mut ui_rx) = mpsc::channel::<NetworkMessage>(100);
        let (_network_tx, network_rx) = mpsc::channel::<NetworkMessage>(100);
        let mut nm = NetworkManager::new(ui_tx, network_rx, None)
            .await
            .expect("nm init");
        nm.handle_ui_message(NetworkMessage::CreateChannel)
            .await
            .expect("create");
        let channel_id = match timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out waiting for ChannelCreated")
            .expect("channel closed")
        {
            NetworkMessage::ChannelCreated { channel_id, .. } => channel_id,
            other => panic!("expected ChannelCreated, got {other:?}"),
        };
        nm.handle_ui_message(NetworkMessage::SendMessage {
            channel_id: channel_id.clone(),
            content: "hello world".to_string(),
        })
        .await
        .expect("send");
        let msg = timeout(Duration::from_secs(3), ui_rx.recv())
            .await
            .expect("timed out waiting for MessageReceived")
            .expect("channel closed");
        match msg {
            NetworkMessage::MessageReceived {
                channel_id: cid,
                content,
                ..
            } => {
                assert_eq!(cid, channel_id);
                assert_eq!(content, "hello world");
            }
            other => panic!("expected MessageReceived, got {other:?}"),
        }
    }

    // given a NetworkManager constructed with Some(persistent_dir),
    // when construction succeeds,
    // then docs.redb and default-author files exist inside the directory.
    #[tokio::test]
    async fn persist_mode_creates_docs_redb() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::SeqCst);
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "openamity_iroh_test_{}_{}",
            std::process::id(),
            seq
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdtemp");

        let (ui_tx, _ui_rx) = mpsc::channel::<NetworkMessage>(100);
        let (_network_tx, network_rx) = mpsc::channel::<NetworkMessage>(100);
        let nm = NetworkManager::new(ui_tx, network_rx, Some(dir.clone()))
            .await
            .expect("nm init");
        assert!(
            dir.join("docs.redb").exists(),
            "docs.redb should be created by Docs::persistent"
        );
        assert!(
            dir.join("default-author").exists(),
            "default-author file should be created by author_default()"
        );
        drop(nm);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
