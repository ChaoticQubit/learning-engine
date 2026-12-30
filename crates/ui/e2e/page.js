// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos, touch: true }. `pdf` has running text in the upper half of page `number`.
async (kit) => {
  const { app, context, ensure } = kit;
  const { base, pdf, videos, number = 30 } = kit.settings;
  const step = () => app.waitForTimeout(1000);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const shown = (number) => new RegExp(`^(Page|Sheet) ${number} of \\d+$`);
  const passage = () => app.locator('#picked-words').textContent();
  const settled = async (old, what) => {
    await app
      .waitForFunction((old) => {
        const said = document.querySelector('#picked-words').textContent;
        return said && said !== old;
      }, old)
      .catch(() => ensure(false, `no new passage after ${what}`));
    return passage();
  };
  const own = () => app.locator(`#sheet-${number - 1}`);
  // The middle of each word of the page, on the screen.
  const words = async () => {
    const view = await app.evaluate(async (number) => {
      const book = location.hash.split('/')[2];
      return (await fetch(`/v1/books/${book}/pages/${number - 1}`)).json();
    }, number);
    await app.waitForFunction((at) => document.querySelector(`#sheet-${at} img`)?.naturalHeight > 0, number - 1);
    await own().evaluate((sheet) => {
      sheet.scrollIntoView();
      window.scrollBy(0, -80);
    });
    const start = view.words.findIndex(
      ({ place }) => place.left > 0.2 && place.top > 0.1 && place.top < 0.4,
    );
    return async (index) => {
      const sheet = await own().boundingBox();
      const { place } = view.words[start + index];
      return {
        x: sheet.x + ((place.left + place.right) / 2) * sheet.width,
        y: sheet.y + ((place.top + place.bottom) / 2) * sheet.height,
      };
    };
  };
  const open = async () => {
    await app.locator('.where').click();
    await app.getByLabel(/^Go to (page|sheet)$/).fill(String(number));
    await app.getByLabel(/^Go to (page|sheet)$/).press('Enter');
    await app.locator('.where', { hasText: shown(number) }).waitFor();
  };
  await app.goto(`${base}#/books`);
  await app.locator('input[type=file]').setInputFiles(pdf);
  await app.getByRole('button', { name: 'Add book' }).click();
  await see('was added');
  await step();
  await app.getByRole('link', { name: /^Open/ }).first().press('Enter');
  await app.getByRole('link', { name: 'Read', exact: true }).press('Enter');
  await step();
  await open();
  await step();

  let at = await words();
  const from = await at(0);
  const to = await at(5);
  await app.mouse.move(from.x, from.y);
  await app.mouse.down();
  await app.mouse.move(to.x, to.y, { steps: 20 });
  await app.mouse.up();
  const dragged = await settled('', 'the drag');
  ensure(dragged.split(/\s+/).length === 6, `drag took: ${dragged}`);
  ensure((await app.getByRole('button', { name: 'Write one' }).count()) === 1, 'no bar at the words');
  await step();

  await app.locator('#strip').focus();
  await app.keyboard.press('Shift+ArrowRight');
  const longer = await settled(dragged, 'Shift and arrow');
  ensure(longer.startsWith(dragged), `longer: ${longer}`);
  await step();
  await app.keyboard.press('ArrowRight');
  ensure((await settled(longer, 'arrow')).split(/\s+/).length === 1, 'not one word');
  await step();
  await app.keyboard.press('Enter');
  ensure(await app.evaluate(() => !!document.activeElement.closest('#word-bar')), 'Enter did not open the bar');
  await app.keyboard.press('Escape');
  await app.locator('#strip').focus();
  await app.keyboard.press('Escape');
  ensure((await app.locator('#word-bar').count()) === 0, 'Escape kept the words');
  const before = await app.evaluate(() => scrollY);
  await app.keyboard.press('PageDown');
  await step();
  ensure((await app.evaluate(() => scrollY)) > before, 'Page Down did not scroll');

  await app.setViewportSize({ width: 390, height: 844 });
  await app.emulateMedia({ colorScheme: 'dark' });
  await step();
  await app.reload();
  await app.locator('.sheet img').first().waitFor();
  await step();
  await open();
  at = await words();
  const cdp = await context.newCDPSession(app);
  const touch = (type, point) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: point ? [point] : [] });
  const first = await at(0);
  const still = await app.evaluate(() => scrollY);
  await touch('touchStart', first);
  for (let i = 1; i <= 10; i++) await touch('touchMove', { x: first.x, y: first.y - i * 20 });
  await touch('touchEnd');
  await step();
  ensure((await app.evaluate(() => scrollY)) > still, 'a finger did not scroll');
  ensure((await passage()) === '', 'a finger that scrolled picked words');
  at = await words();
  const chosen = await at(0);
  const last = await at(4);
  await touch('touchStart', chosen);
  await app.waitForTimeout(800);
  for (let i = 1; i <= 10; i++) {
    await touch('touchMove', {
      x: chosen.x + ((last.x - chosen.x) * i) / 10,
      y: chosen.y + ((last.y - chosen.y) * i) / 10,
    });
  }
  await touch('touchEnd');
  const swept = await settled('', 'the long press');
  ensure(swept.split(/\s+/).length === 5, `finger drag took: ${swept}`);
  await step();
  const margin = await own().boundingBox();
  const away = { x: margin.x + 4, y: chosen.y };
  await touch('touchStart', away);
  await touch('touchEnd');
  await step();
  ensure((await app.locator('#word-bar').count()) === 0, 'a tap kept the words');
  return { dragged, longer, swept };
}
