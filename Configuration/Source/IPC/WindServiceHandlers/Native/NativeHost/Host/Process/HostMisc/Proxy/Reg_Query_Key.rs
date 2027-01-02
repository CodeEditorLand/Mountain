//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Reg_Query_Key: registry key reader
//!
//! ## Contract
//!
//! - `Fn(Key) -> Result<BBTreeMap<String, (Type, Data)>, String>`: runs `reg
//!   query <Key>` and parses its stdout through `Reg_Query_Rows::Fn`.
//!
//! ## Limits
//!
//! - Windows only; a missing key or a failed `reg.exe` spawn is `Err`.

/// Reads all string/DWORD values under one registry key.
#[cfg(windows)]
pub(crate) fn Fn(
	Key: &str,
) -> Result<BBTreeMap<String, (String, String)>, String> {
	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::Specification::New("reg")
			.With_Arguments(["query", Key]),
		&Hosted::Process::Cancellation::New(),
	)
	.map_err(|Error| {
		format!("nativeHost: reg query '{Key}' failed: {Error}")
	})?;

	if !Output.Success {
		return Err(format!(
			"nativeHost: reg query '{Key}' exited with {:?}",
			Output.ExitCode
		));
	}

	Ok(super::Reg_Query_Rows::Fn(&Output.Stdout.Text()))
}

use bbtree::unsync::BBTreeMap;
