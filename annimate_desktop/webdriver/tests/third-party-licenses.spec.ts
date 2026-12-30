import notices from '../../third-party-notices/notices.json' with { type: 'json' };

describe('Third-party licenses', () => {
  // The app pretends to be an old version, see `wdio.conf.ts`
  before(async () => {
    const dialog = $('role/dialog[name="Update available"]');
    await dialog.waitForExist();
    await dialog.$('button=Ask again later').click();
    await dialog.waitForExist({ reverse: true });
  });

  it('should show license texts', async () => {
    const [firstPackage] = notices.packages;
    const firstLicense = notices.licenses.find(
      ({ id }) => id === firstPackage.licenses[0],
    );

    await $('button=Help').click();
    await $('role/menuitem[name="Third-party licenses"]').click();

    const firstItem = $('role/dialog[name="Third-party licenses"]').$(
      'li:first-child',
    );
    await firstItem.$(`button*=${firstPackage.name}`).click();
    await expect(firstItem.$('pre')).toHaveText(firstLicense!.text);
  });
});
