import { join } from 'node:path';
import { afterAll, expect, it, vi } from 'vitest';
import { setupGeoSpecVitestProject } from '#vitest/node/index.js';

const setConfig = vi.spyOn(vi, 'setConfig');
await setupGeoSpecVitestProject({
  projectPath: join(import.meta.dirname, '../../../host-tests/installed-cli/box-project'),
  overrides: { testTimeout: 4321 },
});
// Vitest 5 clears mock calls before each test (`clearMocks: true`), so keep the setup's calls here.
const setupCalls = [...setConfig.mock.calls];

afterAll(() => {
  vi.resetConfig();
});

it("should make the config's test timeout, or its override, this file's Vitest timeout", () => {
  expect(setupCalls).toEqual([[{ testTimeout: 4321 }]]);
});
