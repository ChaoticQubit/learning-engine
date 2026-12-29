// Run on a program with an empty data folder. Set window.e2e first, in the page:
// { base, pdf, videos }. `pdf` has running text in the upper half of page
// `number`. The program must take a judgement after a wrong mark.
async (page) => {
  const { base, pdf, videos, number = 30 } = await page.evaluate(() => window.e2e);
  const context = await page.context().browser().newContext({
    viewport: { width: 1280, height: 800 },
    recordVideo: { dir: videos, size: { width: 1280, height: 800 } },
  });
  const app = await context.newPage();
  const errors = [];
  app.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  app.on('pageerror', (e) => errors.push(e.message));
  const step = () => app.waitForTimeout(1000);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const button = (name) => app.getByRole('button', { name, exact: true });
  const heading = (name) => app.getByRole('heading', { name, exact: true }).waitFor();
  const ensure = (ok, what) => {
    if (!ok) throw new Error(what);
  };
  const typed = (prompt, accepted) => ({ format: 'typed', prompt, accepted: [accepted], wrong: [] });
  const contents = [
    typed('Which unit measures a plane angle?', 'radian'),
    { ...typed('How many derived units have special names?', '22'), wrong: ['29'] },
    { format: 'choice', prompt: 'Which is derived?', options: ['the metre', 'the newton'], right: 1 },
    { format: 'cloze', before: 'The unit ', after: ' is the neutral element.', accepted: ['one'], wrong: [] },
  ];
  const prompts = {};
  const reply = async (words) => {
    await app.getByLabel('Your answer').fill(words);
    await step();
    await app.keyboard.press('Enter');
  };
  const goOn = async () => {
    await step();
    const next = app.getByRole('button', { name: /^(Next question|Finish)$/ });
    await next.focus();
    await app.keyboard.press('Enter');
    await next.waitFor({ state: 'detached' }).catch(() => {});
  };
  const answers = {
    'How many derived units have special names?': async () => {
      await reply('29');
      await heading('Not right');
      await step();
      await button('I was right').press('Enter');
      await heading('Right');
    },
    'Which unit measures a plane angle?': async () => {
      await app.route('**/v1/study/answers', (route) => route.abort());
      await reply('radian');
      await button('Try again').waitFor();
      await step();
      await app.unroute('**/v1/study/answers');
      await button('Try again').press('Enter');
      await heading('Right');
    },
    'What is counted here?': async () => {
      await reply('something else entirely');
      await heading('Were you right?');
      await step();
      await app.keyboard.press('1');
      await heading('Right');
    },
    'Which is derived?': async () => {
      await app.route('**/v1/study/answers', async (route) => {
        const response = await route.fetch();
        const verdict = await response.json();
        await route.fulfill({ response, json: { ...verdict, needs_rewrite: true } });
      });
      await app.getByLabel('I am guessing').press('Space');
      await step();
      const sent = app.waitForRequest('**/v1/study/answers');
      await app.keyboard.press('1');
      const { help, taken_ms: taken } = (await sent).postDataJSON();
      await heading('Not right');
      await app.unroute('**/v1/study/answers');
      ensure(help === 'used' && taken >= 900, `a guess was sent as ${help}, ${taken} ms`);
      ensure((await button('I was right').count()) === 0, 'a choice was overruled');
      await button('Rewrite the question').press('Enter');
      await app.getByLabel('Question', { exact: true }).fill('Which of these is a derived unit?');
      await step();
      await button('Save').press('Enter');
      await see('The new question is saved.');
    },
    'The unit ____ is the neutral element.': async () => {
      await step();
      await button('I do not know').press('Enter');
      await heading('Not right');
      ensure((await button('I was right').count()) === 0, 'a blank was overruled');
    },
  };
  try {
    await app.goto(`${base}#/books`);
    await app.locator('input[type=file]').setInputFiles(pdf);
    await button('Add book').click();
    await see('was added');
    await app.getByRole('link', { name: /^Open/ }).first().press('Enter');
    await app.getByLabel('Go to page').fill(String(number));
    await app.getByLabel('Go to page').press('Enter');
    await see(`Page ${number} of`);
    await app.waitForFunction(() => document.querySelector('#sheet img')?.naturalHeight > 0);
    await app.locator('#sheet').focus();
    for (let i = 0; i < 12; i++) await app.keyboard.press('ArrowRight');
    for (let i = 0; i < 7; i++) await app.keyboard.press('Shift+ArrowRight');
    await button('Make a question').click();
    await app.getByLabel('Question', { exact: true }).fill('What is counted here?');
    await app.getByLabel('Answer', { exact: true }).fill('molecules');
    await button('Save').press('Enter');
    await see('Question saved.');
    await app.evaluate(async (contents) => {
      const book = location.hash.split('/')[2];
      const listed = await (await fetch(`/v1/books/${book}/questions`)).json();
      for (const content of contents) {
        const body = { id: crypto.randomUUID(), book, content, quotes: listed.cards[0].quotes };
        const made = await fetch('/v1/questions', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify(body),
        });
        if (!made.ok) throw new Error(await made.text());
      }
    }, contents);

    await app.getByRole('link', { name: 'Today', exact: true }).press('Enter');
    await see('5 questions wait.');
    await step();
    await app.getByRole('link', { name: 'Study', exact: true }).press('Enter');
    for (let turn = 1; turn <= 5; turn++) {
      await see(`Question ${turn} of 5`);
      const prompt = await app.locator('#question').innerText();
      await answers[prompt]();
      prompts[turn] = prompt;
      if (turn === 1) await app.screenshot({ path: `${videos}/verdict-1280.png` });
      await goOn();
    }
    await heading('Done for now');
    await app.screenshot({ path: `${videos}/done-1280.png`, fullPage: true });
    const summary = await app.locator('.study').innerText();
    await step();
    await app.getByRole('link', { name: 'Back to Today' }).press('Enter');
    await see('1 question waits.');
    await step();

    await app.setViewportSize({ width: 390, height: 844 });
    await app.emulateMedia({ colorScheme: 'dark' });
    await step();
    const unexpected = errors.filter((e) => !e.includes('net::ERR_FAILED'));
    return { errors: unexpected, prompts, summary };
  } catch (error) {
    const shown = await app.locator('main').innerText();
    throw new Error(`${error.message}\nErrors: ${errors.join('; ')}\nShown: ${shown}`);
  } finally {
    await context.close();
  }
}
