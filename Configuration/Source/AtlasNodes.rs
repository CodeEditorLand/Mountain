//! # LibraryMountain::AtlasNodes: the Wiring graph's Atlas nodes
//!
//! ## Contract
//!
//! - `NODES`: `Composite::Structure::Atlas::Node::Struct::Text` lines for the
//!   `Mountain.Wiring` graph: nine nodes and fifteen edges matching
//!   `Wiring::Topology::Nodes::Fn()` and `Wiring::Topology::Connections::Fn()`.
//! - `NODES` is the checked-in projection of `Wiring::Descriptor::Atlas_Text()`
//!   (the canonical `Row<WiringNodeKind>`/`Row<WiringEdgeKind>` rows);
//!   `Expected_Text()` exposes the canonical projection and the `Wiring` test
//!   asserts `NODES == Expected_Text()` plus node kinds/names and edge count
//!   against the folded graph.
//!
//! ## Limits
//!
//! - A declaration only: Exchange scans the constant into the Atlas; runtime
//!   dispatch does not read it.
//! - The parent is the `Wiring.rs` file node so the semantic graph connects to
//!   its source; the node file itself is the `nodes` attribute.

/// The canonical Atlas node projection of the Mountain `$executeCommand` wiring
/// graph.
pub fn Expected_Text() -> String { crate::Wiring::Descriptor::Atlas_Text() }

/// The Atlas nodes of the Mountain `$executeCommand` wiring graph.
pub const NODES: &str = r#"Mountain.Wiring|Wiring|Land/Element/Mountain/Configuration/Source/Wiring.rs|nodes=Land/Element/Mountain/Configuration/Source/AtlasNodes.rs,owner=Mountain,version=0.1
Mountain.Wiring.Node.Tile|GraphNode|Mountain.Wiring|GraphKind=invocation,Name=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand
Mountain.Wiring.Node.Family|GraphNode|Mountain.Wiring|GraphKind=operation,Name=Mountain.RPC.Family.Resolve
Mountain.Wiring.Node.Dispatcher|GraphNode|Mountain.Wiring|GraphKind=operation,Name=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Node.Gaps|GraphNode|Mountain.Wiring|GraphKind=binding,Name=Generated.RPC.GAPS
Mountain.Wiring.Node.Handlers|GraphNode|Mountain.Wiring|GraphKind=binding,Name=Generated.RPC.HANDLERS
Mountain.Wiring.Node.Methods|GraphNode|Mountain.Wiring|GraphKind=binding,Name=Generated.RPC.METHODS
Mountain.Wiring.Node.Dispatch|GraphNode|Mountain.Wiring|GraphKind=binding,Name=Generated.RPC.DISPATCH
Mountain.Wiring.Node.Contract|GraphNode|Mountain.Wiring|GraphKind=capability,Name=Generated.Index.Contract.Surface
Mountain.Wiring.Node.Gate|GraphNode|Mountain.Wiring|GraphKind=guard,Name=Surface_Generated
Mountain.Wiring.Edge.01|GraphEdge|Mountain.Wiring|From=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand,Kind=Uses,To=Mountain.RPC.Family.Resolve
Mountain.Wiring.Edge.02|GraphEdge|Mountain.Wiring|From=Mountain.RPC.Family.Resolve,Kind=Uses,To=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Edge.03|GraphEdge|Mountain.Wiring|From=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand,Kind=Binds,To=Generated.Index.Contract.Surface
Mountain.Wiring.Edge.04|GraphEdge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.GAPS
Mountain.Wiring.Edge.05|GraphEdge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.HANDLERS
Mountain.Wiring.Edge.06|GraphEdge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.METHODS
Mountain.Wiring.Edge.07|GraphEdge|Mountain.Wiring|From=Mountain.RPC.Dispatch.Resolve_Method,Kind=Requires,To=Generated.RPC.DISPATCH
Mountain.Wiring.Edge.08|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand
Mountain.Wiring.Edge.09|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Mountain.RPC.Family.Resolve
Mountain.Wiring.Edge.10|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Mountain.RPC.Dispatch.Resolve_Method
Mountain.Wiring.Edge.11|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Generated.RPC.GAPS
Mountain.Wiring.Edge.12|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Generated.RPC.HANDLERS
Mountain.Wiring.Edge.13|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Generated.RPC.METHODS
Mountain.Wiring.Edge.14|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Generated.RPC.DISPATCH
Mountain.Wiring.Edge.15|GraphEdge|Mountain.Wiring|From=Surface_Generated,Kind=Guards,To=Generated.Index.Contract.Surface
"#;
