//! # LibraryMountain::ExtensionManagement::Gallery::Test: gallery tests
//!
//! ## Contract
//!
//! - Declares the gallery test leaves.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each test.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[cfg(test)]
mod RejectsUnsafeSegments;

#[cfg(test)]
mod ComparesVersionsInSemverOrder;

#[cfg(test)]
mod PrefersRequestedPlatformThenUniversal;

#[cfg(test)]
mod ReadsEnvelopeOptions;

#[cfg(test)]
mod SelectsPlatformAssetThenUniversalFallback;

#[cfg(test)]
mod CarriesPreReleaseFlags;

#[cfg(test)]
mod ExtractsSearchFilters;
