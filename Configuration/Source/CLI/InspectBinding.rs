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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn absent_pair_is_none_and_empty_uses_default_port() {
		assert_eq!(Parse(None, None).unwrap(), None);

		assert_eq!(
			Parse(Some(""), None).unwrap(),
			Some(CLIInspectBindingRow { Port:DEFAULT_PORT, Break:false })
		);
	}

	#[test]
	fn break_flag_wins_and_bad_ports_refuse() {
		assert_eq!(
			Parse(Some("9333"), Some("")).unwrap(),
			Some(CLIInspectBindingRow { Port:DEFAULT_PORT, Break:true })
		);

		assert_eq!(
			Parse(None, Some("9333")).unwrap(),
			Some(CLIInspectBindingRow { Port:9333, Break:true })
		);

		assert!(Parse(Some("not-a-port"), None).is_err());

		assert!(Parse(Some("0"), None).is_err());
	}
}
