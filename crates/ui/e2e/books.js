// Run on a program with an empty data folder. Set window.e2e first, in the page:
// { base, pdf, broken, big, videos }. `big` is a file over 500 MB.
async (page) => {
  const { base, pdf, broken, big, videos } = await page.evaluate(() => window.e2e);
  const context = await page.context().browser().newContext({
    viewport: { width: 1280, height: 800 },
    recordVideo: { dir: videos, size: { width: 1280, height: 800 } },
  });
  const app = await context.newPage();
  const errors = [];
  app.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  app.on('pageerror', (e) => errors.push(e.message));
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const choose = (file) => app.locator('input[type=file]').setInputFiles(file);
  const title = app.getByLabel('Title', { exact: true });
  try {
    await app.goto(base);
    await see('Start with a book');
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
    return { errors, books: await app.locator('.book').count() };
  } finally {
    await context.close();
  }
}
