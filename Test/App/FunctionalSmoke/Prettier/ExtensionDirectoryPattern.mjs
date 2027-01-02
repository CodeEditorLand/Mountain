/**
 * # Mountain/Test/App/FunctionalSmoke/Prettier/ExtensionDirectoryPattern.mjs: Directory name pattern for the installed esbenp.prettier-vscode extension.
 *
 * @module Test/App/FunctionalSmoke/Prettier/ExtensionDirectoryPattern
 */

// The real extension root contains versioned directories such as
// `esbenp.prettier-vscode-12.4.0`; an unversioned path check misses them and
// turns the expectation into a vacuous "expect 0". Resolve through the installed
// manifest instead.
export default /^esbenp\.prettier-vscode(?:-(\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?))?$/i;
