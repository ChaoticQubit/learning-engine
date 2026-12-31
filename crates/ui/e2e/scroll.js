// Run on a program with an empty data folder. Settings for compose.sh:
// { base, pdf, videos, touch: true }, and `phone` and `dark` for the other
// runs. `pdf` has 700 pages with running text from the top of each.
async (kit) => {
  const { app, context, ensure, see, stage, button, settings } = kit;
  const asked = [];
  app.on('request', (request) => {
    const page = request.url().match(/\/pages\/(\d+)\/picture/);
    if (page) asked.push(Number(page[1]) + 1);
  });
  let loading = 0;
  app.on('request', () => loading++);
  app.on('requestfinished', () => loading--);
  app.on('requestfailed', () => loading--);
  const quiet = async () => {
    const until = Date.now() + 30000;
    for (let calm = 0; calm < 4; calm = loading === 0 ? calm + 1 : 0) {
      ensure(Date.now() < until, `${loading} requests did not end`);
      await app.waitForTimeout(100);
    }
  };
  const shown = () => app.locator('.where').textContent();
  const sharp = () =>
    app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);
  const mounted = () => app.evaluate(() => document.querySelectorAll('.leaf').length);
  const place = () => app.evaluate(() => Math.round(scrollY));
  const picked = () => app.locator('#picked-words').textContent();
  const picks = async (what) => {
    await app
      .waitForFunction(() => document.querySelector('#picked-words').textContent !== '')
      .catch(() => ensure(false, `${what} picked nothing`));
    await button('Write one').waitFor();
    return picked();
  };
  const letGo = async () => {
    await app.locator('#strip').focus();
    await app.keyboard.press('Escape');
    await button('Write one').waitFor({ state: 'detached' });
  };
  const growsWhileLoading = async () => {
    const full = app.viewportSize();
    await app.setViewportSize({ width: 300, height: full.height });
    let grown;
    await app.route(/\/pages\/609\/picture/, async (route) => {
      grown ??= app.setViewportSize(full).then(() => app.waitForTimeout(500));
      await grown;
      await route.continue();
    });
    await kit.goTo(610);
    await app.locator('.where', { hasText: 'Sheet 610 of 700' }).waitFor();
    await app
      .waitForFunction(() => {
        const picture = document.querySelector('.leaf.here img');
        return picture?.naturalHeight >= picture?.getBoundingClientRect().height * devicePixelRatio;
      })
      .catch(() => ensure(false, 'a page that loaded while the window grew stayed blurred'));
    ensure(grown, 'the page was loaded before the window grew');
    await app.unroute(/\/pages\/609\/picture/);
  };
  const cdp = await context.newCDPSession(app);
  const fingers = (type, ...points) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : points });
  const fits = async () => {
    const [screen, list, pages] = await app.evaluate(() => {
      const strip = document.querySelector('#strip-scroll');
      const sheets = [...document.querySelectorAll('.sheet')].map((sheet) => sheet.getBoundingClientRect());
      return [
        document.documentElement.scrollWidth - innerWidth,
        strip.scrollWidth - strip.clientWidth,
        sheets.filter(({ left, right }) => left < 0 || right > innerWidth).length,
      ];
    });
    ensure(screen <= 0 && list <= 0 && pages === 0, `too wide: screen ${screen}, list ${list}, ${pages} pages cut`);
  };
  const scale = () => app.evaluate(() => visualViewport.scale);
  const pinch = async (rest) => {
    const at = { x: 195, y: 420 };
    const pair = (apart) => [{ ...at, x: at.x - apart, id: 1 }, { ...at, x: at.x + apart, id: 2 }];
    await fingers('touchStart', pair(20)[0]);
    await fingers('touchStart', ...pair(20));
    await app.waitForTimeout(rest);
    for (let i = 1; i <= 10; i++) {
      await fingers('touchMove', ...pair(20 + i * 10));
      await app.waitForTimeout(30);
    }
    await app.waitForTimeout(300);
    await fingers('touchMove', ...pair(120));
    await fingers('touchEnd');
    await app.waitForTimeout(800);
    return scale();
  };
  // A word in the upper half of what is seen, and where a finger meets it just
  // under its box. A touch is told from the corner of what an enlarged screen
  // shows, in the points of the page.
  const under = async () => {
    const view = await app.evaluate(async () => {
      const book = location.hash.split('/')[2];
      return (await fetch(`/v1/books/${book}/pages/500`)).json();
    });
    if ((await scale()) === 1) {
      await app.locator('#sheet-500').evaluate((sheet) => scrollBy(0, sheet.getBoundingClientRect().top - 100));
      await app.waitForTimeout(500);
    }
    const box = await app.locator('#sheet-500').evaluate((sheet) => sheet.getBoundingClientRect().toJSON());
    const [left, top, zoom] = await app.evaluate(() => [visualViewport.offsetLeft, visualViewport.offsetTop, visualViewport.scale]);
    const [wide, high] = [app.viewportSize().width / zoom, app.viewportSize().height / zoom];
    for (const { place, range } of view.words) {
      const middle = box.x + ((place.left + place.right) / 2) * box.width;
      const point = { x: middle - left, y: box.y + place.bottom * box.height + 1 - top };
      if (point.x > wide * 0.15 && point.x < wide * 0.85 && point.y > high * 0.2 && point.y < high * 0.5) {
        const word = [...view.text].slice(range.start, range.end).join('');
        return { word, point, height: (place.bottom - place.top) * box.height * zoom };
      }
    }
    ensure(false, 'no word to tap');
  };
  const tap = async (point) => {
    await fingers('touchStart', point);
    await fingers('touchEnd');
    await app.waitForTimeout(500);
  };
  const tapsTake = async (when) => {
    const meant = await under();
    ensure(meant.height < 24, `${when}: the word is ${meant.height} high`);
    await tap(meant.point);
    const got = await picks(`a tap ${when}`);
    ensure(got === meant.word, `a tap ${when} took "${got}" for "${meant.word}"`);
    await stageOrShot(`tapped-${when}`);
    await tap(meant.point);
    await button('Write one').waitFor({ state: 'detached' });
  };
  const stageOrShot = async (name) => {
    if ((await scale()) === 1) return stage(name);
    const size = `${app.viewportSize().width}${settings.dark ? '-dark' : ''}`;
    await app.screenshot({ path: `${settings.shots}-${size}-${name}.png` });
  };
  const onPhone = async () => {
    const [side, tall] = await app.evaluate(() => {
      const picture = document.querySelector('.leaf.here img');
      return [picture.naturalHeight, picture.getBoundingClientRect().height * devicePixelRatio];
    });
    ensure(side >= Math.min(3000, tall * 2) - 1, `a picture ${side} high is shown ${tall} high`);
    await tapsTake('small');
    const before = [await shown(), await place()];
    ensure((await pinch(0)) > 1.5, `two fingers left the page at ${await scale()}`);
    const after = [await shown(), await place()];
    ensure(after[0] === before[0] && Math.abs(after[1] - before[1]) < 2, `enlarging moved from ${before} to ${after}`);
    ensure((await picked()) === '', `two fingers picked ${await picked()}`);
    await stageOrShot('enlarged');
    await tapsTake('enlarged');
    await cdp.send('Emulation.resetPageScaleFactor');
    await app.waitForTimeout(500);
    ensure((await pinch(700)) > 1.5, `two fingers that rested first left the page at ${await scale()}`);
    ensure((await picked()) === '', 'two fingers picked words');
    await cdp.send('Emulation.resetPageScaleFactor');
  };
  if (settings.phone) {
    const screen = { ...app.viewportSize(), deviceScaleFactor: 3, mobile: true };
    await cdp.send('Emulation.setDeviceMetricsOverride', screen);
  }

  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'Long');
  await kit.openBook('Long');
  await sharp();
  ensure((await shown()) === 'Sheet 1 of 700', `opened at ${await shown()}`);
  ensure((await app.getByRole('button', { name: /next|previous/i }).count()) === 0, 'page buttons');
  await stage('opened');
  await fits();

  await app.mouse.move(app.viewportSize().width / 2, 500);
  await app.mouse.wheel(0, 3000);
  await app.waitForFunction(() => document.querySelector('.where').textContent !== 'Sheet 1 of 700');
  for (const key of ['PageDown', 'Space']) {
    const before = await place();
    await app.keyboard.press(key);
    await app.waitForFunction((before) => scrollY > before, before);
  }

  let most = 0;
  const step = await app.evaluate(() => Math.round(document.body.scrollHeight / 60));
  for (let at = 0; at <= 60; at++) {
    await app.evaluate((to) => scrollTo(0, to), at * step);
    await app.waitForTimeout(150);
    most = Math.max(most, await mounted());
  }
  ensure(most <= 8, `${most} pages in the screen at once`);
  await sharp();
  await app.keyboard.press('Home');
  await app.waitForFunction(() => scrollY < 5);

  await kit.goTo(500);
  await app.locator('.where', { hasText: 'Sheet 500 of 700' }).waitFor();
  await sharp();
  await stage('jumped');
  const top = await place();
  await app.waitForTimeout(1500);
  ensure((await place()) === top, 'the page moved after it was shown');

  asked.length = 0;
  const far = await app.evaluate(async () => {
    const from = scrollY;
    for (let i = 1; i <= 20; i++) {
      scrollTo(0, from + (i * (document.body.scrollHeight - from)) / 20);
      await new Promise((next) => requestAnimationFrame(next));
    }
    return document.body.scrollHeight;
  });
  ensure(far > top, 'no way to scroll on');
  await app.locator('.where', { hasText: /^Sheet (699|700) of/ }).waitFor();
  await sharp();
  await app.waitForTimeout(1500);
  ensure(asked.some((page) => page >= 699), `the last pages were not asked for: ${asked}`);
  const stopped = [...asked];
  const between = asked.filter((page) => page > 505 && page < 695);
  ensure(between.length <= 1, `asked for pages gone by: ${between}`);

  await kit.goTo(501);
  await app.locator('.where', { hasText: 'Sheet 501 of 700' }).waitFor();
  await sharp();
  const sheet = app.locator('#sheet-500');
  const box = await sheet.boundingBox();
  const line = box.y + box.height * (60 / 792) + 2;
  let dragged;
  if (!settings.phone) {
    await app.mouse.move(box.x + box.width * 0.12, line);
    await app.mouse.down();
    await app.mouse.move(box.x + box.width * 0.45, line, { steps: 15 });
    await app.mouse.up();
    dragged = await picks('the mouse');
    await stage('mouse');
    await letGo();
  }

  await app.locator('#strip').focus();
  await app.keyboard.press('ArrowRight');
  const first = await picks('an arrow');
  await app.keyboard.press('Shift+ArrowRight');
  await app.waitForFunction((first) => {
    const said = document.querySelector('#picked-words').textContent;
    return said !== first && said.startsWith(first);
  }, first);
  await app.keyboard.press('Enter');
  ensure(await app.evaluate(() => !!document.activeElement.closest('#word-bar')), 'no bar');
  await stage('keyboard');
  await app.keyboard.press('Escape');
  await letGo();

  const touch = (type, x, y) => fingers(type, { x, y });
  const spot = await sheet.boundingBox();
  const x = spot.x + spot.width * 0.15;
  const y = spot.y + spot.height * (60 / 792) + 2;
  const still = await place();
  await touch('touchStart', x, y + 200);
  for (let i = 1; i <= 10; i++) await touch('touchMove', x, y + 200 - i * 15);
  await touch('touchEnd');
  await app.waitForFunction((still) => scrollY > still, still);
  ensure((await picked()) === '', 'a finger that scrolled picked words');
  await app.waitForTimeout(1500);
  const again = await sheet.boundingBox();
  const rows = Math.round((500 - again.y - (again.height * 60) / 792) / ((again.height * 19) / 792));
  const low = again.y + (again.height * (60 + 19 * rows)) / 792 + 2;
  await touch('touchStart', x, low);
  await app.waitForTimeout(800);
  for (let i = 1; i <= 10; i++) await touch('touchMove', x + i * 20, low);
  await touch('touchEnd');
  const swept = await picks('a finger');
  await stage('finger');
  await letGo();
  await touch('touchStart', x, low);
  await app.waitForTimeout(800);
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchCancel', touchPoints: [] });
  await picks('a finger the browser took away');
  await letGo();
  if (settings.phone) await onPhone();
  await fits();
  if (!settings.phone) await growsWhileLoading();

  await app.locator('#strip').focus();
  await app.keyboard.press('ArrowRight');
  await picks('an arrow');
  await kit.goTo(630);
  await app.locator('.where', { hasText: 'Sheet 630 of 700' }).waitFor();
  await sharp();
  await quiet();
  await app.locator('#ask-page').click();
  await button('Close')
    .click({ timeout: 5000 })
    .catch(() => ensure(false, 'words picked on a page gone by keep the button from asking'));

  await kit.goTo(321);
  await app.locator('.where', { hasText: 'Sheet 321 of 700' }).waitFor();
  await app.mouse.wheel(0, 400);
  await quiet();
  const [left, read] = [await place(), await shown()];
  await app.reload();
  await sharp();
  await quiet();
  ensure((await place()) === left, `reload moved from ${left} to ${await place()}`);
  await app.getByRole('link', { name: 'Back to the book' }).click();
  await app.getByRole('link', { name: 'Read', exact: true }).click();
  await sharp();
  ensure((await shown()) === read, `opened again at ${await shown()}, not ${read}`);
  await quiet();
  for (const page of [300, 1]) {
    await app.evaluate((page) => {
      history.replaceState(null, '', location.href.replace(/\/page\/\d+$/, `/page/${page}`));
    }, page);
    await app.reload();
    await see('Make questions');
    await sharp();
    ensure((await shown()) === `Sheet ${page} of 700`, `a link to page ${page} opened ${await shown()}`);
    ensure(app.url().endsWith(`/page/${page}`), `a link to page ${page} became ${app.url()}`);
    await quiet();
  }
  return { most, asked: stopped, between, dragged, first, swept };
}
