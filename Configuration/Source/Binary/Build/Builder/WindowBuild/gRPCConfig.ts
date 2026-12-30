// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/gRPCConfig.ts: renderer gRPC configuration globals.
 *
 * @module Binary/Build/Builder/WindowBuild/gRPCConfig
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/Builder/WindowBuild/gRPCConfig.js`; `WindowBuild.rs`
 *   substitutes the expression-only placeholders
 *   `__LAND_GRPC_ENDPOINT_VALUE__`, `__LAND_GRPC_TOKEN_VALUE__` and
 *   `__LAND_GRPC_SHELL_VALUE__` with JSON literals and installs the result as
 *   the main window's `initialization_script`.
 * - The `*_VALUE__` names are deliberately distinct from the
 *   `window.__LAND_GRPC_*__` property names so the substitution is a plain
 *   textual replace with no runtime parser (OXC `Script::Bind` removed from
 *   this release path).
 * - Sets the loopback endpoint, the per-session auth token and the route shell
 *   before any page script runs, so Sky's `LoadgRPCRendererClient` can build
 *   `CreategRPCChannelClient({ Endpoint, Token, Shell })`.
 * - `window.__LAND_GRPC_*` are frozen renderer wire globals (`__LAND_*`
 *   SCREAMING_SNAKE_CASE preserved verbatim; `GRPC` is uppercase by convention
 *   like `MOUNTAIN_GRPC_*`). They are shared with Sky's
 *   `InstallHost`/`CreategRPCBridge` and Wind's `InjectedValue`/
 *   `gRPCChannelClient`; rename only with a coordinated producer/consumer
 *   compatibility migration.
 *
 * ## Limits
 *
 * - Depends on the webview `window` global.
 */

window.__LAND_GRPC_ENDPOINT__ = __LAND_GRPC_ENDPOINT_VALUE__;

window.__LAND_GRPC_TOKEN__ = __LAND_GRPC_TOKEN_VALUE__;

window.__LAND_GRPC_SHELL__ = __LAND_GRPC_SHELL_VALUE__;
