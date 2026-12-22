//! # LibraryMountain::Assembly: the Mountain Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!` declares the `Mountain` assembly: ten
//!   materials, requires `clock` and `filesystem`, provides `editor-host`.
//! - `MUST` keep every material's `Operation` inside its `Division`: the macro
//!   asserts it at compile time.
//! - Refuses a duplicate material or key edge when the graph is folded
//!   (mechanism: `Graph() -> Result<Connective, String>`).
//!
//! ## Limits
//!
//! - Does not implement a material: it names the Division/Operation pair and
//!   leaves the body to the material's context.
//!
//! Because: naming the materials here lets the backplane fold Mountain into the
//! same graph as every other Element.

Compositional::Element_Assembly! {
	Name: "Mountain",

	Materials: [
		("IPC", Exchange, "Route", "message", "channel"),

		("ApplicationState", Continuity, "Replicate", "state", "snapshot"),

		("Environment", Formation, "Resolve", "name", "value"),

		("RunTime", Motion, "Invoke", "call", "result"),

		("RPC", Exchange, "Deliver", "request", "response"),

		("ProcessManagement", Motion, "Invoke", "command", "process"),

		("FileSystem", Archive, "Index", "path", "entry"),

		("ExtensionManagement", Formation, "Bind", "parts", "extension"),

		("Editor", Notation, "Encode", "document", "text"),

		("Workspace", Archive, "Index", "root", "workspace")
	],

	Requires: ["clock", "filesystem"],

	Provides: ["editor-host"],
}
