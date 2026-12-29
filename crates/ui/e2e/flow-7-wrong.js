// Run on a program that program.sh started without --ollama and with an empty
// data folder. Settings: { base, pdf, broken, big, partly, scan, control }.
// `scan` is one page without text, `broken` is no PDF, `big` needs more than the program allows, `partly` has one page
// that cannot be read among pages that can.
async (kit) => {
  const { app, see, stage, button, field, settings } = kit;
  const send = async (file, title) => {
    await app.locator('input[type=file]').setInputFiles(file);
    await field('Title').fill(title);
    await button('Add book').click();
  };
  const refused = async (file, title, why, name) => {
    await send(file, title);
    await see(why);
    await stage(name);
    await button('Cancel').click();
  };
  const stranger = await app.context().browser().newPage();
  await stranger.goto(`${settings.base}/#/books`);
  await stranger.getByText('This window cannot use the app. Start the app again').waitFor();
  await stranger.close();
  kit.expect(/(status|console) \/v1\/books\?title=Broken.*4\d\d/);
  kit.expect(/(status|console) \/v1\/books\?title=Heavy.*422/);
  await app.goto(`${settings.base}/#/books`);
  await see('No books yet. Add a PDF to begin.');
  await refused(settings.broken, 'Broken', 'This file is damaged, or it is not a PDF.', 'no-pdf');
  await send(settings.pdf, 'A first book');
  await see('“A first book” was added.');
  await send(settings.pdf, 'A first book');
  await see('“A first book” was already in your books.');
  kit.ensure((await app.locator('.book').count()) === 1, 'the book is there twice');
  await stage('twice');
  await refused(settings.big, 'Heavy', 'This could not be read.', 'too-much');

  await send(settings.partly, 'Partly');
  await kit.waiting(() => see('“Partly” was added. 1 page could not be read.'));
  await stage('partly-added');
  await kit.openBook('Partly');
  await see(kit.shown(1));
  kit.expect(/(status|console) \/v1\/books\/[^/]+\/pages\/1.*422/);
  await kit.goTo(2);
  await see(kit.shown(2));
  await see('This could not be read.');
  await stage('unread-page');

  kit.expect(/(failed|console) \/(v1\/|favicon).*ERR_(CONNECTION_REFUSED|EMPTY_RESPONSE)/);
  await kit.program('stop');
  await button('Try again').first().click();
  await see('The program is not running.');
  await stage('stopped');
  await kit.program('start');
  kit.expect(/(status|console) \/v1\/.*401/);
  await button('Try again').first().click();
  await see('This window cannot use the app.');
  await stage('earlier-key');
  await kit.enter();
  await kit.toPage(3);
  await stage('running-again');

  await app.getByRole('link', { name: 'Books', exact: true }).click();
  await kit.openBook('A first book');
  await kit.toPage(20);
  await kit.choose(41, 20);
  await app.locator('#word-bar button', { hasText: 'Make questions' }).click();
  await see('The AI is off, so it cannot make questions now.');
  const asks = app.getByRole('button', { name: /^Make questions from/ });
  kit.ensure((await asks.count()) === 0, 'a button without a model');
  await stage('no-model');
  await button('Look again').click();
  await see('Looked again. The AI is still off.');
  await stage('still-off');
  await app.getByRole('link', { name: 'Books', exact: true }).click();
  await kit.addBook(settings.scan, 'A scan');
  await kit.openBook('A scan');
  await app.locator('#ask-page').click();
  await see('There is nothing to read on this page.');
  await stage('nothing-to-read');
  return {};
}
