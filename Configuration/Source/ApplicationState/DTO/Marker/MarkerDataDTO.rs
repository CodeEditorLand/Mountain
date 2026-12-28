//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO: diagnostic marker
//!
//! ## Contract
//!
//! - `Struct` is Common's diagnostic marker contract
//!   (`Common::Contract::Diagnostic::DTO::MarkerData::Struct`), re-exported at
//!   Mountain's established module path. The one implementation owns `New`,
//!   `ValidatePosition`, `SetSource`, `GetSeverity`, `Error` and `Warning`;
//!   Mountain does not declare a second marker struct.
//! - `New(<Severity>, <Message>, <StartLineNumber>, <StartColumn>,
//!   <EndLineNumber>, <EndColumn>) -> Result<Struct, String>`: constructs a
//!   marker with 1-based start/end positions and no source, code, model
//!   version, related information, tags or origin.
//! - `ValidatePosition() -> Result<(), String>`: checks that start precedes
//!   end, and on one line start column precedes end column.
//! - `SetSource(<Source>) -> Result<(), String>`: sets `Source` within 256
//!   bytes.
//! - `GetSeverity() -> Option<MarkerSeverity>`: maps 8/4/2/1 to
//!   `Error`/`Warning`/`Information`/`Hint`, otherwise `None`.
//! - `Error(<Message>, <LineNumber>, <Column>)` and `Warning(...) -> Struct`:
//!   build single-position markers.
//! - `MUST` keep `IMarkerData`-compatible camelCase fields with 1-based
//!   positions.
//! - Refuses severity 0 or above 8, a message over 10,000 bytes, a source over
//!   256 bytes, and an inverted position (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `New` accepts severities 3, 5, 6 and 7 even though its error text names
//!   only 1, 2, 4 and 8; `GetSeverity` returns `None` for them.
//!
//! Because: the marker wire shape and its validation are shared across
//! Elements, so Common owns them and Mountain only re-exports the type.

#[cfg(test)]
mod Test;

pub use Common::Contract::Diagnostic::DTO::MarkerData::Struct;
