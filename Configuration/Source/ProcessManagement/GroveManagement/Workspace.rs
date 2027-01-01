//! # LibraryMountain::ProcessManagement::GroveManagement::Workspace: Grove workspace events

/// Workspace activation events, panel restore and document seeding for Grove.
///
/// This module handles Grove-specific workspace initialization that mirrors
/// the Cocoon workspace module but adapts for the Grove WASM host.
pub fn ConstructGroveInitializationData(
    Environment: &std::sync::Arc<crate::Environment::MountainEnvironment::MountainEnvironment>,
) -> Result<crate::ProcessManagement::InitializationData::ExtensionHost::ExtensionHostInitializationData, String> {

    // Delegate to the shared initialization data construction
    // but with Grove-specific overrides
    crate::ProcessManagement::InitializationData::ExtensionHost::ConstructExtensionHostInitializationData::Fn(Environment).await
}
