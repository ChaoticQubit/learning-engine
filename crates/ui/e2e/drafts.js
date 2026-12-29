// Run on two programs with empty data folders: one at `base` started with
// --ollama, one at `bare` without it. Set window.e2e first, in the page:
// { base, bare, pdf, videos }. `pdf` has running text on page `number`. It
// gives back the proposals the model made and the seconds of the video that
// were spent waiting for it.
async (page) => {
  const { base, bare, pdf, videos, number = 20 } = await page.evaluate(() => window.e2e);
  const context = await page.context().browser().newContext({
    viewport: { width: 1280, height: 800 },
    recordVideo: { dir: videos, size: { width: 1280, height: 800 } },
  });
  const began = Date.now();
  const app = await context.newPage();
  const errors = [];
  const waits = [];
  const made = [];
  app.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  app.on('pageerror', (e) => errors.push(e.message));
  const step = () => app.waitForTimeout(1200);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 90000 });
  const button = (name) => app.getByRole('button', { name, exact: true });
  const field = (name) => app.getByLabel(name, { exact: true });
  const cards = app.locator('.proposals li');
  const ensure = (ok, what) => {
    if (!ok) throw new Error(what);
  };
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
    await field('Go to page').fill(String(number));
    await field('Go to page').press('Enter');
    await see(`Page ${number} of`);
    await app.waitForFunction(() => document.querySelector('#sheet img')?.naturalHeight > 0);
  };
  const choose = async (from, words) => {
    await app.locator('#sheet').focus();
    await app.keyboard.press('Escape');
    for (let i = 0; i < from; i++) await app.keyboard.press('ArrowRight');
    for (let i = 1; i < words; i++) await app.keyboard.press('Shift+ArrowRight');
    await button('Make a question').waitFor();
    await step();
  };
  const answered = async () => {
    const start = (Date.now() - began) / 1000;
    await button('Stop waiting').waitFor({ state: 'detached', timeout: 130000 });
    const end = (Date.now() - began) / 1000;
    waits.push([start, end]);
    await step();
  };
  const propose = async () => {
    await button('Propose questions').press('Enter');
    await button('Stop waiting').waitFor();
  };
  const offered = async () => {
    await propose();
    await answered();
    await focused('Proposed questions');
    const passage = await app.locator('.asked').innerText();
    made.push({ passage, proposals: await app.locator('.proposals li > p').allInnerTexts() });
  };
  try {
    await open(base);
    await choose(40, 80);
    await app.locator('.how-many select').selectOption('5');
    await offered();
    ensure((await cards.count()) >= 2, 'fewer than two proposals; run again');
    await see('Written by a model on this computer. It may be wrong');

    const first = cards.nth(0);
    await first.getByRole('button', { name: /^Change: / }).press('Enter');
    await app.getByRole('heading', { name: 'Change the proposal' }).waitFor();
    await step();
    await button('Cancel').press('Enter');
    await focused('Change');
    await first.getByRole('button', { name: /^Change: / }).press('Enter');
    await app.getByRole('radio', { name: 'Blank a word' }).check();
    ensure((await app.locator('.gap-words button').count()) > 0, 'no words to blank');
    await button('Propose questions').press('Enter');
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
    await app.waitForFunction(() => document.querySelector('#sheet img')?.naturalHeight > 0);

    await choose(40, 80);
    await propose();
    await shoot('waiting');
    await button('Stop waiting').press('Enter');
    await focused('Propose questions');
    ensure((await app.locator('.proposals').count()) === 0, 'still waiting');
    await step();
    await offered();
    ensure((await app.getByText('already being written').count()) === 0, 'still busy');
    for (let left = await cards.count(); left > 0; left--) {
      await cards.nth(0).getByRole('button', { name: /^Remove: / }).press('Enter');
      await focused(left > 1 ? 'Proposed questions' : 'Propose questions');
      ensure((await cards.count()) === left - 1, 'not removed');
      await step();
    }

    await choose(40, 80);
    await propose();
    await choose(5, 12);
    const picked = await app.locator('.passage blockquote').innerText();
    await see('For the passage below, not the words picked now.');
    await shoot('other');
    await answered();
    const asked = await app.locator('.asked').innerText();
    ensure(asked !== picked, 'the reply moved to the other passage');
    await see('For the passage below, not the words picked now.');
    await step();

    await choose(40, 2);
    await propose();
    await answered();
    await see('No good question found in this passage.');
    await focused('Propose questions');
    await shoot('none');
    await step();

    await open(bare);
    await choose(40, 20);
    await see('No model on this computer.');
    ensure((await button('Propose questions').count()) === 0, 'a button without a model');
    await shoot('bare');
    await step();
    ensure(
      errors.every((e) => e.includes('ERR_FAILED')),
      errors.join('\n'),
    );
    return { made, waits, errors };
  } finally {
    await context.close();
  }
}
