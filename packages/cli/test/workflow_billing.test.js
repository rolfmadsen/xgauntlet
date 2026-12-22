import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '../../..');

function readRepoFile(relPath) {
  return fs.readFileSync(path.join(repoRoot, relPath), 'utf8');
}

test('AC1: release.yml enforces retention-days: 1 on SHA-pinned upload-artifact and includes cleanup-artifacts job', () => {
  const releaseYaml = readRepoFile('.github/workflows/release.yml');

  const uploadMatches = [...releaseYaml.matchAll(/uses:\s*actions\/upload-artifact@[0-9a-f]{40}[\s\S]{0,200}?with:[\s\S]{0,200}?retention-days:\s*(\d+)/g)];
  assert.equal(
    uploadMatches.length,
    2,
    'release.yml must have exactly 2 SHA-pinned actions/upload-artifact steps with explicit retention-days'
  );
  for (const match of uploadMatches) {
    assert.equal(match[1], '1', 'Every upload-artifact step in release.yml must set retention-days: 1');
  }

  assert.match(releaseYaml, /cleanup-artifacts:/, 'release.yml must define cleanup-artifacts job');
  assert.match(
    releaseYaml,
    /cleanup-artifacts:[\s\S]*?needs:\s*\[\s*build-binaries,\s*attest-binaries,\s*create-github-release\s*\]/,
    'cleanup-artifacts must depend on build-binaries, attest-binaries, and create-github-release'
  );
  assert.match(
    releaseYaml,
    /cleanup-artifacts:[\s\S]*?if:\s*always\(\)/,
    'cleanup-artifacts must run with if: always()'
  );
  assert.match(
    releaseYaml,
    /cleanup-artifacts:[\s\S]*?actions:\s*write/,
    'cleanup-artifacts must request actions: write permission'
  );
  assert.match(
    releaseYaml,
    /cleanup-artifacts:[\s\S]*?actions\/runs\/\$\{\{\s*github\.run_id\s*\}\}\/artifacts[\s\S]*?-X\s+DELETE/,
    'cleanup-artifacts must delete run artifacts via GitHub REST API'
  );
});

test('AC3: ci.yml and release.yml use SHA-pinned Swatinem/rust-cache', () => {
  const ciYaml = readRepoFile('.github/workflows/ci.yml');
  const releaseYaml = readRepoFile('.github/workflows/release.yml');

  assert.match(
    ciYaml,
    /uses:\s*Swatinem\/rust-cache@[0-9a-f]{40}/,
    'ci.yml must use SHA-pinned Swatinem/rust-cache'
  );

  const releaseCacheMatches = [...releaseYaml.matchAll(/uses:\s*Swatinem\/rust-cache@[0-9a-f]{40}/g)];
  assert.ok(
    releaseCacheMatches.length >= 3,
    'release.yml must use SHA-pinned Swatinem/rust-cache across gate-check-release, build-binaries, and publish-npm'
  );
});

test('AC4: ci.yml restricts PR runs to Linux runners via valid strategy.matrix.os without matrix in job-level if', () => {
  const ciYaml = readRepoFile('.github/workflows/ci.yml');

  assert.doesNotMatch(
    ciYaml,
    /^    if:.*\bmatrix\./m,
    'ci.yml must not reference matrix context in a job-level if: condition (invalid in GitHub Actions)'
  );

  const matrixMatch = ciYaml.match(
    /os:\s*\$\{\{\s*fromJSON\(\s*github\.event_name\s*==\s*'pull_request'\s*&&\s*'(\[[^\']+\])'\s*\|\|\s*'(\[[^\']+\])'\s*\)\s*\}\}/
  );
  assert.ok(
    matrixMatch,
    'ci.yml must define strategy.matrix.os via valid fromJSON(github.event_name == \'pull_request\' && ... || ...) expression'
  );

  const prRunners = JSON.parse(matrixMatch[1]);
  const fullRunners = JSON.parse(matrixMatch[2]);

  assert.deepEqual(prRunners, ['ubuntu-latest', 'ubuntu-24.04-arm']);
  assert.deepEqual(fullRunners, [
    'ubuntu-latest',
    'ubuntu-24.04-arm',
    'macos-latest',
    'windows-latest',
  ]);
});

test('AC5: ci.yml and release.yml do not pin deprecated Node 20 actions (checkout@v4, setup-node@v4, rust-cache v2.8.0)', () => {
  const deprecated = [
    'actions/checkout@v4',
    'actions/setup-node@v4',
    'Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0',
  ];

  for (const relPath of ['.github/workflows/ci.yml', '.github/workflows/release.yml']) {
    const content = readRepoFile(relPath);
    for (const ref of deprecated) {
      assert.equal(
        content.includes(ref),
        false,
        `${relPath} must not reference deprecated Node 20 action ${ref}`
      );
    }
  }
});
