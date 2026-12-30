import notices from '@/../third-party-notices/notices.json';

export type ThirdPartyPackage = {
  name: string;
  version: string | undefined;
  url: string | undefined;
  note: string | undefined;
  licenses: {
    name: string;
    text: string;
  }[];
};

// See third-party-notices/README.md for the format
type NoticesFile = {
  licenses: {
    id: string;
    name: string;
    text: string;
  }[];
  packages: {
    name: string;
    version?: string;
    url?: string;
    note?: string;
    licenses: string[];
  }[];
};

const { licenses, packages }: NoticesFile = notices;

const licenseById = new Map(licenses.map((license) => [license.id, license]));

export const thirdPartyPackages: ThirdPartyPackage[] = packages.map(
  ({ name, version, url, note, licenses }) => ({
    name,
    version,
    url,
    note,
    licenses: licenses.map((id) => {
      const license = licenseById.get(id);

      if (license === undefined) {
        throw new Error(`License "${id}" of package "${name}" not found`);
      }

      return { name: license.name, text: license.text };
    }),
  }),
);
