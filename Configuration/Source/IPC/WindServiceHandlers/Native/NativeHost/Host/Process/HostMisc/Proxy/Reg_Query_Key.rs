//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Reg_Query_Key: registry key reader
//!
//! ## Contract
//!
//! - `Fn(Key) -> Result<BTreeMap<String, (Type, Data)>, String>`: runs `reg
//!   query <Key>` and parses its stdout through `Reg_Query_Rows::Fn`.
//!
//! ## Limits
//!
//! - Windows only; a missing key or a failed `reg.exe` spawn is `Err`.

/// Reads all string/DWORD values under one registry key.
#[cfg(windows)]
pub(crate) fn Fn(
	Key:&str,
) -> Result<std::collections::BTreeMap<String, (String, String)>, String> {

	let Output = crate::ProcessManagement::HiddenCommand::Std("reg")
		.args(["query", Key])
		.output()
		.map_err(|Error| {
			format!("nativeHost: reg query '{Key}' failed: {Error}")
		})?;

	if !Output.status.success() {
		return Err(format!(
			"nativeHost: reg query '{Key}' exited with {}",

			Output.status
		));
	}

	Ok(super::Reg_Query_Rows::Fn(&String::from_utf8_lossy(&Output.stdout)))
}
