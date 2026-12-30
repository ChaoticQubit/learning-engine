// Run on two programs with empty data folders: one at `base` started with
// --ollama, one at `bare` without it. Settings for compose.sh:
// { base, bare, pdf, videos }. `pdf` has running text on page `number`, and
// 484 words in over 2,000 characters on page 42. It
// gives back the proposals the model made, and whether the model was still
// writing when one was kept.
async (kit) => {
  const { app, ensure, button, field } = kit;
  const { base, bare, pdf, videos, number = 20 } = kit.settings;
  const made = [];
  const step = () => app.waitForTimeout(1200);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 90000 });
  const cards = app.locator('.proposals li.question');
  const focused = (text) =>
    app.waitForFunction(
      (wanted) => document.activeElement.textContent.startsWith(wanted),
      text,
      { timeout: 5000 },
    );
  const shoot = async (name) => {
    for (const scheme of ['dark', 'light']) {
      await app.emulateMedia({ colorScheme: scheme });
      for (const [width, height] of [[390, 844], [1280, 800]]) {
        await app.setViewportSize({ width, height });
        await app.screenshot({ path: `${videos}/${name}-${width}-${scheme}.png` });
      }
    }
  };
  const open = async (at) => {
    await app.goto(`${at}#/books`);
    await app.locator('input[type=file]').setInputFiles(pdf);
    await button('Add book').click();
    await see('was added');
    await app.getByRole('link', { name: /^Open/ }).first().press('Enter');
    await app.getByRole('link', { name: 'Read', exact: true }).press('Enter');
    await kit.goTo(number);
    await see(kit.shown(number));
    await app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);
  };
  const choose = async (from, words) => {
    await app.locator('#strip').focus();
    await app.keyboard.press('Escape');
    for (let i = 0; i < from; i++) await app.keyboard.press('ArrowRight');
    for (let i = 1; i < words; i++) await app.keyboard.press('Shift+ArrowRight');
    await button('Write one').waitFor();
    await step();
  };
  const answered = async () => {
    await kit.waiting(() => button('Stop waiting').waitFor({ state: 'detached', timeout: 130000 }));
    await step();
  };
  const ask = button('Make questions from the picked words');
  const quoted = app.locator('.proposals .quoted');
  const propose = async () => {
    await app.locator('#word-bar button', { hasText: 'Make questions' }).press('Enter');
    await button('Stop waiting').waitFor();
  };
  const again = async () => {
    await ask.press('Enter');
    await button('Stop waiting').waitFor();
  };
  const offered = async (how = propose) => {
    await how();
    await answered();
    await focused('Proposed questions');
    const passage = await quoted.first().innerText();
    made.push({ passage, proposals: await app.locator('.proposals li.question > p').allInnerTexts() });
  };
  kit.expect(/(failed|console) .*\/v1\/.*ERR_FAILED/);
  kit.expect(/failed .*\/drafts net::ERR_ABORTED/);
  await open(base);
  await choose(40, 80);
  await propose();
  await button('Stop waiting').press('Enter');
  await app.getByText('Change kinds and number').press('Enter');
  await app.locator('.how-many select').selectOption('5');
  await offered(again);
  ensure((await cards.count()) >= 2, 'fewer than two proposals; run again');
  await see('Written by the AI on this computer. It may be wrong');

  const first = cards.nth(0);
  await kit.unfold();
  await first.getByRole('button', { name: /^Change: / }).press('Enter');
  await app.getByRole('heading', { name: 'Change the proposal' }).waitFor();
  await step();
  await button('Cancel').press('Enter');
  await focused('Change');
  await kit.unfold();
  await first.getByRole('button', { name: /^Change: / }).press('Enter');
  await app.getByRole('radio', { name: 'Blank a word' }).check();
  ensure((await app.locator('.gap-words button').count()) > 0, 'no words to blank');
  await ask.press('Enter');
  await see('Finish the change you started first.');
  ensure((await cards.count()) >= 2, 'the proposals were replaced');
  await app.getByRole('radio', { name: 'Write a question' }).check();
  await field('Question').fill('Changed by the learner?');
  await field('Answer').fill('by hand');
  await app.setViewportSize({ width: 390, height: 844 });
  await app.screenshot({ path: `${videos}/change-390.png` });
  await app.setViewportSize({ width: 1280, height: 800 });
  await step();
  await button('Keep').press('Enter');
  await first.getByText('Changed by the learner?').waitFor();
  await first.getByText('Kept.').waitFor();
  await focused('Kept.');
  await step();

  let lost = 0;
  await app.route(
    '**/v1/questions',
    async (route) => {
      lost = (await route.fetch()).status();
      await route.abort();
    },
    { times: 1 },
  );
  const second = cards.nth(1);
  await second.getByRole('button', { name: /^Keep: / }).press('Enter');
  await second.getByText('The program is not running.').waitFor();
  ensure(lost === 200 || lost === 201, `the lost reply was ${lost}`);
  await step();
  await second.getByRole('button', { name: /^Keep: / }).press('Enter');
  await second.getByText('Kept.').waitFor();
  await step();

  await shoot('kept');

  await second.getByRole('link', { name: 'See the questions of this book' }).press('Enter');
  await app.locator('.proposals').waitFor({ state: 'detached' });
  await app.locator('.question').nth(1).waitFor();
  ensure((await app.locator('.question').count()) === 2, 'not exactly the two kept');
  await see('Changed by the learner?');
  await step();
  await app.goBack();
  await app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);

  await choose(40, 80);
  await app.route('**/drafts', () => {}, { times: 1 });
  await propose();
  await shoot('waiting');
  await button('Stop waiting').press('Enter');
  await focused('Make questions');
  ensure((await app.locator('.proposals').count()) === 0, 'still waiting');
  await step();
  await offered(again);
  ensure((await app.getByText('already being written').count()) === 0, 'still busy');
  for (let left = await cards.count(); left > 0; left--) {
    await kit.unfold();
    await cards.nth(0).getByRole('button', { name: /^Remove: / }).press('Enter');
    await focused(left > 1 ? 'Proposed questions' : 'Make questions');
    await cards.nth(left - 1).waitFor({ state: 'detached' });
    await step();
  }

  await choose(40, 80);
  await propose();
  await choose(5, 12);
  const picked = await app.locator('#picked-words').textContent();
  await shoot('other');
  await answered();
  const asked = await quoted.first().innerText();
  ensure(asked !== picked, 'the reply moved to the other passage');
  const offers = await cards.count();
  await choose(20, 6);
  ensure((await cards.count()) === offers, 'picking words lost the proposals');
  await step();

  await choose(40, 2);
  const nothing = { contentType: 'application/x-ndjson', body: '{"end":{"made":0}}\n' };
  await app.route('**/drafts', (route) => route.fulfill(nothing), { times: 1 });
  await ask.press('Enter');
  await see('The AI found no good question here.');
  await focused('Make questions');
  await shoot('none');
  await step();

  kit.expect(/(status|console|failed) .*\/pages\/41\/quote/);
  await kit.toPage(42);
  await app.locator('#strip').focus();
  await app.keyboard.press('ArrowRight');
  for (let i = 1; i < 484; i++) await app.keyboard.press('Shift+ArrowRight');
  await button('Write one').press('Enter');
  await see('The passage is over 2000 characters.');
  ensure((await button('Save').count()) === 0, 'a question of a long passage');
  await shoot('long');
  await step();

  const firstCard = cards.first();
  const onStop = () => app.evaluate(() => document.activeElement.id === 'stop-proposing');
  const place = () => firstCard.evaluate((card) => card.offsetTop);
  const whole = button('Make questions from this page');
  const writing = async (press) => {
    await press.press('Enter');
    await firstCard.waitFor({ timeout: 130000 });
  };

  await kit.toPage(number);
  await choose(40, 80);
  await propose();
  await button('Stop waiting').press('Enter');
  await app.locator('.how-many select').evaluate((select) => select.closest('details').open = true);
  await app.locator('.how-many select').selectOption('5');
  await writing(ask);
  ensure(await onStop(), 'the arrival moved the focus');
  await app.getByText(/^Question \d is ready\.$/).waitFor({ state: 'attached' });
  await see('More questions are coming.');
  const top = await place();
  await kit.unfold();
  await firstCard.getByRole('button', { name: /^Change: / }).press('Enter');
  await field('Question').fill('Half way');
  await field('Question').evaluate((input) => input.setSelectionRange(2, 2));
  const before = await cards.count();
  await cards.nth(before).waitFor({ timeout: 130000 });
  const kept = await field('Question').evaluate((input) => [
    input === document.activeElement,
    input.value,
    input.selectionStart,
  ]);
  ensure(`${kept}` === 'true,Half way,2', `an arrival disturbed the edit: ${kept}`);
  await button('Cancel').press('Enter');
  await focused('Change');
  await firstCard.getByRole('button', { name: /^Keep: / }).press('Enter');
  await firstCard.getByText('Kept.').waitFor();
  const keptWhileWriting = (await button('Stop waiting').count()) === 1;
  await answered();
  ensure((await place()) === top, 'the first card moved');

  await writing(ask);
  await button('Stop waiting').press('Enter');
  await focused('Proposed questions');
  const stopped = await cards.count();
  await app.waitForTimeout(3000);
  ensure(stopped > 0 && (await cards.count()) === stopped, 'a question came after stopping');
  await writing(ask);

  await app.getByRole('link', { name: 'Back to the book' }).press('Enter');
  await app.locator('.proposals').waitFor({ state: 'detached' });
  await app.goBack();
  await app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);
  await writing(app.locator('#ask-page'));
  await button('Stop waiting').press('Enter');

  const content = { format: 'typed', prompt: 'Half an answer?', accepted: ['yes'], wrong: [] };
  const late = { code: 'unavailable', message: 'the model took too long' };
  const breaks = [
    [whole, '', 'The writing broke off.'],
    [button('Try again'), `${JSON.stringify({ error: late })}\n`, 'The model took too long.'],
  ];
  for (const [press, last, words] of breaks) {
    const broken = (route) => {
      const book = route.request().url().split('/').at(-2);
      const question = { id: crypto.randomUUID(), book, content, quotes: [] };
      const body = `${JSON.stringify({ question })}\n${last}`;
      return route.fulfill({ contentType: 'application/x-ndjson', body });
    };
    await app.route('**/drafts', broken, { times: 1 });
    await press.press('Enter');
    await see(words);
    await button('Try again').waitFor();
    ensure((await cards.count()) === 1, 'the question that came was lost');
    await shoot('broken');
  }

  await open(bare);
  await choose(40, 20);
  await app.locator('#word-bar button', { hasText: 'Make questions' }).press('Enter');
  await see('The AI is off, so it cannot make questions now.');
  ensure((await ask.count()) === 0, 'a button without a model');
  await shoot('bare');
  await step();
  return { made, keptWhileWriting };
}
