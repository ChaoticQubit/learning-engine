// The whole way from a video to the marks in it. Run on a program started with
// `--videos` on an empty data folder, after `film.py` made the video. Settings:
// { base, entry, video }. The routes for questions from marks are answered
// here until the program has them.
async (kit) => {
  const { app, context, ensure, see, button, link, stage, settings, expect } = kit;
  const file = () => app.locator('.filming input[type=file]');
  await context.route('**/marks/questions', (route) =>
    route.fulfill({ json: { state: 'idle', marks: 0, marks_done: 0, questions: 0, without: 0, failure: null } }),
  );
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
  await see('Your marks');
  await stage('found');
  ensure(read.length > 0, 'the step was said');
  return { read };
}
