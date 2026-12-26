//! # LibraryMountain::Route::Dimension::ExtensionHost::Enum: extension-host values

/// Extension-host values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// Vanilla `extensionHostProcess.js` forked by the vanilla server.
	ServerNode,

	/// Vanilla `extensionHostProcess.js` spawned by the Cocoon shim.
	CocoonNode,

	/// Cocoon shim imports the vanilla extension host in-process.
	CocoonInProcess,

	/// Grove WASM extension host (optional, parity unfinished).
	GroveWASM,

	/// `extensionHostWorker.js` (web extensions only).
	WebWorker,

	/// No extension host.
	None,
}
