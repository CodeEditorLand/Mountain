//! # Mountain::IPC::WindServiceHandlers::Storage::StorageUpdateItems: bulk edit
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: applies `insert`
//!   (array of `[key, value]` pairs or object map) and `delete` (array of
//!   string keys) from `Arguments[0]` to global storage (`true`), then returns
//!   `null`.
//! - Inserts call `UpdateStorageValue(true, <Key>, Some(<Value>))`; deletes
//!   call it with `None`.
//! - `MUST NOT` fail on malformed entries or storage errors; malformed entries
//!   are skipped and provider errors ignored.
//!
//! ## Limits
//!
//! - Always returns `Ok(null)`; never reports partial or total failure.
//! - Does not guarantee atomicity or ordering across entries.
//! - Does not validate the shape of inserted values.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Applies bulk inserts and deletes to global storage and returns `null`.
/// Malformed entries and provider errors are ignored.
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

	Store::Discard::Ack(Store::Discard::Reason::New(
		"Storage:StorageUpdateItems",
	))
}
