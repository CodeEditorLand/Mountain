//! # Legend: legend leaves
//!
//! ## Contract
//!
//! - Declares the `Legend` leaves: `CanonicalLegend`,
//!   `CanonicalTokenModifiers`, `CanonicalTokenTypes`, `GlobalExtendedLegend`,
//!   `LegendOf`, `LegendStrings`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// CanonicalLegend.
pub mod CanonicalLegend;

/// CanonicalTokenModifiers.
pub mod CanonicalTokenModifiers;

/// CanonicalTokenTypes.
pub mod CanonicalTokenTypes;

/// GlobalExtendedLegend.
pub mod GlobalExtendedLegend;

/// LegendOf.
pub mod LegendOf;

/// LegendStrings.
pub mod LegendStrings;
