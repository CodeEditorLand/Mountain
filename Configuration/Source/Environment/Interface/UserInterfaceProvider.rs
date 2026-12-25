//! # LibraryMountain::Environment::Interface::UserInterfaceProvider: blocking UI operations
//!
//! ## Contract
//!
//! - `Provider::Trait for MountainEnvironment`: implements `ShowMessage`,
//!   `ShowOpenDialog`, `ShowSaveDialog`, `ShowQuickPick` and `ShowInputBox`.
//! - `ShowMessage`, `ShowQuickPick` and `ShowInputBox` use the request/response
//!   channel: UUID request id, oneshot sender stored in
//!   `PendingUserInterfaceRequest`, Sky event emitted, 300 s timeout.
//! - `ShowQuickPick` normalizes a reply of label strings or selected item
//!   objects (`{ label, description, detail, picked, ... }`) into the selected
//!   labels; a single selection and a multi-selection array are both accepted.
//! - `ShowOpenDialog` and `ShowSaveDialog` first send the full DTO options to
//!   Sky (`sky://dialog/open` / `sky://dialog/save`), whose handlers call the
//!   workbench `IFileDialogService` and fall back to Mountain's native picker.
//!   When the Sky request fails, the provider falls back to driving
//!   `tauri-plugin-dialog` in `tokio::task::spawn_blocking`; `MUST NOT` block
//!   the UI thread.
//! - The dialog DTOs carry `title`, `defaultPath`, `filterList`, the
//!   `canSelect*` flags and `openLabel`/`saveLabel`; Sky maps them to the
//!   workbench `IOpenDialogOptions`/`ISaveDialogOptions` fields.
//! - `SendUserInterfaceRequest(<Environment>, <EventName>, <Payload>) ->
//!   Result<Value, Error_Common::Enum>`: the shared request/response primitive
//!   for effect creators.
//! - Refuses emit failure, a closed response channel and timeout with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`/`match` on `timeout`), a dialog task failure with
//!   `UserInterfaceInteraction`, and malformed quick-pick/input-box JSON with
//!   `Error_Common::Enum::SerializationError` (mechanism: explicit reply-shape
//!   checks for quick picks and `serde_json::from_value` for input boxes).
//!
//! ## Limits
//!
//! - Does not implement custom dialog buttons/layouts, dialog sizing or
//!   position, modal behaviour, accessibility, theming, progress reporting or
//!   input validation. The `tauri-plugin-dialog` builder has no button-label
//!   API, so both the local fallback and the workbench `IFileDialogService`
//!   path (which forwards `openLabel`/`saveLabel` as `buttonLabel`) leave the
//!   platform default button text in place.
//! - A dialog result that is not a native path (`FilePath::into_path` fails,
//!   e.g. a URI on a platform with non-path pickers) is refused with
//!   `UserInterfaceInteraction` naming the value instead of being silently
//!   dropped from the selection list.
//! - `ShowMessage` returns only a string response; options are passed through
//!   unvalidated.
//! - A successful response removes its `PendingUserInterfaceRequest` entry
//!   through `DispatchLogic::ResolveUIRequest`; the requester removes the same
//!   entry itself on emit failure, closed response channel and timeout. An
//!   error delivered on the channel is returned unchanged after the resolver
//!   has already removed the entry.

pub mod Contract;

pub mod Dialogs;

pub mod QuickPick;

pub mod Request;

pub mod Types;
