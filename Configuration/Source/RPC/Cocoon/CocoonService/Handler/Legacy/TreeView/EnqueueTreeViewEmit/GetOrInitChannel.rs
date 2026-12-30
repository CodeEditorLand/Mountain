//! # LibraryMountain::RPC::Cocoon::CocoonService::TreeView::EnqueueTreeViewEmit::GetOrInitChannel: lazy flusher setup

/// Returns the batched sender, spawning the flusher task on first call.
pub(super) fn Fn(Handle:&AppHandle) -> &'static TreeViewChannel::Struct {
	Channel::Const.get_or_init(|| {
		let (Tx, mut Rx) = unbounded_channel::<(AppHandle, Value)>();

		let Event_Name = SkyEvent::Enum::TreeViewCreate.AsStr().to_string();

		Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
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
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		TreeViewChannel::Struct { Sender:Tx }
	})
}

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::unbounded_channel;
use Common::IPC::SkyEvent;

use crate::dev_log;
use super::{Channel, TreeViewChannel};
