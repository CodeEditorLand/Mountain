//! # LibraryMountain::Environment::Workspace::SearchProvider: `Search::WorkbenchSearch` over `grep-searcher`
//!
//! ## Contract
//!
//! - `TextSearch(<Query>, <Options>) -> Result<Value, Error_Common::Enum>`:
//!   compiles the pattern (plain text escaped unless `isRegExp`;
//!   case/word/multiline flags), walks workspace folders in parallel via
//!   `WalkBuilder` (`.gitignore`/`.ignore` aware), searches each file with a
//!   sink, and returns the engine-emitted page
//!   `{ files: FileMatch[], limitHit, messages }`: each `FileMatch` has
//!   `resource`, `matches[]` with 1-based `lineNumber`, `preview` capped at
//!   512 bytes and `columns`/`captures` as 0-based UTF-16 code-unit ranges of
//!   the serialized preview. `limitHit` is true when the engine filled the
//!   requested page or stopped at its deadline/cancellation; `messages` carries
//!   the user-visible reason (the timeout message).
//! - `MUST` honour cooperative cancellation scopes from
//!   `Feature::SearchCancellationFlags` (default mode) or `Feature::Search`'s
//!   snapshot-backed handle (`ReactorSearch`), include/exclude globs, hidden
//!   files, symlinks, context lines, max file size, timeout, `max_results`,
//!   `offset`, the VS Code folder-query ignore flags (`useIgnoreFiles`
//!   default true, `useGlobalIgnoreFiles` default false,
//!   `useParentIgnoreFiles` default false mapped onto the walker's
//!   `.gitignore`/`.ignore`/global/parent controls) and progressive
//!   `sky://search/progress` batches keyed by `clientID` (mechanism: walker
//!   predicate and `PerFileSink`).
//! - Refuses an invalid regex with `InvalidArgument` and propagates query
//!   deserialisation errors (mechanism: `Result`); unreadable files are logged
//!   and skipped; non-UTF-8 bytes are converted lossily.
//! - `MUST` return the cancelled empty page
//!   (`{ files: [], limitHit: false, messages: [] }`) when no workspace folder is
//!   open and no explicit `folders` option is given (the renderer passes
//!   `folders` from `ITextQuery.folderQueries` so a `?folder=` workspace
//!   searches without a main-process workspace sync).
//! - Applies host-side root/pattern normalization: an empty or whitespace-only
//!   `pattern` and any include/exclude glob that fails to compile are refused
//!   with `InvalidArgument` instead of producing an empty page or a silently
//!   ignored filter.
//!
//! ## Limits
//!
//! - Regex capture groups are extracted per line into `captures` (1-based
//!   `index`, 0-based character `start`/`end`); unmatched optional groups are
//!   omitted. The capture list is flat across all matches on the line and is
//!   bounded by the same per-line match cap as `columns`.
//! - Options that fail to deserialise fall back to
//!   `TextSearchOptions::default`; only the query is required.
//! - Pagination (`offset` / `max_results`) is applied only after all files
//!   matched by the walk have been sorted by `resource`, so pages are
//!   deterministic and agree with one another. The walk is not capped before
//!   sorting: capping in completion order would drop files that belong on the
//!   requested page. Cancellation and `timeout_ms` still bound the walk.
//! - Progressive progress events are emitted only when `clientID` is present
//!   and non-empty.
//! - `TextSearch` returns the complete `FileMatch[]` result; the streaming
//!   ext-host `$handleTextSearchResult` callback is sent by the
//!   `findTextInFiles` generic-request handler
//!   (`RPC/Cocoon/CocoonService/Protocol/GenericRequest/FindTextInFiles`),
//!   which serves the Relay wire of
//!   `MainThreadWorkspaceShape.$startTextSearch` and converts each returned
//!   `FileMatch` into one per-file `{ requestId, result }` notification.
//! - `PruneSearchProviders(<Environment>, <Handle>, <Scheme>)`: removes the
//!   search-provider registrations owned by `Handle` (and any file/text row
//!   registered under a non-empty `Scheme`) from
//!   `MainThread.Services.{FileSearchProviders, TextSearchProviders,
//!   AITextSearchProviders}`; called by the shared bare `$unregisterProvider`
//!   atom so a disposed extension search provider stops being invoked.

pub mod Contract;

pub mod Helpers;

pub mod Types;
