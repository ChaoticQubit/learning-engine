// The whole way from a video to the marks in it. Run on a program started with
// `--videos` on an empty data folder, after `film.py` made the video. Settings:
// { base, entry, video }. The routes for questions from marks are answered
// here until the program has them. The film has underlines only, which are all
// sure, so one mark is made unsure here.
async (kit) => {
  const { app, context, ensure, see, button, link, stage, settings, expect } = kit;
  const file = () => app.locator('.filming input[type=file]');
  const asked = { state: 'idle', marks: 0, marks_done: 0, questions: 0, without: 0, failure: null };
  await context.route('**/marks/questions', (route) => {
    if (route.request().method() !== 'POST') return route.fulfill({ json: asked });
    Object.assign(asked, { state: 'writing', marks: 3 });
    return route.fulfill({ status: 204 });
  });
  await context.route('**/marks/questions/stop', (route) => {
    asked.state = 'stopped';
    return route.fulfill({ status: 204 });
  });
  let doubted;
  await context.route('**/marks', async (route) => {
    const reply = await route.fetch();
    const marks = await reply.json();
    doubted ??= marks.at(-1)?.id;
    for (const mark of marks) if (mark.id === doubted) mark.sure = 0.3;
    await route.fulfill({ response: reply, json: marks });
  });
  const states = () =>
    app.evaluate(async () => {
      const book = location.hash.split('/')[2];
      const marks = await (await fetch(`/v1/books/${book}/marks`)).json();
      return marks.map((mark) => mark.state).sort().join(' ');
    });
  const expectStates = async (wanted) => {
    let now;
    for (let tries = 0; tries < 50 && now !== wanted; tries++) {
      now = await states();
      if (now !== wanted) await app.waitForTimeout(100);
    }
    ensure(now === wanted, `the marks are ${now}`);
  };
  await app.goto(`${settings.base}/#/books`);
  await link('Open Marked pages').click();
  await see('Film one page after another.');
  await stage('book-add');

  const net = await context.newCDPSession(app);
  const speed = (up) =>
    net.send('Network.emulateNetworkConditions', { offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: up });
  await speed(60000);
  expect(/failed \/v1\/books\/[^ ]+\/videos net::ERR_ABORTED/);
  await file().setInputFiles(settings.video);
  await see('Sending your video');
  await app.waitForFunction(() => document.querySelector('progress').value > 0);
  await stage('sending');
  await button('Stop').click();
  await see('Film one page after another.');
  await stage('stopped-sending');
  await speed(-1);

  expect(/failed \/v1\/books\/[^ ]+\/videos net::ERR_FAILED/);
  expect(/console \/v1\/books\/[^ ]+\/videos .*ERR_FAILED/);
  const cut = (route) => (route.request().method() === 'POST' ? route.abort() : route.continue());
  await context.route('**/videos', cut);
  await file().setInputFiles(settings.video);
  await see('The connection broke');
  await stage('broken');
  await context.unroute('**/videos', cut);
  await button('Send it again').click();

  await app.locator('[role=status] h1').waitFor();
  await stage('reading');
  const read = await app.locator('[role=status] h1').innerText();
  await link('Back to the book').click();
  await app.locator('.marks-entry a').waitFor();
  await stage('book-reading');
  await app.reload();
  await app.locator('.marks-entry a').click();
  await see('4 marks to look over');
  await see('Is this a mark?');
  await app.locator('.look-over mark').first().waitFor();
  await stage('look');

  const page = button('Sheet 1 of the PDF').last();
  await page.press('Enter');
  await app.locator('dialog img').waitFor();
  await stage('page');
  await app.keyboard.press('Escape');
  await app.locator('dialog').waitFor({ state: 'detached' });
  ensure(await page.evaluate((one) => one === document.activeElement), 'the focus did not come back');

  const out = button('Leave out').first();
  await out.press('Enter');
  await see('Left out');
  await stage('left-out');
  await button('Put it back').press('Enter');
  await button('Put it back').waitFor({ state: 'detached' });
  await out.press('Enter');
  await see('Left out');
  await app.locator('.gave-nothing summary').press('Enter');
  await stage('gave-nothing');

  await button('Make the questions').press('Enter');
  await see('Writing questions for 3 marks');
  const after = await states();
  ensure(after === 'kept kept removed waiting', `the marks are ${after}`);
  await stage('writing');
  const content = { format: 'typed', prompt: 'What does an education of attention improve?', accepted: ['judgment'], wrong: [] };
  await kit.seed('Marked pages', 1, [content]);
  Object.assign(asked, { marks_done: 1, questions: 1 });
  await button('Practise these').waitFor();
  await stage('first-question');
  await button('Stop').press('Enter');
  await see('Stopped');
  await stage('stopped');
  await button('Go on').press('Enter');
  await see('Writing questions for 3 marks');
  await app.reload();
  await see('Writing questions for 3 marks');
  Object.assign(asked, { state: 'done', marks_done: 3, without: 2 });
  await see('1 question from your marks');
  await see('Is this a mark?');
  await button('Practise these').waitFor();
  await stage('written');
  const decided = async (name, states_after) => {
    await button(name).press('Enter');
    await app.locator('.unsure button[aria-pressed=true]', { hasText: name }).waitFor();
    await expectStates(states_after);
  };
  await decided('Keep', 'kept kept kept removed');
  await button('Make the questions').waitFor();
  await stage('unsure-kept');
  await decided('Remove', 'kept kept removed removed');
  await button('Make the questions').waitFor({ state: 'detached' });
  await stage('unsure-removed');
  await button('Practise these').press('Enter');
  await see('Question 1 of 1');
  await stage('practise');
  return { read };
}
