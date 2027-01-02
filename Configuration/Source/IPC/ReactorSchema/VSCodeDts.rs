//! # LibraryMountain::IPC::ReactorSchema::VSCodeDts: descriptors projected from canonical d.ts surface rows
//!
//! ## Contract
//!
//! - Every `VSCodeAPI` family row of the canonical generated
//!   `SurfaceDescriptor` projection (Maintain
//!   `DeriveTransport`/`CodegenTransport`) is projected through the single
//!   `super::Projection::From_SurfaceDescriptor` owner: id = `namespace.name`
//!   (overload index suffix removed), plane `RendererExtHost`, mechanism
//!   `VSCodeAPI`, no signature, contract `Contract::Event()` when the name
//!   starts with `onDid` and the conservative unknown contract otherwise, empty
//!   provider, source `vscode.d.ts`, no capability or fallback.
//! - Duplicate overload rows collapse to the first projection; a later
//!   `VSCodeAPI` signature enrichment updates the same endpoint.
//! - No separate embedded dts pair table is read: the generated canonical
//!   `SurfaceDescriptor` rows are the single projection input.
//!
//! ## Limits
//!
//! - Members without an overload signature in the typed API rows stay
//!   signature-less here.

/// Register every canonical d.ts surface row into `Into` (first id wins).
pub fn Collect(Into: &mut BBTreeMap<String, Descriptor>) {
	for Row in
		crate::Generated_Transport_SurfaceDescriptor::By_Family("VSCodeAPI")
	{
		if let Some(Descriptor) = From_SurfaceDescriptor(&Row) {
			Merge(Into, Descriptor);
		}
	}
}

use Reactor::Schema::Descriptor::Descriptor;
use bbtree::unsync::BBTreeMap;

use super::{Merge::Merge, Projection::From_SurfaceDescriptor};
