//! # CLI::InspectBinding: parse the extension-host inspect flags
//!
//! ## Contract
//!
//! - `Struct`: the bound `Port` and whether the extension host pauses on start
//!   (`Break`) for an `--InspectExtensions` / `--InspectBreakExtensions` launch.
//! - `Parse(<Inspect>, <InspectBreak>) -> Result<Option<Struct>, String>`:
//!   refuses neither when both are absent; a present empty value or the
//!   documented default port uses `5870`; a non-numeric or zero port is refused;
//!   the break flag wins when both are supplied, matching VS Code's
//!   `parseDebugParams`.
//!
//! ## Limits
//!
//! - Does not spawn or attach to the extension host; the Cocoon launch owner
//!   turns the binding into Node's `--inspect`/`--inspect-brk` argument.
//! - Does not model `--extensionEnvironment` or `--debugId`.

/// Default extension-host inspector port (VS Code's built development default).
pub const DEFAULT_PORT:u16 = 5870;

/// One extension-host inspector binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CLIInspectBindingRow {
	/// TCP port the extension host publishes its inspector on.
	pub Port:u16,

	/// Whether the extension host pauses before user code runs.
	pub Break:bool,
}

/// Parses the inspect flag pair into one binding, or `None` when neither is set.
///
/// # Errors
///
/// Returns an error string when a present port text is not a non-zero `u16`.
pub fn Parse(
	Inspect:Option<&str>,

	InspectBreak:Option<&str>,
) -> Result<Option<CLIInspectBindingRow>, String> {
	let Break = InspectBreak.is_some();

	let Some(Text) = InspectBreak.or(Inspect) else {
		return Ok(None);
	};

	let Trimmed = Text.trim();

	let Port = if Trimmed.is_empty() {
		DEFAULT_PORT
	} else {
		Trimmed.parse::<u16>().map_err(|_| {
			format!(
				"--InspectExtensions / --InspectBreakExtensions expects a TCP port (got `{Text}`)"
			)
		})?
	};

	if Port == 0 {
		return Err(String::from(
			"--InspectExtensions / --InspectBreakExtensions expects a non-zero TCP port",
		));
	}

	Ok(Some(CLIInspectBindingRow { Port, Break }))
}
