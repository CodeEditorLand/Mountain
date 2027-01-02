//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::QuickPick::QuickPickSelection: normalizes one quick-pick reply into the selected label list

/// Normalizes one quick-pick reply into the selected label list.
///
/// A `null` reply is a cancelled pick. A single label string or item object is
/// a one-item selection; an array is a multi-item selection whose entries may
/// each be a label string or an item object. Anything else is malformed and
/// reported as `SerializationError`.
pub(crate) fn Fn(
	Response: Value,
) -> Result<Option<Vec<String>>, Error_Common::ErrorCommon> {
	let Malformed = |Detail: String| {
		Error_Common::ErrorCommon::SerializationError {
			Description: format!(
				"Failed to deserialize quick pick response: {}",
				Detail
			),
		}
	};

	match &Response {
		Value::Null => Ok(None),

		Value::String(Label) => Ok(Some(vec![Label.clone()])),

		Value::Object(_) => {
			match QuickPickLabel(&Response) {
				Some(Label) => Ok(Some(vec![Label])),

				None => {
					Err(Malformed(
						"selected item has no string label".to_string(),
					))
				},
			}
		},

		Value::Array(Items) => {
			let mut Labels = Vec::with_capacity(Items.len());

			for Item in Items {
				match QuickPickLabel(Item) {
					Some(Label) => Labels.push(Label),

					None => {
						return Err(Malformed(format!(
							"selected item {} has no string label",
							Item
						)));
					},
				}
			}

			Ok(Some(Labels))
		},

		Other => Err(Malformed(format!("unexpected value {}", Other))),
	}
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	QuickPickLabel::Fn as QuickPickLabel,
};
use crate::dev_log;
