//! # Mountain::IPC::WindServiceHandlers::Storage::StorageUpdateItems
//!
//! ## What this is
//!
//! Wire method `storage:updateItems`: bulk insert + delete in one round-trip
//! from `{insert: [[key, value], ...] | {key: value}, delete: [keys...]}`;
//! inserts go through `UpdateStorageValue(true, key, Some(value))`, deletes
//! with `None`.
//!
//! ## What it refuses
//!
//! - Nothing locally: malformed entries are skipped and storage errors ignored;
//!   always returns `null`.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let provider:Arc<dyn Storage::Provider::Trait> =
		RunTime.Environment.Require();

	match M!(Arguments |> First |> Objected) {
		Some(Updates) => {
			match M!(Updates |> Key("insert")) {
				Some(Inserts) => {
					match Inserts.as_array() {
						Some(Arr) => {
							for Item in Arr {
								match Item.as_array() {
									Some(Pair) => {
										match (
											M!(Pair |> First |> Texted),
											M!(Pair |> Key(1)),
										) {
											(Some(Key), Some(Val)) => {
												let _ = provider
													.UpdateStorageValue(
														true,
														Key.to_string(),
														Some(Val.clone()),
													)
													.await;
											},

											_ => {},
										}
									},

									_ => {},
								}
							}
						},

						_ => {
							match Inserts.as_object() {
								Some(Obj) => {
									for (Key, Val) in Obj {
										let _ = provider
											.UpdateStorageValue(
												true,
												Key.clone(),
												Some(Val.clone()),
											)
											.await;
									}
								},

								_ => {},
							}
						},
					}
				},

				None => {},
			}

			match M!(Updates |> Key("delete") |> Listed) {
				Some(Deletes) => {
					for Key in Deletes {
						match M!(Key |> Str) {
							Some(K) => {
								let _ = provider
									.UpdateStorageValue(
										true,
										K.to_string(),
										None,
									)
									.await;
							},

							None => {},
						}
					}
				},

				None => {},
			}
		},

		None => {},
	}

	Ok(Value::Null)
}
