//! # LibraryMountain::Route: the build-organization Route record and route branches
//!
//! ## Contract
//!
//! - Dimensions (`Dimension`): `Shell` (`Tauri`, `Browser`, `Node`,
//!   `Electron`), `Workbench` (`Server`, `Static`, `Bundled`, `Sky`,
//!   `Embedded`, `RemoteWeb`, `Desktop`, `None`), `ExtensionHost`
//!   (`ServerNode`, `CocoonNode`, `CocoonInProcess`, `GroveWASM`, `WebWorker`,
//!   `None`), `Transport` (`ServerWS`, `TauriIPC`, `TauriChannel`,
//!   `TauriEvents`, `WebSocketDirect`, `VinegRPC`, `VinegRPCWeb`,
//!   `ElectronIPC`, `None`) and `Compile` (list of Rest/Sky flavours).
//! - `Record::Struct` is the resolved route record: `Route` (preset name), the
//!   four dimensions and `Compile`.
//! - `Lookup::Preset::Fn(Name) -> Option<Record::Struct>`: the named route
//!   presets (R1-R5, R7, R12/R20, R21/R23/R30/R31/R33/R38/R40/R43 families).
//! - `Lookup::Profile_Route::Fn(Profile) -> Option<Record::Struct>` and
//!   `Lookup::Overlay_Route::Fn(Overlay) -> Option<Record::Struct>`: every
//!   existing build profile and `.env.Land.*` overlay is preserved as a mapping
//!   onto a preset (tier-only overlays return `None` and keep the route
//!   unchanged); no configuration is discarded.
//! - Source Of Truth: `Table::Presets::Const`, `Table::Profiles::Const` and
//!   `Table::Overlays::Const` re-export the one authored tables in
//!   `Common::Domain::Route`; Mountain keeps no parallel literal copy. The
//!   profile and overlay lookups derive their rows from the Water-generated
//!   `Generated::Index::Route::ROUTES` table (`Kind: "Profile"` and `Kind:
//!   "Overlay"`) when `Water_Generated` is on; the Common rows are the
//!   `--no-default-features` fallback and the tuple record Maintain's
//!   `Build::Route::Tables` parses. `Test/RouteGenerated.rs` pins both against
//!   the generated rows. `Presets::Const` (23) is authored in Common: Water
//!   emits named rows only for `R1`/`R2`/`R3`/`R42` and its Combination grid
//!   omits `Embedded` and `RemoteWeb`, so the 23 named presets have no
//!   generated source.
//! - `Resolution::From_Pairs::Fn(Values) -> Result<Record::Struct, String>` /
//!   `Resolution::From_Env::Fn()`: start from `LandRoute` (preset) or
//!   `LandProfile` (profile mapping), default `Sidecar`, then apply
//!   `LandShell`, `LandWorkbench`, `LandExtensionHost`, `LandTransport`,
//!   `LandCompile` (comma separated) overrides; an unknown value refuses with
//!   `Invalid_Route: <Field>=<value>: ...` naming the field.
//! - `Resolution::Validate::Fn(Route) -> Result<(), String>`: checks the
//!   Route-Matrix invariants and refuses an invalid combination naming the
//!   field.
//! - `Resolution::Resolve::Fn() -> Result<Record::Struct, String>`: `From_Env`
//!   + `Validate`.
//! - Branches (`Branch`): `Server_Branch` (`Workbench=Server`),
//!   `Embedded_Branch` (`Workbench=Embedded`), `Spawns_Cocoon` (`ExtensionHost`
//!   is `CocoonNode` or `CocoonInProcess`), `Extension_Host_Available`
//!   (`GroveWASM` has no runnable Grove host launch path, so it is
//!   experimental/unavailable; every other extension host keeps its path),
//!   `Uses_Shims` (`Workbench` is `Static`, `Sky`, `Bundled` or `Embedded`;
//!   `Server`/`RemoteWeb`/`None` skip the Wind/Sky shims), `Uses_Localhost`
//!   (`Workbench` is not `Embedded`), `Opens_Window`, `Uses_Channel_Server`,
//!   `Uses_gRPC_Renderer` and `Initial_URL(Route, LocalhostURL, ServerURL,
//!   Query)`.
//! - `URL::Dev_URL::Fn() -> String`: reads `LandDevURL` (trimmed, empty when
//!   unset); `URL::Initial_URL::Fn` returns `<LandDevURL>/` (or
//!   `<LandDevURL>/?<Query>` when `Query` is non-empty) before delegating to
//!   `URL::Initial_URL_With::Fn` whenever `LandDevURL` is set, bypassing the
//!   localhost plugin's embedded asset map. `Initial_URL_With` keeps its
//!   signature and existing `RemoteWeb`/`Server`/`Embedded`/localhost behaviour
//!   unchanged.
//! - `MUST NOT` duplicate the dimension spellings: every consumer reads
//!   `Route::Record::Struct` resolved once at boot.
//!
//! ## Limits
//!
//! - Does not spawn processes or read files: `Binary::Main` /
//!   `ProcessManagement::ServerManagement` own the side effects.
//! - Does not validate that the Rest tree or Cocoon bundle exists.
//! - `From_Env` reads only the `Land*` route keys; tier knobs stay in their own
//!   env surface.
//! - Legacy route values (`Electron` shell, `Desktop` workbench, `ElectronIPC`,
//!   `TauriEvents`) are preserved for profile/overlay mapping and refused
//!   unless their matching dimensions hold (`TauriEvents` only with
//!   `Workbench=Sky`, `Desktop` only with `Shell=Electron`).
//! - `VinegRPC` is accepted only with `Shell=Tauri` and `Workbench` `Static`,
//!   `Bundled`, `Sky` or `Embedded`; `VinegRPCWeb` is accepted with
//!   `Shell=Tauri` or `Shell=Browser` and the same four workbenches. `Server`/
//!   `RemoteWeb` keep `ServerWS`, `Desktop` keeps `ElectronIPC`, `None` keeps
//!   `WebSocketDirect`/`None`, and Node routes keep `WebSocketDirect`/`None`
//!   (Browser routes also accept `VinegRPCWeb`).
//! - `Table::Presets::Const` stays authored in Common: Water's generated table
//!   emits named route rows only for `R1`/`R2`/`R3`/`R42` and its Combination
//!   grid omits `Embedded` and `RemoteWeb`, so the 23 named presets have no
//!   generated source. The literal `Profiles`/`Overlays` tuples stay in Common
//!   for Maintain's source parser and `--no-default-features`.
//!
//! ## Hierarchy
//!
//! - `Dimension`: `Shell`, `Workbench`, `ExtensionHost`, `Transport`.
//! - `Record`: the resolved route record.
//! - `Table`: `Presets`, `Profiles`, `Overlays`, `Default_Route`.
//! - `Lookup`: `Preset`, `Profile_Route`, `Overlay_Route`.
//! - `Resolution`: `From_Pairs`, `From_Env`, `Validate`, `Resolve`.
//! - `Branch`: `Predicate`, `Feature`, `Path`.
//! - `URL`: `Remote_URL`, `Dev_URL`, `Set_Dev_URL`, `Initial_URL*`.
//! - `Describe`: the one-line boot description.

pub mod Branch;

pub mod Describe;

pub mod Dimension;

pub mod Lookup;

pub mod Record;

pub mod Resolution;

pub mod Table;

pub mod URL;
