//! # Mountain::RPC::CocoonService::TreeView::EnqueueTreeViewEmit
//!
//! ## What this is
//!
//! Coalesces 30+ Mountain → Sky `tree-view/create` emits at boot into one
//! `{views: [...]}` batch per frame via a long-lived flusher: drains, sleeps
//! 16 ms, drains stragglers, emits; zero spawns per call.
//!
//! ## What it refuses
//!
//! - Nothing locally: emit failures are logged; a closed channel ends the task.
use std::sync::OnceLock;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use CommonLibrary::IPC::SkyEvent;

use crate::dev_log;

struct TreeViewChannel {
	Sender:UnboundedSender<(AppHandle, Value)>,
}

static Channel:OnceLock<TreeViewChannel> = OnceLock::new();

fn GetOrInitChannel(Handle:&AppHandle) -> &'static TreeViewChannel {
	Channel.get_or_init(|| {
		let (Tx, mut Rx) = unbounded_channel::<(AppHandle, Value)>();

		let Event_Name = SkyEvent::Enum::TreeViewCreate.AsStr().to_string();

		tokio::spawn(async move {
			let mut Buffer:Vec<(AppHandle, Value)> = Vec::with_capacity(64);

			loop {
				match Rx.recv().await {
					None => break,
					Some(Item) => Buffer.push(Item),
				}

				Rx.recv_many(&mut Buffer, 4096).await;

				tokio::time::sleep(std::time::Duration::from_millis(16)).await;

				Rx.recv_many(&mut Buffer, 4096).await;

				match Buffer.is_empty() {
					true => continue,
					false => {},
				}

				let Handle = Buffer[0].0.clone();

				let Views:Vec<Value> =
					Buffer.drain(..).map(|(_, V)| V).collect();

				let Count = Views.len();

				match Handle.emit(&Event_Name, json!({ "views": Views })) {
					Ok(()) => {
						dev_log!(
							"sky-emit",
							"[SkyEmit] ok channel={} batch={}",
							Event_Name,
							Count
						)
					},
					Err(E) => {
						dev_log!(
							"sky-emit",
							"[SkyEmit] fail channel={} batch={} error={}",
							Event_Name,
							Count,
							E
						)
					},
				}
			}
		});

		TreeViewChannel { Sender:Tx }
	})
}

pub fn Fn(Handle:&AppHandle, Payload:Value) {
	let Ch = GetOrInitChannel(Handle);

	let _ = Ch.Sender.send((Handle.clone(), Payload));
}
