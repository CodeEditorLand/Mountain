//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Registration::ServiceProviders: service provider registration methods
//!
//! Router for the tunnel, canonical-URI, edit-session identity,
//! port-attributes, timeline and workspace-timeline registrations; each
//! child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod RegisterTunnelProvider;

pub mod RegisterCanonicalURIProvider;

pub mod RegisterEditSessionIdentityProvider;

pub mod RegisterPortAttributesProvider;

pub mod RegisterTimelineProvider;

pub mod RegisterWorkspaceTimelineProvider;
