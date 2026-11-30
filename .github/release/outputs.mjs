import { appendFileSync } from 'node:fs';

export function verifyRelease(_config, { nextRelease, logger }) {
  const outputs = {
    version: nextRelease.version,
    'git-head': nextRelease.gitHead,
    prerelease: String(nextRelease.version.includes('-')),
  };
  const lines = Object.entries(outputs).map(([key, value]) => `${key}=${value}`);
  if (process.env.GITHUB_OUTPUT) {
    appendFileSync(process.env.GITHUB_OUTPUT, `${lines.join('\n')}\n`);
  }
  logger.log('Release outputs: %s', lines.join(', '));
}
