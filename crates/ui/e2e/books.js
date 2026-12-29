// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, broken, big, videos }. `big` is a file over 500 MB.
async (kit) => {
  const { app } = kit;
  const { base, pdf, broken, big, videos } = kit.settings;
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const choose = (file) => app.locator('input[type=file]').setInputFiles(file);
  const title = app.getByLabel('Title', { exact: true });
  kit.expect(/(status|console) \/v1\/books\?title=.* 400/);
  await app.goto(base);
  await see('Which book do we walk first?');
  await app.getByRole('link', { name: 'Add a book' }).press('Enter');
  await see('No books yet');

  await choose(big);
  await app.getByRole('button', { name: 'Add book' }).click();
  await see('too large');
  await app.getByRole('button', { name: 'Cancel' }).click();

  await choose(broken);
  await app.getByRole('button', { name: 'Add book' }).click();
  await see('damaged');

  await choose(pdf);
  await title.fill('A first book');
  await title.press('Enter');
  await see('“A first book” was added.');
  await app.locator('.book-title', { hasText: 'A first book' }).waitFor();

  await choose(pdf);
  await title.press('Enter');
  await see('was already in your books');

  await app.reload();
  await see('A first book');
  await app.setViewportSize({ width: 390, height: 844 });
  await app.emulateMedia({ colorScheme: 'dark' });
  await app.waitForTimeout(800);
  return { books: await app.locator('.book').count() };
}
