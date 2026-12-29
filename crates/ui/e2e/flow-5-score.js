// Run on a program with an empty data folder. Settings: { base, pdf }. `pdf` has
// running text on page 30. The questions are made through the program itself.
async (kit) => {
  const { app, see, stage, link, heading, book, ensure, settings } = kit;
  const contents = [1, 2, 3].map((number) => ({
    format: 'typed', prompt: `What is the answer to question ${number}?`,
    accepted: [`answer ${number}`], wrong: ['no idea'],
  }));
  const score = async () => {
    await book('The SI').locator('strong').waitFor();
    return (await book('The SI').locator('.score').innerText()).split('\n').filter(Boolean);
  };
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await book('The SI').getByText('No questions yet').waitFor();
  await stage('no-questions');
  await kit.seed('The SI', 30, contents);
  await app.reload();
  await see('Points out of 100 show how much of a book you will still know in a month.');
  await see('0 of 3 questions answered');
  const before = await score();
  await stage('before');

  await link('Today').click();
  await link('Set off').click();
  for (let turn = 1; turn <= 3; turn++) {
    await see(`Question ${turn} of 3`);
    const prompt = await app.locator('#question').innerText();
    const number = prompt.match(/\d/)[0];
    await app.getByLabel('Your answer').fill(number === '3' ? 'no idea' : `answer ${number}`);
    await stage('asked');
    await app.keyboard.press('Enter');
    await heading(number === '3' ? 'Not right' : 'Right');
    const next = app.getByRole('button', { name: /^(Next question|Finish)$/ });
    await next.click();
    await next.waitFor({ state: 'detached' }).catch(() => {});
  }
  await heading('Done for now');
  await stage('done');
  await link('Books').click();
  await see('3 of 3 questions answered');
  await see('Nothing due now');
  const after = await score();
  ensure(parseInt(after[0], 10) > parseInt(before[0], 10), `points ${before[0]} then ${after[0]}`);
  await stage('after');
  return { before, after };
}
