import { documentDir, downloadDir } from '@/lib/api';

// On Linux, the user's folders are unknown if `user-dirs.dirs` doesn't exist.
// File dialogs then open without a default folder.

export const defaultDocumentDir = (): Promise<string | undefined> =>
  documentDir().catch(() => undefined);

export const defaultDownloadDir = (): Promise<string | undefined> =>
  downloadDir().catch(() => undefined);
