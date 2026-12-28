//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Read_Proxy_Config_With_Package::Fn: Read_Proxy_Config_With_Package

/// `nativeHost:readProxyConfigWithPackage`: reads the system proxy
/// configuration and answers the `@vscode/os-proxy-resolver` config shape.
///
/// On macOS it runs `scutil --proxy`; on Windows it reads the per-user
/// IE/WinINET settings (`ProxyEnable`, `ProxyServer`, `ProxyOverride`,
/// `AutoConfigURL`, `AutoDetect`) from the registry.
///
/// # Errors
///
/// Returns `Err` when `scutil` fails or this host is neither macOS nor
/// Windows.
pub fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Output = super::Scutil_Proxy_Output::Fn()?;

		let Fields = super::Scutil_Proxy_Fields::Fn(&Output);

		let Flag = |Key:&str| Fields.get(Key).is_some_and(|Each| Each == "1");

		let Endpoint = |Host_Key:&str, Port_Key:&str, Enable_Key:&str| {
			match Flag(Enable_Key) {
				true => {
					json!({
						"enabled": true,
						"host": Fields.get(Host_Key).cloned().unwrap_or_default(),
						"port": Fields.get(Port_Key).and_then(|Each| Each.parse::<u16>().ok()).unwrap_or(0),
					})
				},

				false => json!({ "enabled": false }),
			}
		};

		Ok(json!({
			"autoDetect": Flag("ProxyAutoDiscoveryEnable"),
			"configuredPac": { "enabled": Flag("ProxyAutoConfigEnable") },
			"environment": {},
			"pac": match Flag("ProxyAutoConfigEnable") {
				true => json!({ "content": null, "url": Fields.get("ProxyAutoConfigURLString").cloned().unwrap_or_default() }),
				false => Value::Null,
			},
			"platform": {
				"http": Endpoint("HTTPProxy", "HTTPPort", "HTTPEnable"),
				"https": Endpoint("HTTPSProxy", "HTTPSPort", "HTTPSEnable"),
				"pac": { "enabled": Flag("ProxyAutoConfigEnable") },
				"socks": Endpoint("SOCKSProxy", "SOCKSPort", "SOCKSEnable"),
			},
			"staticRules": [],
			"wpadDNS": {},
			"wpadDhcp": {},
		}))
	}

	#[cfg(target_os = "windows")]
	{
		let Rows = super::Reg_Query_Key::Fn(
			"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet \
			 Settings",
		)
		.unwrap_or_default();

		let Settings = super::Windows_Proxy_Settings::Settings_From_Rows(&Rows);

		Ok(super::Windows_Proxy_Settings::Config(&Settings))
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	{
		Err(String::from(
			"nativeHost:readProxyConfigWithPackage is only supported on macOS \
			 and Windows",
		))
	}
}

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };
