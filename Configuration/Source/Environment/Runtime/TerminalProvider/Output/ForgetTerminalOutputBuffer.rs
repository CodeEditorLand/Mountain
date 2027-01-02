//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::ForgetTerminalOutputBuffer: `ReactorTerminal` mode: drops the terminal's whole replay entry (ring and started flag) when the shell exits

/// `ReactorTerminal` mode: drops the terminal's whole replay entry (ring and
/// started flag) when the shell exits. Unlike `RemoveTerminalOutputBuffer`,
/// which preserves `started` across `clearBuffer`, a forgotten id starts fresh
/// if it is ever reused.
pub(crate) async fn Fn(TerminalID: u64) {
	super::ReplayRouter::Forget(TerminalID).await;
}
