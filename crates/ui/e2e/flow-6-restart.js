// Run on a program that program.sh started with an empty data folder. Settings:
// { base, pdf, control }. `pdf` has running text on page 30.
async (kit) => {
  const { app, see, stage, button, link, heading, ensure, settings } = kit;
  const contents = ['radian', 'newton', 'hertz'].map((unit) => ({
    format: 'typed', prompt: `Type the word ${unit}.`, accepted: [unit], wrong: [],
  }));
  const texts = async (selector) => {
    await app.locator(selector).first().waitFor();
    return app.locator(selector).allInnerTexts();
  };
  const all = async (round) => {
    await link('Books').click();
    await app.locator('.book strong').waitFor();
    const books = await texts('.book');
    await stage(`books-${round}`);
    await link('Open The SI').click();
    await link('Questions').click();
    const questions = await texts('.question');
    await stage(`questions-${round}`);
    await link('Today').click();
    await see('One stop today');
    await stage(`today-${round}`);
    return { books, questions };
  };
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await kit.seed('The SI', 30, contents);
  await link('Today').click();
  await link('Set off').click();
  for (let turn = 1; turn <= 2; turn++) {
    await see(`Question ${turn} of 3`);
    const prompt = await app.locator('#question').innerText();
    await app.getByLabel('Your answer').fill(prompt.match(/word (\w+)/)[1]);
    await app.keyboard.press('Enter');
    await heading('Right');
    await button('Next question').click();
  }
  await see('Question 3 of 3');
  const before = await all('before');

  kit.expect(/(failed|console) \/(v1\/|favicon).*ERR_(CONNECTION_REFUSED|EMPTY_RESPONSE)/);
  await kit.program('stop');
  await link('Books').click();
  await see('The program is not running.');
  await stage('stopped');
  await kit.program('start');
  kit.expect(/(status|console) \/v1\/.*401/);
  await button('Try again').click();
  await see('This window cannot use the app.');
  await stage('earlier-key');
  await kit.enter();
  await see('2 of 3 questions answered');
  await app.reload();
  const after = await all('after');
  ensure(JSON.stringify(after) === JSON.stringify(before), `${JSON.stringify({ before, after })}`);
  return { after };
}
