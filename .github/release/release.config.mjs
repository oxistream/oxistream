// The preset's defaults: feat minor, fix/perf patch, breaking major; notes list
// features, bug fixes, performance improvements and reverts, other types are hidden.
export default {
  branches: ['main'],
  tagFormat: 'v${version}',
  plugins: [
    ['@semantic-release/commit-analyzer', { preset: 'conventionalcommits' }],
    ['@semantic-release/release-notes-generator', { preset: 'conventionalcommits' }],
    // Before publishing and in dry runs, so later jobs know the version.
    './outputs.mjs',
    // Local dry runs need no token.
    ...(process.env.GITHUB_ACTIONS === 'true'
      ? [['@semantic-release/github', { successComment: false, failComment: false, releasedLabels: false }]]
      : []),
  ],
};
