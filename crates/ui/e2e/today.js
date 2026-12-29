// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos }. `pdf` has running text on page 21 or later.
async (kit) => {
  const { app, see, stage, button, link, field, heading, ensure, addBook, seed, settings } = kit;
  const banner = () =>
    app.evaluate(() => document.querySelector('.land').getBoundingClientRect().bottom / innerHeight);
  const scenery = () =>
    app.evaluate(
      () => [...document.querySelectorAll('.land svg')].filter((svg) => !svg.closest('[aria-hidden="true"]')).length,
    );
  await app.goto(settings.base);
  await heading('Which book do we walk first?');
  await see('No books yet. I checked behind the trees.');
  ensure((await scenery()) === 0, 'the scenery is read out');
  await stage('first-start');
  await button('Pet Wick, the goat: waiting').press('Enter');
  await button('Pet Wick, the goat: waiting').waitFor();
  await link('Add a book').press('Enter');
  await see('What do you want to add?');
  await stage('adding');
  await addBook(settings.pdf, 'A first book');
  await see('All on the trail.');
  await stage('added');
  await link('Today').click();
  await heading('Nothing is due');
  await link('Go to books').waitFor();
  await link('Open A first book').waitFor();
  const contents = [1, 2, 3, 4, 5, 6, 7].map((n) => ({
    format: 'typed',
    prompt: `Question ${n}?`,
    accepted: ['answer'],
    wrong: [],
  }));
  await seed('A first book', 21, contents);
  await app.reload();
  await heading('Seven stops today');
  await see('will last a month');
  await see('7 due now');
  const plates = await app.locator('.stop .plate').allInnerTexts();
  ensure(plates.join(' ') === '1 2 3 4 5 +2', `the lamps say ${plates}`);
  ensure((await banner()) <= 1 / 3, `the banner takes ${await banner()} of the height`);
  await stage('stops');
  await app.emulateMedia({ reducedMotion: 'reduce' });
  await app.reload();
  await heading('Seven stops today');
  const moving = await app.evaluate(() => document.getAnimations().length);
  ensure(moving === 0, `${moving} things still move`);
  await button('Pet Wick, the goat: waiting').press('Enter');
  await button('Pet Wick, the goat: delighted, lantern lit').waitFor();
  await button('Pet Wick, the goat: waiting').waitFor({ timeout: 5000 });
  await app.emulateMedia({ reducedMotion: 'no-preference' });
  await link('Set off').press('Enter');
  await see('Question 1 of');
  return { plates };
}
