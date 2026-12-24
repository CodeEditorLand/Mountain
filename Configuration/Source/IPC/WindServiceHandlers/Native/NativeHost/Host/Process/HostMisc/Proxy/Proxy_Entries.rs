//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Proxy_Entries::Fn: Proxy_Entries
//!

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

/// The Chromium-style proxy list for `Url` from parsed `scutil --proxy`
/// fields: `[{ kind: "PROXY", host: "host:port" }]` or `[{ kind: "DIRECT" }]`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Fields:&std::collections::BTreeMap<String, String>,

	Url:&str,
) -> Vec<Value> {
	let Flag = |Key:&str| Fields.get(Key).is_some_and(|Each| Each == "1");

	let Entry = |Host_Key:&str, Port_Key:&str| {
		let Host = Fields.get(Host_Key).cloned().unwrap_or_default();

		if Host.is_empty() {
			return None;
		}

		let Port = Fields.get(Port_Key).cloned().unwrap_or_default();

		Some(json!({
			"host": match Port.is_empty() { true => Host, false => format!("{Host}:{Port}") },
			"kind": "PROXY",
		}))
	};

	let HTTPS =
		Flag("HTTPSEnable").then(|| Entry("HTTPSProxy", "HTTPSPort")).flatten();

	let HTTP =
		Flag("HTTPEnable").then(|| Entry("HTTPProxy", "HTTPPort")).flatten();

	let Socks =
		Flag("SOCKSEnable").then(|| Entry("SOCKSProxy", "SOCKSPort")).flatten();

	match match Url.starts_with("https://") {
		true => HTTPS.or(HTTP).or(Socks),

		false => HTTP.or(Socks).or(HTTPS),
	} {
		Some(Entry_) => vec![Entry_],

		None => vec![json!({ "kind": "DIRECT" })],
	}
}
