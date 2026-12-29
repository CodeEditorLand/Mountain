//! # LibraryMountain::ProcessManagement::InitializationData::Test: unit tests
//!
//! ## Contract
//!
//! - Declares one test leaf per `InitializationData` behavior.
//!
//! ## Limits
//!
//! - Test-only module; compiled under `cfg(test)`.

#[cfg(test)]
mod ConfigurationModelNestsDottedKeysAndDerivesLeafKeys;

#[cfg(test)]
mod ConfigurationModelExtractsLanguageOverrides;

#[cfg(test)]
mod OverrideIdentifiersMatchesVanillaPattern;

#[cfg(test)]
mod BuildConfigurationInitDataEmitsVanillaScopesAndFolders;

#[cfg(test)]
mod BuildConfigurationInitDataEmptySettingsYieldEmptyModels;

#[cfg(test)]
mod SettingsCacheLayersMatchRawConfigurationInitData;

#[cfg(test)]
mod NewInstallMarkerJoinsGlobalStorageStorageJSON;

#[cfg(test)]
mod IsNewAppInstallAtTracksStorageMarker;

#[cfg(test)]
mod FirstSessionDateIsFixedSeed;
