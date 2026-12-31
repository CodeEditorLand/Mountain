//! # LibraryMountain::Wiring: the Mountain-local `$executeCommand` wiring graph
//!
//! ## Contract
//!
//! - Declares the `$executeCommand` call chain as a `Compositional::Graph`
//!   `Connective`: the `ExtHostRPC/MainThreadCommandsShape/$executeCommand`
//!   tile (`Invocation`), `RPC::Family::Resolve` and
//!   `RPC::Dispatch::Resolve_Method` (`Operation`), the generated
//!   `Generated::RPC` tables `GAPS`/`HANDLERS`/`METHODS`/`DISPATCH`
//!   (`Binding`), the generated `Surface::Projection::Contract::Surface`
//!   (`Capability`) and the `Surface_Generated` feature gate (`Guard`).
//! - `Topology::Nodes::Fn()` and `Topology::Connections::Fn()` return the
//!   declared rows; `Topology::Graph::Fn()` folds them through
//!   `Connective::Fold` (dedup, sorted, acyclic, digest) and validates every
//!   endpoint.
//! - `Topology::Impact::Fn(Graph, Node)` returns the node and every node that
//!   transitively depends on it, sorted by canonical key; a `Guards` edge makes
//!   the guarded node depend on the guard, every other edge makes the source
//!   depend on the destination, and an absent node has no impact.
//! - Edge kinds: the tile `Uses` the family, the family `Uses` dispatch,
//!   dispatch `Requires` every generated table, the tile `Binds` the generated
//!   `Surface` contract, and the `Surface_Generated` guard `Guards` the tile,
//!   both operations, every table and the contract.
//! - `MUST` stay a declaration over existing `Compositional::Graph` types; it
//!   changes no runtime dispatch behavior.
//!
//! ## Limits
//!
//! - Prototype only: the graph is a checked-in declaration, not an interpreter,
//!   and no runtime code reads it.
//! - Node names use `.` separators because `Node::Check` refuses `:` and `|`.
//! - Compiled only with `Surface_Generated`, the gate of the chain it declares.
//!
//! - `Descriptor` owns the canonical
//!   `Row<WiringNodeKind>`/`Row<WiringEdgeKind>` rows (`NODES`/`EDGES` typed
//!   bodies, `Nodes()`/`Edges()` rows, `Vocabulary_Nodes()`/
//!   `Vocabulary_Connections()` projection to the shared Compositional graph
//!   vocabulary and `Atlas_Text()` for `AtlasNodes::NODES`); `Constants`
//!   re-exports the node names and `Topology` projects the canonical rows.
//!
//! ## Hierarchy
//!
//! - `Descriptor`: canonical wiring node/edge Container rows and projections.
//! - `Constants`: `Tile` identity constants and `Graph` node names.
//! - `Node`: the nine node constructors.
//! - `Topology`: `Nodes`, `Connections`, `Graph`, `Impact`.

pub mod Constants;

pub mod Descriptor;

pub mod Node;

pub mod Topology;
