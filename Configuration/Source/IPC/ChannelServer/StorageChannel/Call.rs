
use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::Manager;


use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Transport::RendererAdapter::{
		Operations::DispatchRendererMethod,
		Contract::RendererTransport::Trait as RendererTransport,
	},
};

use crate::IPC::ChannelServer::StorageChannel::Outcome::Struct as Outcome;

use crate::IPC::ChannelServer::StorageChannel::GlobalScope::Fn as Global_Scope;

use crate::IPC::ChannelServer::StorageChannel::ProviderOf::Fn as Provider_Of;

use crate::IPC::ChannelServer::StorageChannel::KeyOf::Fn as Key_Of;


/// Dispatches one vanilla `storage` channel command.
///
/// # Errors
///
/// Returns a string error for an unknown command, a malformed request or a
/// provider failure.
pub async fn Fn(
	Transport:&dyn RendererTransport,

	Command:&str,

	Arg:&Value,
) -> Result<Outcome, String> {
	match Command {
		"getValue" => {
			let Key = Key_Of(Arg)?;

			let Provider = Provider_Of(Transport)?;

			let Stored = Provider
				.GetStorageValue(Global_Scope(Arg), &Key)
				.await
				.map_err(|Error| {
					format!("Failed to get storage item: {Error}")
				})?;

			Ok(Outcome {
				Value:Stored.unwrap_or(Value::Null),
				Changes:Vec::new(),
			})
		},

		"getItems" => {
			let Provider = Provider_Of(Transport)?;

			let State =
				Provider.GetAllStorage(Global_Scope(Arg)).await.map_err(
					|Error| format!("Failed to read storage items: {Error}"),
				)?;

			let Tuples:Vec<Value> = State
				.as_object()
				.map(|Object| {
					Object
						.iter()
						.map(|(Key, Value)| json!([Key, Value]))
						.collect()
				})
				.unwrap_or_default();

			Ok(Outcome { Value:json!(Tuples), Changes:Vec::new() })
		},

		"updateItems" => {
			let Provider = Provider_Of(Transport)?;

			let Is_Global = Global_Scope(Arg);

			let mut Changes:Vec<(String, Option<Value>)> = Vec::new();

			if let Some(Insert) = Arg.get("insert").and_then(Value::as_array) {
				for Entry in Insert {
					let Pair = Entry
						.as_array()
						.filter(|Items| Items.len() == 2)
						.ok_or_else(|| {
							"storage.updateItems insert entry must be [key, value]"
								.to_string()
						})?;

					let Key = Pair[0]
						.as_str()
						.ok_or_else(|| {
							"storage.updateItems insert key must be a string"
								.to_string()
						})?
						.to_string();

					let Value = Pair[1].clone();

					Provider
						.UpdateStorageValue(
							Is_Global,
							Key.clone(),
							Some(Value.clone()),
						)
						.await
						.map_err(|Error| {
							format!("Failed to set storage item: {Error}")
						})?;

					Changes.push((Key, Some(Value)));
				}
			}

			if let Some(Delete) = Arg.get("delete").and_then(Value::as_array) {
				for Entry in Delete {
					let Key = Entry
						.as_str()
						.ok_or_else(|| {
							"storage.updateItems delete key must be a string"
								.to_string()
						})?
						.to_string();

					Provider
						.UpdateStorageValue(Is_Global, Key.clone(), None)
						.await
						.map_err(|Error| {
							format!("Failed to delete storage item: {Error}")
						})?;

					Changes.push((Key, None));
				}
			}

			Ok(Outcome { Value:Value::Null, Changes })
		},

		"compareAndSwap" => {
			let Key = Key_Of(Arg)?;

			let Provider = Provider_Of(Transport)?;

			let Is_Global = Global_Scope(Arg);

			let Current = Provider
				.GetStorageValue(Is_Global, &Key)
				.await
				.map_err(|Error| {
					format!("Failed to get storage item: {Error}")
				})?
				.unwrap_or(Value::Null);

			if Current
				!= Arg.get("expectedValue").cloned().unwrap_or(Value::Null)
			{
				return Ok(Outcome {
					Value:json!({ "currentValue": Current, "swapped": false }),

					Changes:Vec::new(),
				});
			}

			let New_Value = Arg.get("newValue").cloned().unwrap_or(Value::Null);

			Provider
				.UpdateStorageValue(
					Is_Global,
					Key.clone(),
					match New_Value.clone() {
						Value::Null => None,

						Other => Some(Other),
					},
				)
				.await
				.map_err(|Error| {
					format!("Failed to set storage item: {Error}")
				})?;

			let Changes = match New_Value.clone() {
				Value::Null => vec![(Key, None)],

				Other => vec![(Key, Some(Other))],
			};

			Ok(Outcome {
				Value:json!({ "currentValue": New_Value, "swapped": true }),

				Changes,
			})
		},

		"optimize" => {
	DispatchRendererMethod::Fn(
				Transport,
				Store::Foundation::Vocabulary::IPC::Storage_Optimize.to_string(),
				Value::Array(Vec::new()),
				None,
			)
			.await?;

			Ok(Outcome { Value:Value::Null, Changes:Vec::new() })
		},

		"isUsed" => Ok(Outcome { Value:json!(false), Changes:Vec::new() }),

		"getFallbackApplicationStorageItems" => {
			Ok(Outcome { Value:json!([]), Changes:Vec::new() })
		},

		Other => Err(format!("Method not found: storage.{Other}")),
	}
}
