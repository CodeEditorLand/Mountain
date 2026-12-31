//! # LibraryMountain::Wiring::Topology::Connections: every wiring graph edge

/// Every typed edge declared by the `$executeCommand` wiring graph, projected from the canonical
/// `Row<WiringEdgeKind>` rows.
pub fn Fn() -> Vec<Connection> { crate::Wiring::Descriptor::Vocabulary_Connections() }

use Compositional::Graph::Structure::Connection::StructureConnection as Connection;
