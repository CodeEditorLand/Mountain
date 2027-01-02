//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::IsStockTerminalOwner: whether the stock renderer's `MainThreadTerminalService` owns terminal lifecycle and shell-integration notifications

/// Whether the stock renderer's `MainThreadTerminalService` owns terminal
/// lifecycle and shell-integration notifications.
///
/// The runtime gate input is `NativeExtensionHostRPC::IsActive()` (set by the
/// existing `cocoon:extensionHostMessage` relay when Wind installed the
/// native extension-host port); the generated `SurfaceDescriptor` owner gate
/// (`Admit_Owner`) confirms the stock `MainThreadTerminalService` row is the
/// admitted owner. Mountain's direct Cocoon sends are fallback-only and
/// suppressed while the stock renderer owns the flow, so the ext host receives
/// exactly one `$acceptTerminalOpened`/`$acceptTerminalClosed` sender and the
/// workbench instance id is never overwritten by Mountain's PTY id.
pub(crate) fn Fn() -> bool {
	crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive()
		&& crate::Generated_Transport_SurfaceDescriptor::Admit_Owner(
			"MainThreadProtocol:MainThreadTerminalServiceShape.$createTerminal",
			"StockRenderer",
		)
		.is_ok()
}
