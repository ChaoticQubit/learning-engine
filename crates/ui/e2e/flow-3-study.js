// Run on a program with an empty data folder and no model. Settings: { base, pdf }. `pdf` has
// running text on page 30. The questions are made through the program itself.
// The wrong one is due ten minutes later, to the next whole minute, by the
// clock of the program, so the script waits eleven.
async (kit) => {
  const { app, see, stage, button, link, heading, ensure, settings } = kit;
  const typed = (prompt, answer, wrong = []) => ({
    format: 'typed', prompt, accepted: [answer], wrong,
  });
  const derived = { format: 'choice', options: ['the metre', 'the newton'], right: 1 };
  const contents = [
    { ...typed('Which unit measures a plane angle?', 'radian'), about: 'Plane and solid angles' },
    { ...derived, prompt: 'Which is a derived unit?', about: 'Derived units are defined' },
    { ...typed('What is counted here?', 'molecules'), about: 'Examples are a number' },
    { ...typed('How many derived units have special names?', '22', ['29']), about: 'Some of the coherent' },
  ];
  const reply = async (words) => {
    await app.getByLabel('Your answer').fill(words);
    await kit.pause();
    await app.keyboard.press('Enter');
  };
  const answers = {
    'Which unit measures a plane angle?': async () => {
      await reply('radian');
      await heading('Right');
    },
    'Which is a derived unit?': async () => {
      await app.keyboard.press('1');
      await heading('Not right');
      ensure((await button('I was right').count()) === 0, 'a choice was overruled');
    },
    'What is counted here?': async () => {
      await reply('particles of a gas');
      await see('No model is set up.');
      await stage('no-ai');
      await button('Compare it yourself').click();
      await heading('Were you right?');
      await stage('unsure');
      await app.getByRole('button', { name: 'I knew it' }).click();
      await heading('Right');
    },
    'How many derived units have special names?': async () => {
      await reply('29');
      await heading('Not right');
      await stage('not-right');
      await button('I was right').click();
      await heading('Right');
    },
  };
  kit.expect(/(status|console) \/v1\/study\/answers\/.+\/judge .*503/);
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await kit.seed('The SI', 30, contents);
  await link('Today').click();
  await see('Four stops today');
  await stage('today');
  await link('Set off').click();
  for (let turn = 1; turn <= 4; turn++) {
    await see(`Question ${turn} of 4`);
    const prompt = await app.locator('#question').innerText();
    await stage('asked');
    await answers[prompt]();
    await stage('verdict');
    const next = app.getByRole('button', { name: /^(Next question|Finish)$/ });
    await next.click();
    await next.waitFor({ state: 'detached' }).catch(() => {});
  }
  await heading('Done for now');
  await see('Right: 3');
  await see('Not right: 1');
  await see(/Not right, in 1[01] minutes/);
  await stage('done');
  await link('Back to Today').click();
  await see('Nothing is due');
  await stage('nothing-due');
  await kit.waiting(() => app.waitForTimeout(11 * 60 * 1000 + 5000));
  await app.reload();
  await see('One stop today');
  await stage('one-waits');
  await link('Set off').click();
  await see('Question 1 of 1');
  const back = await app.locator('#question').innerText();
  ensure(back === 'Which is a derived unit?', `came back: ${back}`);
  await stage('came-back');
  await app.keyboard.press('2');
  await heading('Right');
  await stage('right-now');
  return { back };
}
