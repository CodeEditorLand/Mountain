/**
 * # Mountain/Test/App/FunctionalSmoke/Value/Stamp.mjs: Per-run pid and timestamp stamp used for temp names and alert titles.
 *
 * @module Test/App/FunctionalSmoke/Value/Stamp
 */

export default `${process.pid}-${Date.now().toString(36)}`;
