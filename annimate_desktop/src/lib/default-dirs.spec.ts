import { documentDir, downloadDir } from '@/lib/api';
import { defaultDocumentDir, defaultDownloadDir } from '@/lib/default-dirs';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/lib/api', () => ({
  documentDir: vi.fn(),
  downloadDir: vi.fn(),
}));

describe('default-dirs', () => {
  it.each([
    { name: 'document', defaultDir: defaultDocumentDir, dir: documentDir },
    { name: 'download', defaultDir: defaultDownloadDir, dir: downloadDir },
  ])('returns $name folder if known', async ({ defaultDir, dir }) => {
    vi.mocked(dir).mockResolvedValue('/some/folder');

    expect(await defaultDir()).toBe('/some/folder');
  });

  it.each([
    { name: 'document', defaultDir: defaultDocumentDir, dir: documentDir },
    { name: 'download', defaultDir: defaultDownloadDir, dir: downloadDir },
  ])(
    'returns nothing if $name folder is unknown',
    async ({ defaultDir, dir }) => {
      vi.mocked(dir).mockRejectedValue('unknown path');

      expect(await defaultDir()).toBeUndefined();
    },
  );
});
