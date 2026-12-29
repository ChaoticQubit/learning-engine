// Run on a program started with --ollama and an empty data folder. Settings:
// { base, pdf, videos }. Page 41 of `pdf` has running text of fewer than 2,000
// characters. A model may give no good question; run it again then.
async (kit) => {
  const { app, see, stage, button, link, heading, ensure, settings } = kit;
  const cards = app.locator('.proposals li');
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await see('The AI can make questions from any page of a book.');
  await kit.openBook('The SI');
  await kit.toPage(41);
  const ask = button('Make questions from this page');
  await ask.waitFor();
  const box = await ask.boundingBox();
  ensure(box.y + box.height <= app.viewportSize().height, 'the button is out of sight');
  await see('About the whole of this page.');
  await stage('page');
  await ask.click();
  await button('Stop waiting').waitFor();
  await stage('waiting');
  await kit.waiting(() => button('Stop waiting').waitFor({ state: 'detached', timeout: 130000 }));
  await see('Written by the AI on this computer. It may be wrong');
  const proposed = await cards.count();
  ensure(proposed > 0, 'no proposals; run again');
  ensure((await app.locator('.proposals li .quoted').count()) >= proposed, 'a proposal without words');
  await stage('proposed');

  await kit.choose(5, 8);
  await button('Make questions from the picked words').waitFor();
  await see('About the words you picked.');
  ensure((await cards.count()) === proposed, 'picking words lost the proposals');
  await stage('picked');

  const first = cards.nth(0);
  await first.getByRole('button', { name: /^Change: / }).click();
  await heading('Change the proposal');
  await stage('changing');
  await button('Cancel').click();
  const answer = (await first.innerText()).match(/^Answer: (.*)$/m)[1];
  await first.getByRole('button', { name: /^Keep: / }).click();
  await first.getByText('Kept.').waitFor();
  await stage('kept');

  await link('Today').click();
  await see('1 question waits.');
  await link('Study').click();
  await see('Question 1 of 1');
  await stage('asked');
  const typed = app.getByLabel('Your answer');
  if (await typed.count()) {
    await typed.fill(answer);
    await kit.pause();
    await typed.press('Enter');
  } else {
    await app.locator('.options button', { hasText: answer }).click();
  }
  await heading('Right');
  await stage('right');
  await button('Finish').click();
  await heading('Done for now');
  await stage('done');
  return { proposed, answer };
}
