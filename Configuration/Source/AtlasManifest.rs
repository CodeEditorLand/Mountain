//! # LibraryMountain::AtlasManifest: the Wiring graph's Atlas nodes
//!
//! ## Contract
//!
//! - `NODES`: `Composite::Atlas::Node::Text` lines for the `Mountain.Wiring`
//!   graph: nine nodes and fifteen edges matching `Wiring::Nodes()` and
//!   `Wiring::Connections()`.
//! - `MUST` stay equal to the wiring graph; the `Wiring` test compares node
//!   kinds/names and edge count.
//!
//! ## Limits
//!
//! - A declaration only: Exchange scans the constant into the Atlas; runtime
//!   dispatch does not read it.
//! - The parent is the `Wiring.rs` file node so the semantic graph connects to
//!   its source; the manifest file itself is the `manifest` attribute.

/// The Atlas nodes of the Mountain `$executeCommand` wiring graph.
pub const NODES:&str = r#"Mountain.Wiring|Wiring|Land/Element/Mountain/Configuration/Source/Wiring.rs|manifest=Land/Element/Mountain/Configuration/Source/AtlasManifest.rs,owner=Mountain,version=0.1
Mountain.Wiring.Node.Tile|invocation|Mountain.Wiring|Name=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand
Mountain.Wiring.Node.Family|operation|Mountain.Wiring|Name=Mountain.RPC.Family.Resolve
Mountain.Wiring.Node.Dispatcher|operation|Mountain.Wiring|Name=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Node.Gaps|binding|Mountain.Wiring|Name=Generated.RPC.GAPS
Mountain.Wiring.Node.Handlers|binding|Mountain.Wiring|Name=Generated.RPC.HANDLERS
Mountain.Wiring.Node.Methods|binding|Mountain.Wiring|Name=Generated.RPC.METHODS
Mountain.Wiring.Node.Dispatch|binding|Mountain.Wiring|Name=Generated.RPC.DISPATCH
Mountain.Wiring.Node.Contract|capability|Mountain.Wiring|Name=Generated.Index.Contract.Surface
Mountain.Wiring.Node.Gate|guard|Mountain.Wiring|Name=Water_Generated
Mountain.Wiring.Edge.01|Edge|Mountain.Wiring|From=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand,Kind=Uses,To=Mountain.RPC.Family.Resolve
Mountain.Wiring.Edge.02|Edge|Mountain.Wiring|From=Mountain.RPC.Family.Resolve,Kind=Uses,To=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Edge.03|Edge|Mountain.Wiring|From=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand,Kind=Binds,To=Generated.Index.Contract.Surface
Mountain.Wiring.Edge.04|Edge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.GAPS
Mountain.Wiring.Edge.05|Edge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.HANDLERS
Mountain.Wiring.Edge.06|Edge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.METHODS
Mountain.Wiring.Edge.07|Edge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.DISPATCH
Mountain.Wiring.Edge.08|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand
Mountain.Wiring.Edge.09|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Mountain.RPC.Family.Resolve
Mountain.Wiring.Edge.10|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Edge.11|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Generated.RPC.GAPS
Mountain.Wiring.Edge.12|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Generated.RPC.HANDLERS
Mountain.Wiring.Edge.13|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Generated.RPC.METHODS
Mountain.Wiring.Edge.14|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Generated.RPC.DISPATCH
Mountain.Wiring.Edge.15|Edge|Mountain.Wiring|From=Water_Generated,Kind=Guards,To=Generated.Index.Contract.Surface
"#;
