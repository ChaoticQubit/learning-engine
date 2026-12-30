// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos, shots }. `pdf` has running text in the upper half of page
// `number`. The program has no model: what the AI says is put in its place.
async (kit) => {
  const { app, ensure, button, heading } = kit;
  const { base, pdf, videos, number = 30 } = kit.settings;
  const step = () => app.waitForTimeout(1000);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const typed = (prompt, accepted) => ({ format: 'typed', prompt, accepted: [accepted], wrong: [] });
  const contents = [
    { format: 'choice', prompt: 'Which is a base unit?', options: ['the second', 'the joule'], right: 0 },
    typed('Which unit measures a plane angle?', 'radian'),
    { ...typed('How many derived units have special names?', '22'), wrong: ['29'] },
    { ...typed('How many base units are there?', '7'), wrong: ['8'] },
    { format: 'choice', prompt: 'Which is derived?', options: ['the metre', 'the newton'], right: 1 },
    { format: 'cloze', before: 'The unit ', after: ' is the neutral element.', accepted: ['one'], wrong: [] },
    typed('Why is the radian a derived unit?', 'it is a ratio of two lengths'),
    typed('Why is the mole a base unit?', 'it counts entities of a stated kind'),
    typed('Why is the newton named?', 'it honours a physicist'),
    typed('Why are units written upright?', 'to tell them from quantities'),
  ];
  const prompts = {};
  const reply = async (words) => {
    await app.getByLabel('Your answer').fill(words);
    await step();
    await app.keyboard.press('Enter');
  };
  const more = async () => {
    const rest = app.locator('.more');
    if ((await rest.count()) && !(await rest.evaluate((shown) => shown.open))) await rest.locator('summary').press('Enter');
  };
  const top = () => app.locator('#question').evaluate((shown) => Math.round(shown.getBoundingClientRect().top + scrollY));
  const asked = async (prompt) => {
    await step();
    ensure(await app.getByText(prompt).isVisible(), `"${prompt}" is gone after the answer`);
  };
  const source = async () => {
    const opening = app.context().waitForEvent('page');
    await app.locator('.source blockquote').first().click();
    const opened = await opening;
    const picture = opened.locator('img').first();
    await picture.waitFor({ timeout: 20000 });
    ensure(await picture.evaluate((shown) => shown.decode().then(() => shown.naturalWidth > 0)), 'no picture of the page');
    await opened.close();
  };
  const goOn = async () => {
    await step();
    const next = app.getByRole('button', { name: /^(Next question|Finish)$/ });
    await next.focus();
    await app.keyboard.press('Enter');
    await next.waitFor({ state: 'detached' }).catch(() => {});
  };
  const slipping = () =>
    app.route('**/v1/study/answers', async (route) => {
      const response = await route.fetch();
      const verdict = await response.json();
      await route.fulfill({ response, json: { ...verdict, needs_rewrite: true } });
    });
  const rewrite = async (prompt) => {
    await more();
    await button('Rewrite the question').press('Enter');
    await app.getByLabel('Question', { exact: true }).fill(prompt);
    await step();
    await button('Save').press('Enter');
    await see('The new question is saved.');
  };
  const announced = async (text) => {
    const said = await app.locator('.announce').innerText();
    ensure(said === text, `announced "${said}", not "${text}"`);
  };
  const solution = 'the answer of the book';
  const ruled = (ruling, reason) => ({
    status: 200,
    json: {
      grade: ruling === 'right' ? 'good' : 'again',
      reading: { ruling, reason },
      solution,
      quotes: [],
      book: null,
      due: null,
      needs_rewrite: false,
    },
  });
  const theAI = async (answer) => {
    await app.unroute('**/judge');
    await app.route('**/judge', (route) => route.fulfill(answer));
  };
  const read = async (prompt, words, title) => {
    await reply(words);
    await heading(title);
    await asked(prompt);
    await see(words);
  };
  // The same screen as a phone and a desk show it, by day and by night.
  const everywhere = async (name) => {
    for (const [width, height] of [[1280, 800], [390, 844]]) {
      for (const scheme of ['light', 'dark']) {
        await app.setViewportSize({ width, height });
        await app.emulateMedia({ colorScheme: scheme });
        await step();
        const wide = await app.evaluate(() => document.documentElement.scrollWidth);
        ensure(wide <= width, `${name}: the screen is ${wide} wide in ${width}`);
        if (kit.settings.shots) await app.screenshot({ path: `${kit.settings.shots}-${name}-${width}-${scheme}.png`, fullPage: true });
      }
    }
    await app.setViewportSize({ width: 1280, height: 800 });
    await app.emulateMedia({ colorScheme: 'light' });
  };
  const guessing = () => app.getByLabel('I am guessing').press('Space');
  const answers = {
    'Which is a base unit?': async (prompt) => {
      await guessing();
      await step();
      await app.keyboard.press('1');
      await heading('Right, but a guess');
      await asked(prompt);
      await announced('Right, but a guess.');
      await see('Lucky step. We come back.');
      await see(/^Back in 1[01] minutes$/);
      ensure((await app.locator('.answered .yes').innerText()).includes('the second'), 'the option taken is not shown as right');
      ensure((await app.locator('.answered .no').count()) === 0, 'a right option was shown as wrong');
      ensure((await button('I was right').count()) === 0, 'a right guess was to overrule');
      await everywhere('guess');
    },
    'Why is the radian a derived unit?': async (prompt) => {
      await theAI(ruled('right', 'You named the ratio of lengths.'));
      await read(prompt, 'one length over another', 'Right');
      await see('You named the ratio of lengths.');
      await announced('Right. You named the ratio of lengths.');
      ensure((await button('I was right').count()) === 0, 'a right answer was to overrule');
      await step();
      await app.screenshot({ path: `${videos}/right-1280.png` });
      await more();
      await button('I was wrong').press('Enter');
      await heading('Not right');
      ensure((await button('I was right').count()) === 0, 'the last word was taken back');
    },
    'Why is the mole a base unit?': async (prompt) => {
      await theAI(ruled('partly', 'You left out that the kind is stated.'));
      await read(prompt, 'it counts things', 'Partly right');
      await announced('Partly right. You left out that the kind is stated.');
      await button('I was right').waitFor();
      await more();
      await button('I was wrong').waitFor();
      await step();
      await app.screenshot({ path: `${videos}/partly-1280.png` });
    },
    'Why is the newton named?': async (prompt) => {
      await theAI(ruled('wrong', 'You said nothing of a person.'));
      await read(prompt, 'it is a force', 'Not right');
      await more();
      ensure((await button('I was wrong').count()) === 0, 'a wrong answer was to concede');
      await step();
      await button('I was right').press('Enter');
      await heading('Right');
    },
    'Why are units written upright?': async (prompt) => {
      let release;
      const held = new Promise((done) => (release = done));
      await app.unroute('**/judge');
      await app.route('**/judge', async (route) => {
        await held;
        await route.fulfill({ status: 503, json: { code: 'unavailable', message: 'the model took too long' } });
      });
      await reply('so that nobody mixes them up');
      await see('The AI reads your answer...');
      await asked(prompt);
      await announced('The AI reads your answer.');
      await step();
      await app.screenshot({ path: `${videos}/reading-1280.png` });
      release();
      await see('The model took too long.');
      await button('Compare it yourself').waitFor();
      await step();
      await app.screenshot({ path: `${videos}/slow-1280.png` });
      await theAI(ruled('right', 'You named what they are told from.'));
      await button('Try again').press('Enter');
      await heading('Right');
      await app.unroute('**/judge');
    },
    'How many base units are there?': async () => {
      await slipping();
      await reply('8');
      await heading('Not right');
      await asked('How many base units are there?');
      await app.unroute('**/v1/study/answers');
      await button('I was right').waitFor();
      await rewrite('How many units are base units?');
      ensure((await button('I was right').count()) === 0, 'a replaced question was overruled');
    },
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
      await app.unroute('**/judge');
      await reply('something else entirely');
      await see('No model is set up.');
      await button('Try again').waitFor();
      await step();
      await button('Compare it yourself').press('Enter');
      await heading('Were you right?');
      await asked('What is counted here?');
      await source();
      await step();
      await app.keyboard.press('1');
      await heading('Right');
    },
    'Which is derived?': async () => {
      await slipping();
      await guessing();
      await step();
      const sent = app.waitForRequest('**/v1/study/answers');
      await app.keyboard.press('1');
      const { help, taken_ms: taken } = (await sent).postDataJSON();
      await heading('Not right');
      await app.unroute('**/v1/study/answers');
      ensure(help === 'used' && taken >= 900, `a guess was sent as ${help}, ${taken} ms`);
      ensure((await button('I was right').count()) === 0, 'a choice was overruled');
      await rewrite('Which of these is a derived unit?');
    },
    'The unit ____ is the neutral element.': async () => {
      await step();
      await button('I do not know').press('Enter');
      await heading('Not right');
      ensure((await button('I was right').count()) === 0, 'a blank was overruled');
    },
  };
  kit.expect(/(failed|console) \/v1\/study\/answers.*ERR_FAILED/);
  kit.expect(/(status|console) \/v1\/study\/answers\/.+\/judge .*503/);
  await app.goto(`${base}#/books`);
  await app.locator('input[type=file]').setInputFiles(pdf);
  await button('Add book').click();
  await see('was added');
  await app.getByRole('link', { name: /^Open/ }).first().press('Enter');
  await app.getByRole('link', { name: 'Read', exact: true }).press('Enter');
  await kit.goTo(number);
  await see(kit.shown(number));
  await app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);
  await app.locator('#strip').focus();
  for (let i = 0; i < 12; i++) await app.keyboard.press('ArrowRight');
  for (let i = 0; i < 7; i++) await app.keyboard.press('Shift+ArrowRight');
  await button('Write one').click();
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
  await see('Eleven stops today');
  await step();
  await app.getByRole('link', { name: 'Set off', exact: true }).press('Enter');
  for (let turn = 1; turn <= 11; turn++) {
    await see(`Question ${turn} of 11`);
    const prompt = await app.locator('#question').innerText();
    const stood = await top();
    await answers[prompt](prompt);
    const stands = await top();
    ensure(prompt !== await app.locator('#question').innerText() || stands === stood, `the question moved from ${stood} to ${stands}`);
    prompts[turn] = prompt;
    if (turn === 1) await app.screenshot({ path: `${videos}/verdict-1280.png` });
    await goOn();
  }
  await heading('Done for now');
  await app.locator('.results').getByText('Partly right').waitFor();
  await app.locator('.results').getByText('Right, but a guess').waitFor();
  await see('Guessed right: 1');
  const counts = await app.locator('.counts').innerText();
  await everywhere('end');
  await app.screenshot({ path: `${videos}/done-1280.png`, fullPage: true });
  const summary = await app.locator('.study').innerText();
  await step();
  await app.getByRole('link', { name: 'Back to Today' }).press('Enter');
  await see('Four stops today');
  await step();

  await app.setViewportSize({ width: 390, height: 844 });
  await app.emulateMedia({ colorScheme: 'dark' });
  await step();
  return { prompts, summary, counts };
}
