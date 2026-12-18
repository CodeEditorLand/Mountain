//! # Mountain::IPC::WindServiceHandlers::Update::IsLatestVersion
//!
//! ## What this is
//!
//! Wire method `update:isLatestVersion`: compares the running version with
//! the newest release from the product's release feed and answers `true`
//! when no newer release exists.
//!
//! ## What it refuses
//!
//! - An unreachable feed: answers `false` with the failure logged, so a
//!   failed check never reads as "you are on the latest version".

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{Compare_Version, Current_Version, Latest_Release};
use crate::dev_log;

pub async fn Fn() -> Result<Value, String> {
	match Latest_Release().await {
		Ok(Release) => {
			let Tag = Release
				.get("tag")
				.and_then(Value::as_str)
				.unwrap_or("");

			Ok(json!(matches!(
				Compare_Version(Tag, &Current_Version()),
				Ordering::Less | Ordering::Equal
			)))
		},

		Err(Why) => {
			dev_log!("update", "update:isLatestVersion failed: {}", Why);

			Ok(json!(false))
		},
	}
}
