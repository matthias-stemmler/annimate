import { thirdPartyPackages } from '@/lib/third-party-notices';
import { describe, expect, it } from 'vitest';

describe('third-party-notices', () => {
  it('resolves licenses of all packages', () => {
    expect(thirdPartyPackages).not.toHaveLength(0);

    for (const { licenses } of thirdPartyPackages) {
      expect(licenses).not.toHaveLength(0);
    }
  });
});
