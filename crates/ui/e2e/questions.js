// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos }. `pdf` has running text in the upper half of page
// `number`.
async (kit) => {
  const { app, ensure, button, field } = kit;
  const { base, pdf, videos, number = 30 } = kit.settings;
  const step = () => app.waitForTimeout(1000);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const focused = async (name) => {
    await app.waitForFunction(
      (wanted) => {
        const at = document.activeElement;
        return (at.getAttribute('aria-label') ?? at.textContent) === wanted;
      },
      name,
      { timeout: 5000 },
    );
  };
  const choose = async (words) => {
    await app.locator('#sheet').focus();
    await app.keyboard.press('Escape');
    for (let i = 0; i < 12; i++) await app.keyboard.press('ArrowRight');
    for (let i = 1; i < words; i++) await app.keyboard.press('Shift+ArrowRight');
    await app.locator('.passage blockquote').waitFor();
    await button('Make a question').waitFor();
    await app.locator('#sheet').focus();
    await app.keyboard.press('Enter');
    await app.getByRole('heading', { name: 'New question' }).waitFor();
    await step();
  };
  const save = async () => {
    await button('Save').press('Enter');
    await see('Question saved.');
    await step();
  };
  kit.expect(/(failed|console) \/v1\/.*restore.*ERR_FAILED/);
  kit.expect(/(failed|console) \/v1\/questions.*ERR_FAILED/);
  await app.goto(`${base}#/books`);
  await app.locator('input[type=file]').setInputFiles(pdf);
  await button('Add book').click();
  await see('was added');
  await app.getByRole('link', { name: /^Open/ }).first().press('Enter');
  await app.getByRole('link', { name: 'Read', exact: true }).press('Enter');
  await app.getByLabel(/^Go to (page|sheet)$/).fill(String(number));
  await app.getByLabel(/^Go to (page|sheet)$/).press('Enter');
  await see(kit.shown(number));
  await app.waitForFunction(() => document.querySelector('#sheet img')?.naturalHeight > 0);
  await step();

  await choose(8);
  await button('Save').press('Enter');
  await see('Write the question.');
  await field('Question').fill('What is this about?');
  await field('Answer').fill('units');
  await step();
  let lose;
  const slow = new Promise((resolve) => (lose = resolve));
  await app.route('**/v1/questions', async (route) => {
    await slow;
    await route.abort();
  });
  await field('Answer').press('Enter');
  await app.locator('button[type=submit]:disabled').waitFor();
  ensure(await field('Question').isDisabled(), 'words typed while saving would be lost');
  lose();
  await app.waitForFunction(() => document.activeElement.getAttribute('role') === 'alert');
  ensure((await field('Question').inputValue()) === 'What is this about?', 'the question is gone');
  await app.unroute('**/v1/questions');
  await step();
  await save();

  await choose(8);
  await field('Blank a word').check();
  await app.locator('.gap-words button').nth(2).press('Enter');
  await step();
  await save();

  await choose(6);
  await field('Choose one').check();
  await field('Question').fill('Which one?');
  await field('Right answer').fill('this one');
  await field('Wrong answers, one on each line').fill('that one\nanother');
  await step();
  await save();

  await app.getByRole('link', { name: 'See the questions of this book' }).press('Enter');
  await app.locator('.question').nth(2).waitFor();
  await step();

  await kit.unfold();
  await button('Edit: What is this about?').press('Enter');
  await button('Cancel').press('Enter');
  await focused('Edit: What is this about?');
  await kit.unfold();
  await button('Edit: What is this about?').press('Enter');
  await see('Saving starts the progress of this question again.');
  await field('Question').fill('What is this page about?');
  await step();
  await button('Save').press('Enter');
  await see('What is this page about?');
  await focused('Edit: What is this page about?');
  ensure((await app.locator('.question').count()) === 3, 'the old version still shows');
  await step();

  await kit.unfold();
  await app.getByRole('button', { name: /^Edit: are also/ }).press('Enter');
  const pressed = await app.locator('.gap-words [aria-pressed="true"]').innerText();
  await button('Cancel').press('Enter');
  await kit.unfold();
  await button('Edit: What is this page about?').press('Enter');
  await kit.unfold();
  await button('Edit: Which one?').press('Enter');
  const choice = app.locator('form').filter({ has: field('Right answer') });
  await choice.getByText('Question', { exact: true }).click();
  await app.keyboard.press('End');
  await app.keyboard.type(' Really?');
  const prompt = await choice.getByLabel('Question', { exact: true }).inputValue();
  ensure(prompt === 'Which one? Really?', `a label of another form: ${prompt}`);
  ensure((await field('Right answer').inputValue()) === 'this one', 'the choice was not kept');
  await step();
  await app.setViewportSize({ width: 390, height: 844 });
  await app.screenshot({ path: `${videos}/edit-390.png`, fullPage: true });
  await app.setViewportSize({ width: 1280, height: 800 });
  await choice.getByRole('button', { name: 'Cancel' }).press('Enter');
  await button('Cancel').press('Enter');

  await kit.unfold();
  await button('Remove: Which one?').press('Enter');
  await see('Removed.');
  await step();
  await focused('Undo: Which one?');
  await app.route('**/restore', (route) => route.abort());
  await button('Undo: Which one?').press('Enter');
  await app.getByRole('alert').waitFor();
  await button('Undo: Which one?').waitFor();
  await step();
  await app.unroute('**/restore');
  await button('Undo: Which one?').press('Enter');
  await focused('Remove: Which one?');
  await step();

  await kit.unfold();
  await button('Remove: What is this page about?').press('Enter');
  await see('Removed.');
  await step();
  await app.reload();
  await app.locator('.question').first().waitFor();
  const left = await app.locator('.question').count();
  ensure(left === 2, `after a reload ${left} are listed`);
  await step();

  await app.setViewportSize({ width: 390, height: 844 });
  await app.emulateMedia({ colorScheme: 'dark' });
  await step();
  return { pressed, texts: await app.locator('.question-text').allInnerTexts() };
}
