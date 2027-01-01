//! # CLI::InspectBinding: parse the child-process inspect flags
//!
//! ## Contract
//!
//! - `Struct`: the bound `Port` and whether the child process pauses on start
//!   (`Break`) for one inspect flag pair.
//! - `Parse(<Inspect>, <InspectBreak>) -> Result<Option<Struct>, String>`: the
//!   extension-host pair (`--InspectExtensions` / `--InspectBreakExtensions`).
//!   Refuses neither when both are absent; a present empty value or the
//!   documented default port uses `5870`; a non-numeric or zero port is
//!   refused; the break flag wins when both are supplied, matching VS Code's
//!   `parseDebugParams`.
//! - `ProcessInspectKind`: the other upstream child processes that take an
//!   inspect pair (`PtyHost` 5877, `AgentHost` 5878, `SharedProcess` 5879),
//!   each with the same shape as the extension host.
//! - `Parse_Process(Process, <Inspect>, <InspectBreak>)`: parses one process
//!   pair against that process's upstream default port through the same
//!   `DebugParams` owner `Parse` uses.
//! - `DebugParams(<Inspect>, <InspectBreak>, <DefaultPort>, <FlagLabel>) ->
//!   Result<Option<Struct>, String>`: the one implementation of upstream
//!   `parseDebugParams` both entry points call: break wins, an empty value
//!   takes the default port, a non-numeric or zero port is refused.
//!
//! ## Limits
//!
//! - Does not spawn or attach to the child process; the launch owners turn a
//!   binding into Node's `--inspect`/`--inspect-brk` argument.
//! - `--extensionEnvironment` and `--debugId` are not ports;
//!   `CLI::LaunchOverrides` carries them beside the bindings.

/// Default extension-host inspector port (VS Code's built development default).
pub const DEFAULT_PORT: u16 = 5870;

/// One child-process inspector binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CLIInspectBindingRow {
	/// TCP port the child process publishes its inspector on.
	pub Port: u16,

	/// Whether the child process pauses before user code runs.
	pub Break: bool,
}

/// The upstream child processes that take an inspect flag pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessInspectKind {
	/// `--inspect-ptyhost` / `--inspect-brk-ptyhost` (upstream default 5877).
	PtyHost,

	/// `--inspect-agenthost` / `--inspect-brk-agenthost` (upstream default
	/// 5878).
	AgentHost,

	/// `--inspect-sharedprocess` / `--inspect-brk-sharedprocess` (upstream
	/// default 5879).
	SharedProcess,
}

impl ProcessInspectKind {
	/// The upstream default port (`parseExtensionHostDebugPort` in
	/// `common/environmentService.ts` uses `5870` for every built launch).
	pub fn Default_Port(self) -> u16 {
		match self {
			Self::PtyHost => 5877,

			Self::AgentHost => 5878,

			Self::SharedProcess => 5879,
		}
	}

	/// The flag spelling used in refusal messages.
	pub fn Flag(self) -> &'static str {
		match self {
			Self::PtyHost => "--inspect-ptyhost / --inspect-brk-ptyhost",

			Self::AgentHost => "--inspect-agenthost / --inspect-brk-agenthost",

			Self::SharedProcess => {
				"--inspect-sharedprocess / --inspect-brk-sharedprocess"
			},
		}
	}
}

/// Parses one inspect flag pair into a binding, or `None` when neither is set.
///
/// # Errors
///
/// Returns an error string when a present port text is not a non-zero `u16`.
pub fn Parse(
	Inspect: Option<&str>,

	InspectBreak: Option<&str>,
) -> Result<Option<CLIInspectBindingRow>, String> {
	DebugParams(
		Inspect,
		InspectBreak,
		DEFAULT_PORT,
		"--InspectExtensions / --InspectBreakExtensions",
	)
}

/// Parses one other child-process inspect pair against that process's default
/// port.
///
/// # Errors
///
/// Returns an error string when a present port text is not a non-zero `u16`.
pub fn Parse_Process(
	Process: ProcessInspectKind,

	Inspect: Option<&str>,

	InspectBreak: Option<&str>,
) -> Result<Option<CLIInspectBindingRow>, String> {
	DebugParams(Inspect, InspectBreak, Process.Default_Port(), Process.Flag())
}

/// Upstream `parseDebugParams`: break wins, an empty value takes the default
/// port, a non-numeric or zero port is refused.
///
/// # Errors
///
/// Returns an error string naming `FlagLabel` when the present port text is not
/// a non-zero `u16`.
pub fn DebugParams(
	Inspect: Option<&str>,

	InspectBreak: Option<&str>,

	DefaultPort: u16,

	FlagLabel: &str,
) -> Result<Option<CLIInspectBindingRow>, String> {
	let Break = InspectBreak.is_some();

	let Some(Text) = InspectBreak.or(Inspect) else {
		return Ok(None);
	};

	let Trimmed = Text.trim();

	let Port = if Trimmed.is_empty() {
		DefaultPort
	} else {
		Trimmed.parse::<u16>().map_err(|_| {
			format!("{FlagLabel} expects a TCP port (got `{Text}`)")
		})?
	};

	if Port == 0 {
		return Err(format!("{FlagLabel} expects a non-zero TCP port"));
	}

	Ok(Some(CLIInspectBindingRow { Port, Break }))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn absent_pair_is_none_and_empty_uses_default_port() {
		assert_eq!(Parse(None, None).unwrap(), None);

		assert_eq!(
			Parse(Some(""), None).unwrap(),
			Some(CLIInspectBindingRow { Port: DEFAULT_PORT, Break: false })
		);
	}

	#[test]
	fn break_flag_wins_and_bad_ports_refuse() {
		assert_eq!(
			Parse(Some("9333"), Some("")).unwrap(),
			Some(CLIInspectBindingRow { Port: DEFAULT_PORT, Break: true })
		);

		assert_eq!(
			Parse(None, Some("9333")).unwrap(),
			Some(CLIInspectBindingRow { Port: 9333, Break: true })
		);

		assert!(Parse(Some("not-a-port"), None).is_err());

		assert!(Parse(Some("0"), None).is_err());
	}

	#[test]
	fn child_process_pairs_use_their_own_upstream_default_ports() {
		assert_eq!(
			Parse_Process(ProcessInspectKind::PtyHost, Some(""), None).unwrap(),
			Some(CLIInspectBindingRow { Port: 5877, Break: false })
		);

		assert_eq!(
			Parse_Process(ProcessInspectKind::AgentHost, None, Some("9333"))
				.unwrap(),
			Some(CLIInspectBindingRow { Port: 9333, Break: true })
		);

		assert_eq!(
			Parse_Process(ProcessInspectKind::SharedProcess, Some(""), None)
				.unwrap(),
			Some(CLIInspectBindingRow { Port: 5879, Break: false })
		);

		assert_eq!(
			Parse_Process(ProcessInspectKind::AgentHost, None, None).unwrap(),
			None
		);
	}
}
