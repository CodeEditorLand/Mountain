//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging: webview message passing
//!
//! ## Contract
//!
//! - `PostMessageToWebviewImpl(<Environment>, <Handle>, <Message>) ->
//!   Result<bool, Error_Common::Enum>`: normalizes `Message` (a `{ message,
//!   buffers | transfer | arrayBuffers }` wrapper is split into the inner
//!   message and its buffer list; a raw byte array becomes a base64 buffer) and
//!   emits the `WebviewMessage` envelope plus the canonical `{ handle, message,
//!   buffers }` fields on `WebviewPostMessage`; returns `true` when sent and
//!   `false` when the window is missing.
//! - `SetupWebviewMessageListenerImpl(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: listens for `webview-message` on the window and
//!   forwards `{handle, message, buffers}` to Cocoon as `webview.message`;
//!   non-JSON payloads are wrapped as a JSON string. A `{ message, buffers |
//!   transfer | arrayBuffers }` payload is split so Cocoon receives the message
//!   and its base64 buffers separately; an absent buffer list stays `[]`.
//! - `RemoveWebviewMessageListenerImpl(<Environment>, <Handle>)`: logs only.
//! - Refuses a missing window with `Ok(false)` (post) or a skipped listener; an
//!   emit failure with `Error_Common::Enum::IPCError` (mechanism: `map_err`); a
//!   notify failure is logged (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not store or actually unlisten; `RemoveWebviewMessageListenerImpl`
//!   relies on window destruction to drop listeners.
//! - Does not await notification delivery; each event spawns a task.
//! - The `WebviewMessage` envelope here duplicates `WebviewMessage::TypesWebviewMessage`,
//!   and `WebviewMessageContext` duplicates the private struct in
//!   `WebviewProvider.rs`.
//! - Buffers are forwarded as received (base64 strings, byte arrays or `{
//!   buffer }` wrappers); the sender does not validate that they decode. The
//!   external WebviewHost window receives the event on its own Tauri listener;
//!   Sky's main-window listener is the consumer when the handle is the main
//!   window.

#[path = "Messaging/Listener.rs"]
pub mod Listener;

#[path = "Messaging/Post.rs"]
pub mod Post;

#[path = "Messaging/Types.rs"]
pub mod Types;
