// Run on a program started with --ollama and an empty data folder. Settings:
// { base, pdf }. `pdf` has running text on page 20. A model may give fewer than
// three proposals; run it again then.
async (kit) => {
  const { app, see, stage, button, link, field, ensure, settings } = kit;
  const cards = app.locator('.proposals li');
  const words = (text) => text.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  const inView = async (when) => {
    const shown = await app.locator('.asked').evaluate((asked) => {
      const { top, bottom } = asked.getBoundingClientRect();
      return bottom > 0 && top < innerHeight;
    });
    ensure(shown, `${when}: the passage is out of view`);
  };
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await kit.openBook('The SI');
  await kit.toPage(20);
  await kit.choose(41, 80);
  const picked = await app.locator('.passage blockquote').innerText();
  await app.locator('.how-many select').selectOption('5');
  await stage('passage');
  await button('Propose questions').click();
  await button('Stop waiting').waitFor();
  await stage('waiting');
  await kit.waiting(() => button('Stop waiting').waitFor({ state: 'detached', timeout: 130000 }));
  await see('Written by a model on this computer. It may be wrong');
  const asked = await app.locator('.asked').innerText();
  ensure(asked === picked, `asked about: ${asked}`);
  const proposals = await app.locator('.proposals li').allInnerTexts();
  ensure(proposals.length >= 3, `only ${proposals.length} proposals; run again`);
  for (const proposal of proposals) {
    const answer = proposal.match(/^Answer: (.*)$/m)[1];
    const absent = words(answer).filter((word) => !words(picked).includes(word));
    ensure(absent.length === 0, `not in the passage: ${absent} of ${answer}`);
  }
  await inView('proposed');
  await stage('proposed');

  const first = cards.nth(0);
  await first.getByRole('button', { name: /^Change: / }).click();
  await kit.heading('Change the proposal');
  await inView('changing');
  await field('Write a question').check();
  await field('Question').fill('Which unit has the symbol Hz?');
  await field('Answer').fill('hertz');
  await stage('changing');
  await button('Keep').click();
  await first.getByText('Kept.').waitFor();
  await first.getByText('Which unit has the symbol Hz?').waitFor();
  await stage('changed');

  await cards.nth(1).getByRole('button', { name: /^Keep: / }).click();
  await cards.nth(1).getByText('Kept.').waitFor();
  await inView('kept');
  await stage('kept');

  const dropped = await cards.nth(2).locator('.question-text').innerText();
  await cards.nth(2).getByRole('button', { name: /^Remove: / }).click();
  await app.getByText(dropped, { exact: true }).waitFor({ state: 'detached' });
  ensure((await cards.count()) === proposals.length - 1, 'not removed');
  await stage('dropped');

  await cards.nth(1).getByRole('link', { name: 'See the questions of this book' }).click();
  await app.locator('.proposals').waitFor({ state: 'detached' });
  await app.locator('.question').nth(1).waitFor();
  const listed = await app.locator('.question-text').allInnerTexts();
  ensure(listed.length === 2 && !listed.includes(dropped), `listed: ${listed}`);
  ensure(listed.includes('Which unit has the symbol Hz?'), 'the change is not listed');
  await stage('list');
  return { picked, proposals, listed };
}
