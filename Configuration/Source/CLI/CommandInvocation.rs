//! # CLI::CommandInvocation: one workbench command requested from the CLI
//!
//! ## Contract
//!
//! - `Struct`: the workbench command `ID` and its `Arguments` as validated JSON
//!   texts (the CLI validates each `--CommandArgument` before it reaches the
//!   queue and the deep-link router parses the texts back to JSON values).
//! - `MUST` keep `Arguments` as owned strings so the type stays comparable and
//!   cloneable in the deep-link target queue (mechanism: `Vec<String>`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `Binary::Host::DeepLink::Route` emits the
//!   `sky://command/execute` payload.

/// One workbench command invocation requested on the command line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CLICommandInvocationRow {
	/// Workbench command identifier (`workbench.action.closeAllEditors`, ...).
	pub ID: String,

	/// JSON texts of the command arguments, in argv order.
	pub Arguments: Vec<String>,
}
