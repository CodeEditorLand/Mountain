//! # LibraryMountain::Wiring::Topology::Nodes: every wiring graph node

/// Every node declared by the `$executeCommand` wiring graph, projected from the canonical
/// `Row<WiringNodeKind>` rows.
pub fn Fn() -> Vec<Node> { crate::Wiring::Descriptor::Vocabulary_Nodes() }

use Compositional::Graph::Vocabulary::Node::VocabularyNode as Node;
