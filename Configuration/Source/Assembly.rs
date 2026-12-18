//! # Mountain::Assembly: the Mountain Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Mountain: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Mountain into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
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
