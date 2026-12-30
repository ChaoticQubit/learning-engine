// Run on a program with an empty data folder. Settings: { base, pdf }. `pdf` is
// a file named doc.pdf with text and two pages or more.
async (kit) => {
  const { app, see, stage, button, link, field, ensure, book, settings } = kit;
  await app.goto(settings.base);
  await see('Which book do we walk first?');
  await see('A PDF is enough.');
  await stage('nothing-there');
  await link('Add a book').press('Enter');
  await see('No books yet. Add a PDF to begin.');
  await stage('no-books');
  await app.locator('input[type=file]').setInputFiles(settings.pdf);
  ensure((await field('Title').inputValue()) === 'doc', 'the title is not the file name');
  await stage('file-chosen');
  await field('Title').fill('A first book');
  await button('Add book').click();
  await see('“A first book” was added.');
  await book('A first book').getByText('No questions yet').waitFor();
  await stage('added');
  await kit.openBook('A first book');
  await see(kit.shown(1));
  await stage('page-1');
  const second = app.getByText(kit.shown(2)).first();
  for (let i = 0; i < 4 && !(await second.isVisible()); i++) {
    await app.keyboard.press('PageDown');
    await app.waitForTimeout(500);
  }
  await see(kit.shown(2));
  await kit.picture();
  await stage('page-2');
  return {};
}
