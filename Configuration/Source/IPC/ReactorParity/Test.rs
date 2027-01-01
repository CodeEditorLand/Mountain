//! # LibraryMountain::IPC::ReactorParity::Test: generative parity catalog tests
//!
//! Leaves: `CatalogCoversGeneratedRows`, `CompatibleResolution`, `DiscardRule`,
//! `StrictParityReport`, `SummaryCounts`, `UnknownEndpoint`,
//! `UnifiesWithCanonicalSchema` (`ReactorSchema`) and the `Support` helpers.

mod CatalogCoversGeneratedRows;

mod CompatibleResolution;

mod DiscardRule;

mod IntegrationWithSchemaAndConformance;

mod RuntimeObservesDecisions;

mod StrictParityReport;

mod SummaryCounts;

mod Support;

mod UnknownEndpoint;

#[cfg(feature = "ReactorSchema")]
mod UnifiesWithCanonicalSchema;
