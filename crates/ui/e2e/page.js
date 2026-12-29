// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos, touch: true }. `pdf` has running text in the upper half of page `number`.
async (kit) => {
  const { app, context, ensure } = kit;
  const { base, pdf, videos, number = 30 } = kit.settings;
  const step = () => app.waitForTimeout(1000);
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 60000 });
  const shown = (number) => new RegExp(`^(Page|Sheet) ${number}( of the PDF)? · `);
  const passage = () => app.locator('.passage blockquote').innerText();
  const settled = async (old, what) => {
    await app
      .waitForFunction((old) => {
        const quote = document.querySelector('.passage blockquote');
        return quote && quote.innerText !== old;
      }, old)
      .catch(() => ensure(false, `no new passage after ${what}`));
    return passage();
  };
  // The middle of each word of the shown page, on the screen.
  const words = async () => {
    const view = await app.evaluate(async () => {
      const [, , book, , n] = location.hash.split('/');
      return (await fetch(`/v1/books/${book}/pages/${n - 1}`)).json();
    });
    await app.waitForFunction(() => document.querySelector('#sheet img')?.naturalHeight > 0);
    await app.locator('#sheet').evaluate((sheet) => sheet.scrollIntoView());
    const start = view.words.findIndex(
      ({ place }) => place.left > 0.2 && place.top < 0.5,
    );
    return async (index) => {
      const sheet = await app.locator('#sheet').boundingBox();
      const { place } = view.words[start + index];
      return {
        x: sheet.x + ((place.left + place.right) / 2) * sheet.width,
        y: sheet.y + ((place.top + place.bottom) / 2) * sheet.height,
      };
    };
  };
  const open = async () => {
    await app.getByLabel(/^Go to (page|sheet)$/).fill(String(number));
    await app.getByLabel(/^Go to (page|sheet)$/).press('Enter');
    await see(shown(number));
    await app.locator('#sheet img').waitFor();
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
  ensure((await app.locator('.underline').count()) > 0, 'no underline');
  await step();

  await app.locator('#sheet').focus();
  await app.keyboard.press('Shift+ArrowRight');
  const longer = await settled(dragged, 'Shift and arrow');
  ensure(longer.startsWith(dragged), `longer: ${longer}`);
  await step();
  await app.keyboard.press('ArrowRight');
  ensure((await settled(longer, 'arrow')).split(/\s+/).length === 1, 'not one word');
  await step();
  await app.getByRole('button', { name: 'One word more' }).press('Enter');
  await step();
  await app.keyboard.press('Escape');
  await app.locator('#sheet').focus();
  await app.keyboard.press('PageDown');
  await see(shown(number + 1));
  await app
    .waitForFunction(() => document.activeElement.id === 'sheet')
    .catch(() => ensure(false, 'the focus left the words'));
  await step();

  await app.setViewportSize({ width: 390, height: 844 });
  await app.emulateMedia({ colorScheme: 'dark' });
  await app.reload();
  await app.locator('#sheet img').waitFor();
  await step();
  at = await words();
  const cdp = await context.newCDPSession(app);
  const touch = (type, point) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: point ? [point] : [] });
  const first = await at(0);
  await touch('touchStart', first);
  await touch('touchEnd');
  const tapped = await settled('', 'the tap');
  ensure(tapped.split(/\s+/).length === 1, `tap took: ${tapped}`);
  await step();
  const chosen = await at(0);
  const last = await at(4);
  await touch('touchStart', chosen);
  for (let i = 1; i <= 10; i++) {
    await touch('touchMove', {
      x: chosen.x + ((last.x - chosen.x) * i) / 10,
      y: chosen.y + ((last.y - chosen.y) * i) / 10,
    });
  }
  await touch('touchEnd');
  const swept = await settled(tapped, 'the finger drag');
  ensure(swept.split(/\s+/).length === 5, `finger drag took: ${swept}`);
  await step();
  return { dragged, longer, tapped, swept };
}
