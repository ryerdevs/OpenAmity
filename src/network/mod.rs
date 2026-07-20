use anyhow::Result;
use futures::StreamExt;
use iroh::{endpoint::presets, protocol::Router, Endpoint};
use iroh_blobs::{store::fs::FsStore, ticket::BlobTicket, BlobsProtocol, ALPN as BLOBS_ALPN};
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
    CreateServer {
        name: String,
    },
    LoadServer {
        server_id: String,
    },
    JoinServer {
        ticket_str: String,
    },
    SendMessage {
        server_id: String,
        channel_name: String,
        content: String,
    },
    SendBlob {
        server_id: String,
        channel_name: String,
        file_name: String,
        file_bytes: Vec<u8>,
    },
    ExportBlob {
        blob_hash: String,
        destination_path: String,
    },

    // Events to UI
    ServerCreated {
        server_id: String,
        name: String,
        ticket_str: String,
    },
    ServerJoined {
        server_id: String,
    },
    MessageReceived {
        server_id: String,
        channel_name: String,
        author: String,
        content: String,
    },
    BlobReceived {
        server_id: String,
        channel_name: String,
        author: String,
        file_name: String,
        file_size: u64,
        blob_hash: String,
    },
    Error {
        message: String,
    },
}

pub struct NetworkManager {
    #[allow(dead_code)]
    endpoint: Endpoint,
    docs: Docs,
    blobs: FsStore,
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

        let blobs = match &storage_path {
            None => {
                let temp_dir = std::env::temp_dir()
                    .join(format!("openamity_test_blobs_{}", std::process::id()));
                std::fs::create_dir_all(&temp_dir)
                    .map_err(|e| anyhow::anyhow!("iroh blobs temp mkdir: {e}"))?;
                FsStore::load(&temp_dir).await?
            }
            Some(dir) => {
                std::fs::create_dir_all(dir)
                    .map_err(|e| anyhow::anyhow!("iroh blobs mkdir: {e}"))?;
                FsStore::load(dir).await?
            }
        };
        let gossip = Gossip::builder().spawn(endpoint.clone());

        let docs_builder = match &storage_path {
            None => Docs::memory(),
            Some(dir) => {
                std::fs::create_dir_all(dir)
                    .map_err(|e| anyhow::anyhow!("iroh_data mkdir: {e}"))?;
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

        // Store the local author id so the UI can detect own messages.
        let _ = crate::app::LOCAL_AUTHOR_ID.set(author.to_string());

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
            NetworkMessage::CreateServer { name } => {
                let doc = self.docs.create().await?;

                // Save the server name in the doc
                doc.set_bytes(self.author, "meta:name", name.clone().into_bytes())
                    .await?;

                let server_id = doc.id().to_string();
                let ticket = doc.share(ShareMode::Write, Default::default()).await?;
                let events = doc.subscribe().await?;
                doc.start_sync(vec![]).await?;
                self.channels
                    .write()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .insert(server_id.clone(), doc);
                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ServerCreated {
                        server_id: server_id.clone(),
                        name,
                        ticket_str: ticket.to_string(),
                    })
                    .await;
                self.spawn_doc_listener(server_id, events);
            }
            NetworkMessage::JoinServer { ticket_str } => {
                let ticket: DocTicket = ticket_str.parse()?;
                let doc = self.docs.import(ticket).await?;
                let server_id = doc.id().to_string();
                let events = doc.subscribe().await?;
                doc.start_sync(vec![]).await?;
                self.channels
                    .write()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .insert(server_id.clone(), doc);
                let _ = self
                    .ui_tx
                    .send(NetworkMessage::ServerJoined {
                        server_id: server_id.clone(),
                    })
                    .await;
                self.spawn_doc_listener(server_id, events);
            }
            NetworkMessage::LoadServer { server_id } => {
                use std::str::FromStr;
                if let Ok(namespace) = iroh_docs::NamespaceId::from_str(&server_id) {
                    if let Some(doc) = self.docs.open(namespace).await? {
                        self.channels
                            .write()
                            .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                            .insert(server_id.clone(), doc.clone());
                        let events = doc.subscribe().await?;

                        let ui_tx = self.ui_tx.clone();
                        let blobs = self.blobs.clone();
                        let s_id = server_id.clone();
                        let mut query =
                            Box::pin(doc.get_many(iroh_docs::store::Query::all()).await?);
                        tokio::spawn(async move {
                            while let Some(Ok(entry)) = query.next().await {
                                if let Some(msg) = decode_entry(&blobs, &entry, &s_id).await {
                                    let _ = ui_tx.send(msg).await;
                                }
                            }
                        });

                        self.spawn_doc_listener(server_id, events);
                    }
                }
            }
            NetworkMessage::SendMessage {
                server_id,
                channel_name,
                content,
            } => {
                let doc = self
                    .channels
                    .read()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .get(&server_id)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("server not found: {}", server_id))?;
                let key = format!(
                    "msg:{}:{:020}",
                    channel_name,
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos())
                        .unwrap_or_default()
                );
                doc.set_bytes(self.author, key, content.into_bytes())
                    .await?;
            }
            NetworkMessage::SendBlob {
                server_id,
                channel_name,
                file_name,
                file_bytes,
            } => {
                let doc = self
                    .channels
                    .read()
                    .map_err(|_| anyhow::anyhow!("channels lock poisoned"))?
                    .get(&server_id)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("server not found: {}", server_id))?;
                let tag = self.blobs.add_bytes(file_bytes).await?;
                let ticket = BlobTicket::new(self.endpoint.id().into(), tag.hash, tag.format);
                let key = format!(
                    "blob:{}:{:020}:{}",
                    channel_name,
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos())
                        .unwrap_or_default(),
                    file_name,
                );
                doc.set_bytes(self.author, key, ticket.to_string().into_bytes())
                    .await?;
            }
            NetworkMessage::ExportBlob {
                blob_hash,
                destination_path,
            } => {
                let hash: iroh_blobs::Hash = blob_hash
                    .parse()
                    .map_err(|e| anyhow::anyhow!("invalid hash: {}", e))?;
                let bytes = self.blobs.blobs().get_bytes(hash).await?;
                std::fs::write(&destination_path, bytes.to_vec())?;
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

async fn decode_entry(blobs: &FsStore, entry: &Entry, server_id: &str) -> Option<NetworkMessage> {
    let key_bytes = entry.id().key();
    let key_str = std::str::from_utf8(key_bytes).ok()?;
    let mut parts = key_str.split(':');
    let prefix = parts.next()?;

    if prefix == "msg" {
        let channel_name = parts.next()?.to_string();
        let hash = entry.content_hash();
        let bytes = blobs.blobs().get_bytes(hash).await.ok()?;
        let content = String::from_utf8(bytes.to_vec()).ok()?;
        Some(NetworkMessage::MessageReceived {
            server_id: server_id.to_string(),
            channel_name,
            author: entry.author().to_string(),
            content,
        })
    } else if prefix == "blob" {
        let channel_name = parts.next()?.to_string();
        // Skip the timestamp part
        let _timestamp = parts.next()?;
        let file_name = parts.next().unwrap_or("unknown").to_string();
        let hash = entry.content_hash();
        let bytes = blobs.blobs().get_bytes(hash).await.ok()?;
        let ticket_str = String::from_utf8(bytes.to_vec()).ok()?;
        let ticket: BlobTicket = ticket_str.parse().ok()?;
        let file_size = blobs
            .blobs()
            .get_bytes(ticket.hash())
            .await
            .map(|b| b.len() as u64)
            .unwrap_or(0);
        Some(NetworkMessage::BlobReceived {
            server_id: server_id.to_string(),
            channel_name,
            author: entry.author().to_string(),
            file_name,
            file_size,
            blob_hash: ticket.hash().to_string(),
        })
    } else {
        None
    }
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
        nm.handle_ui_message(NetworkMessage::CreateServer {
            name: "test".to_string(),
        })
        .await
        .expect("create");
        let msg = timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out waiting for ServerCreated")
            .expect("channel closed");
        match msg {
            NetworkMessage::ServerCreated {
                server_id,
                name: _,
                ticket_str,
            } => {
                assert!(!server_id.is_empty(), "server_id should be NamespaceId hex");
                let _ticket: DocTicket = ticket_str.parse().expect("parseable DocTicket");
            }
            other => panic!("expected ServerCreated, got {other:?}"),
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
        nm.handle_ui_message(NetworkMessage::CreateServer {
            name: "test".to_string(),
        })
        .await
        .expect("create");
        let server_id = match timeout(Duration::from_secs(2), ui_rx.recv())
            .await
            .expect("timed out waiting for ServerCreated")
            .expect("channel closed")
        {
            NetworkMessage::ServerCreated { server_id, .. } => server_id,
            other => panic!("expected ServerCreated, got {other:?}"),
        };
        nm.handle_ui_message(NetworkMessage::SendMessage {
            server_id: server_id.clone(),
            channel_name: "general".to_string(),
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
                server_id: sid,
                channel_name: cname,
                content,
                ..
            } => {
                assert_eq!(sid, server_id);
                assert_eq!(cname, "general");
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
