#![allow(non_snake_case)]
use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;
use std::sync::{Arc, Mutex};

pub mod app;
pub mod identity;
pub mod network;
pub mod storage;
pub mod ui;

use app::{App, UiBridge, UI_BRIDGE, STORAGE};
use tokio::sync::mpsc;

fn main() {
    env_logger::init();

    let (ui_tx, network_rx) = mpsc::channel(100);
    let (network_tx, ui_rx) = mpsc::channel(100);

    let bridge = UiBridge {
        tx: ui_tx,
        rx_slot: Arc::new(Mutex::new(Some(ui_rx))),
    };
    if UI_BRIDGE.set(bridge).is_err() {
        tracing::error!("UI_BRIDGE already set — main called twice?");
    }

    if let Ok(db) = storage::db::Storage::new("openamity.redb") {
        if STORAGE.set(Arc::new(db)).is_err() {
            tracing::error!("STORAGE already set");
        }
    } else {
        tracing::error!("Failed to initialize database");
    }

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            match network::NetworkManager::new(
                network_tx,
                network_rx,
                Some(std::path::PathBuf::from("iroh_data")),
            )
            .await
            {
                Ok(network_manager) => network_manager.run().await,
                Err(e) => tracing::error!("NetworkManager init failed: {e:?}"),
            }
        });
    });

    let config = Config::new()
        .with_window(
            WindowBuilder::new()
                .with_title("OpenAmity - Privacidad Extrema")
                .with_inner_size(dioxus::desktop::wry::dpi::LogicalSize::new(900.0, 700.0))
        )
        .with_custom_head(r#"
            <link href="https://cdn.jsdelivr.net/npm/daisyui@5" rel="stylesheet" type="text/css" />
            <script src="https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4"></script>
            <style>
                body { 
                    margin: 0; padding: 0; user-select: none; 
                    font-family: 'gg sans', 'SF Pro Text', 'Helvetica Neue', Helvetica, Arial, sans-serif; 
                }
            </style>
        "#.to_string());

    LaunchBuilder::desktop().with_cfg(config).launch(App);
}
