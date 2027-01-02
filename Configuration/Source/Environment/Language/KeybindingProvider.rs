//! # LibraryMountain::Environment::Language::KeybindingProvider: resolved keybinding assembly
//!
//! ## Contract
//!
//! - `GetResolvedKeybinding(&self) -> Result<Value, Error_Common::Enum>`:
//!   merges extension `contributes.keybindings`, dynamic registrations and user
//!   `keybindings.json` into a JSON array of `KeybindingRule`, each tagged with
//!   `source`, sorted by `(key, command)`.
//! - `GetAllKeybindings` returns the same resolved array. `AddKeybinding`
//!   parses `command`/`CommandID`, `key`/`keybinding` and optional `when` from
//!   the rule and replaces the dynamic entry for that command;
//!   `RemoveKeybinding` drops every dynamic entry for the rule's command; a
//!   missing command or key is refused with `InvalidArgument`.
//! - `LookupKeybinding` returns the first resolved rule whose key matches and
//!   whose `when` equals the supplied clause (when given); `ResolveKeybinding`
//!   returns the same rule; `EvaluateWhenClause` evaluates the clause against
//!   the current workspace-trust, folder-count, open-document and terminal
//!   context snapshot (an unparseable clause is `false`).
//! - `MUST` merge entries by `key + when` (with `when` kept as source text) and
//!   let dynamic entries override extension contributions and user rules
//!   override both; a user command starting with `-` unbinds the entry.
//! - Refuses a missing app config dir with `ConfigurationLoad` (mechanism:
//!   `Result` from `map_err` + `?`); a malformed user keybindings file is
//!   logged and skipped, an unreadable one is ignored (mechanism: `match`).
//! - `MUST` cache the resolved list keyed by the `KeybindingState` revision and
//!   the user file's mtime/length, so an unchanged list is not rebuilt or
//!   re-read per call; a dynamic add/remove or a touched/created/removed user
//!   file invalidates it.
//! - `MUST` persist user-level dynamic entries (`AddKeybinding` /
//!   `keybinding:add`, `Source: None`) to `<app config
//!   dir>/dynamic-keybindings.json`, beside `keybindings.json`, and load them
//!   again on the next resolution: entries added through the raw
//!   `keybinding:add` IPC are mirrored to the file on the next
//!   `GetResolvedKeybinding`/`GetAllKeybindings`, and the provider-level
//!   `AddKeybinding`/`RemoveKeybinding` write the file immediately. On the
//!   first resolution in a process the persisted entries are hydrated into
//!   `KeybindingState` as `Source: None` entries, so later raw
//!   `keybinding:add`/`keybinding:remove` mutations operate on the full set.
//!
//! ## Limits
//!
//! - Malformed extension contributions and rules are skipped silently.
//! - User `keybindings.json` is parsed entry by entry: a malformed entry is
//!   logged and skipped while the remaining entries still apply. Only a file
//!   that is not a JSON array (or cannot be read as JSON at all) is treated as
//!   malformed as a whole; its raw bytes are copied to `keybindings.json.bak`
//!   and a warning notification reports the parse error. A summary warning is
//!   emitted when entries were skipped. The same per-entry recovery applies to
//!   `dynamic-keybindings.json`. Dynamic entries carry no `args`.
//! - Only `User/keybindings.json` and extension `contributes.keybindings` and
//!   user-level dynamic entries in `dynamic-keybindings.json` survive a
//!   restart. Entries owned by an extension (`RegisterExtensionKeybindings`,
//!   `Source: Some`) live only in `ApplicationState.Feature.Keybindings`
//!   (process memory) and are expected to be re-registered by the extension
//!   host; the provider does not write them to disk. Hydration is remembered
//!   per dynamic-file path for the process lifetime: a raw `keybinding:remove`
//!   of the last user entry clears the dynamic file on the next resolution (the
//!   process knows it hydrated the file), while a fresh process with an empty
//!   state hydrates whatever the file holds. Hydration calls
//!   `KeybindingState::AddKeybinding`, so a persisted user entry for a command
//!   also removes an extension-owned dynamic entry for that command (the user
//!   entry is the one that wins in resolution). An external edit of
//!   `dynamic-keybindings.json` is not picked up while the resolved cache stamp
//!   (revision + user file metadata) is unchanged, and hydration itself is
//!   one-shot per process. A malformed dynamic file (not a JSON array) is
//!   logged and skipped and is not overwritten on that resolution; malformed
//!   individual dynamic entries are logged and skipped. A failed dynamic-file
//!   write is logged and the in-memory entry still applies for this session.
//!   The file is a typed versioned record owned by `Hosted::Persistence`
//!   (schema `dynamic-keybindings`, entries `{ "bindings": [...] }`); a legacy
//!   bare JSON array migrates on read and the owner writes the record
//!   atomically through `Hosted::File::Writes::WriteAtomic` (unique sibling temporary
//!   and rename).

pub mod Contract;

pub mod State;

pub mod Storage;
