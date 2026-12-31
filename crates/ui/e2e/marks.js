// The whole way from a video to a round on the questions of its marks. Run on
// a program started with `--videos` and a model, on an empty data folder, after
// `film.py` made the video. Settings: { base, entry, video }. The film has
// underlines only, which are all sure, so one mark is made unsure here.
async (kit) => {
  const { app, context, ensure, see, button, link, stage, settings, expect } = kit;
  const file = () => app.locator('.filming input[type=file]');
  let doubted;
  await context.route('**/marks', async (route) => {
    const reply = await route.fetch();
    if (!reply.ok()) return route.fulfill({ response: reply });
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
  const api = (path, body) =>
    app.evaluate(
      async ({ path, body }) => {
        const book = location.hash.split('/')[2];
        const headers = { 'content-type': 'application/json' };
        const sent = body ? { method: 'POST', headers, body: body.replaceAll('BOOK', book) } : {};
        const at = path.startsWith('/') ? path : `/v1/books/${book}/${path}`;
        return (await fetch(at, sent)).json();
      },
      { path, body: body && JSON.stringify(body) },
    );
  const round = (marked) =>
    api('/v1/study/rounds', { scope: [{ book: 'BOOK', marked }], limit: 100 });
  const unasked = async () => {
    const marks = await api('marks');
    return marks.filter((mark) => mark.state === 'kept' && mark.questions === 0).length;
  };
  const written = async () => {
    const title = app.getByText(/^(Questions from your marks|No question came of your marks)$/);
    await kit.waiting(() => title.first().waitFor({ timeout: 900000 }));
  };
  const listed = async () => {
    const { total, cards } = await round(true);
    const name = new RegExp(`^Practise these ${total}$`);
    await app.getByRole('button', { name }).waitFor();
    const rows = await app.locator('.proposed-marks li').count();
    ensure(rows === total && cards.length === total, `${rows} rows for ${total} questions`);
    return total;
  };
  const inReach = async () => {
    const size = app.viewportSize();
    await app.setViewportSize({ width: size.width, height: 420 });
    await app.evaluate(() => scrollTo(0, 0));
    const make = button('Make the questions');
    const rows = app.locator('.look-over ul button');
    await rows.first().evaluate((one) => one.closest('ul').scrollIntoView());
    const seen = await make.evaluate((one) => {
      const { top, bottom } = one.getBoundingClientRect();
      return top >= 0 && bottom <= innerHeight;
    });
    ensure(seen, 'the button is out of sight');
    ensure((await make.count()) === 1, 'there are two buttons');
    await app.evaluate(() => scrollTo(0, 0));
    await rows.first().focus();
    const hidden = [];
    for (let at = 0; at < (await rows.count()); at++) {
      const under = await app.evaluate(() => {
        const one = document.activeElement;
        const bar = document.querySelector('.look-over .make').getBoundingClientRect();
        const box = one.getBoundingClientRect();
        return !one.closest('.make') && box.bottom > bar.top + 1 && box.top < bar.bottom;
      });
      if (under) hidden.push(at);
      await app.keyboard.press('Tab');
    }
    ensure(hidden.length === 0, `controls under the button: ${hidden}`);
    await app.screenshot({ path: `${settings.shots}-${size.width}${settings.dark ? '-dark' : ''}-reach.png` });
    await app.setViewportSize(size);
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

  await inReach();
  await button('Make the questions').press('Enter');
  await see('Writing questions for 2 marks');
  const after = await states();
  ensure(after === 'kept kept removed waiting', `the marks are ${after}`);
  await stage('writing');
  await button('Stop').press('Enter');
  await see('Stopped');
  await stage('stopped');
  await button('Go on').press('Enter');
  await see('Writing questions for');
  await app.reload();
  await written();
  await see('Is this a mark?');
  const first = await listed();
  ensure(first > 0, 'the model wrote no question');
  await stage('written');
  await speed(60000);
  await app.locator('.gave-nothing input[type=file]').setInputFiles(settings.video);
  await see('Sending your video');
  await button('Stop').click();
  await written();
  await speed(-1);

  await button('Keep').press('Enter');
  await app.locator('.unsure button[aria-pressed=true]', { hasText: 'Keep' }).waitFor();
  await expectStates('kept kept kept removed');
  await button('Make the questions').waitFor();
  await stage('unsure-kept');
  const left = await unasked();
  const again = button(`Try ${left} mark${left === 1 ? '' : 's'} again`);
  await link('Back to the book').click();
  await link('Your marks').waitFor();
  ensure((await app.locator('main .main').count()) === 1, 'the book has more than one gold button');
  await stage('book-after');
  await link('Your marks').click();
  await again.waitFor();
  ensure(!(await again.evaluate((one) => one.classList.contains('main'))), 'trying again is gold');
  await stage('try-again');
  await again.press('Enter');
  await see(`Writing questions for ${left} mark`);
  await written();
  const all = await listed();
  ensure(all >= first, `${all} questions after ${first}`);
  await stage('tried-again');

  const content = { format: 'typed', prompt: 'Which word names no mark?', accepted: ['this'], wrong: [] };
  await kit.seed('Marked pages', 1, [content]);
  const [marked, whole] = [await round(true), await round(false)];
  ensure(marked.total === all && whole.total === all + 1, `${marked.total} of ${whole.total}`);
  const without = await unasked();
  await app.reload();
  await app.getByRole('button', { name: /^Practise these/ }).press('Enter');
  await see(`Question 1 of ${all}`);
  await stage('practise');
  return { read, first, all, left, without };
}
