// What every script shares: one browser context of its own, the watch on what
// goes wrong, and the steps a learner takes. compose.sh puts it before a script.
// Every script also takes `entry`: the page open.html in the data folder of the
// program, or a list of them, one for each program the script speaks to.
async (page, given) => {
  const settings = { ...given, base: given.base.replace(/\/$/, '') };
  const { base, videos, shots, control, phone = false, touch = false, dark = false } = settings;
  const size = phone ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  const record = videos && !phone && { recordVideo: { dir: videos, size } };
  const context = await page.context().browser().newContext({ viewport: size, hasTouch: phone || touch, colorScheme: dark ? 'dark' : 'light', ...record });
  // A script's own calls, made by path, carry the key of the tab. The screens
  // make theirs from a Request, which is left alone, so they have to do it.
  await context.addInitScript(() => {
    const real = window.fetch.bind(window);
    window.fetch = (what, init = {}) => {
      if (typeof what !== 'string' || !what.startsWith('/v1/')) return real(what, init);
      const authorization = `Bearer ${sessionStorage.getItem('key')}`;
      return real(what, { ...init, headers: { ...init.headers, authorization } });
    };
  });
  const began = Date.now();
  const app = await context.newPage();
  const problems = [];
  const expected = [];
  const waits = [];
  const note = (kind, url, what) => problems.push(`${kind} ${url.replace(base, '')} ${what}`);
  app.on('console', (m) => m.type() === 'error' && note('console', m.location().url, m.text()));
  app.on('pageerror', (e) => note('thrown', '', e.message));
  const icon = (r) => r.url().endsWith('/favicon.svg') && r.failure().errorText === 'net::ERR_ABORTED';
  app.on('requestfailed', (r) => icon(r) || note('failed', r.url(), r.failure().errorText));
  app.on('response', (r) => r.status() >= 400 && note('status', r.url(), r.status()));

  const ensure = (ok, what) => {
    if (!ok) throw new Error(what);
  };
  const see = (text) => app.getByText(text).first().waitFor({ timeout: 90000 });
  const button = (name) => app.getByRole('button', { name, exact: true });
  const link = (name) => app.getByRole('link', { name, exact: true });
  const field = (name) => app.getByLabel(name, { exact: true });
  const heading = (name) => app.getByRole('heading', { name, exact: true }).waitFor();
  const book = (title) => app.locator('.book', { hasText: title });
  const pause = () => app.waitForTimeout(1200);
  // A label over its field leaves room for the ring of the focus, and a label
  // beside it stays on one line.
  const crowded = () =>
    app.evaluate(() =>
      [...document.querySelectorAll('label')].flatMap((label) => {
        const words = [...label.childNodes].find((n) => n.nodeType === 3 && n.textContent.trim());
        const field = label.control;
        if (!words || !field || ['radio', 'checkbox', 'file'].includes(field.type)) return [];
        const range = document.createRange();
        range.selectNodeContents(words);
        const text = range.getBoundingClientRect();
        const box = field.getBoundingClientRect();
        const above = box.top >= text.top + text.height / 2;
        const ok = above ? box.top - text.bottom >= 5 : range.getClientRects().length === 1;
        return ok ? [] : [words.textContent];
      }),
    );
  // Buttons stand apart, so that a finger meant for one does not press another.
  // One that is scrolled out of its own box, or under a bar that stays in
  // sight or behind an open dialog, is not there to be pressed.
  const touching = () =>
    app.evaluate(() => {
      const cut = (button) => {
        const { top, bottom, left, right } = button.getBoundingClientRect();
        const under = [...document.querySelectorAll('.look-over .make')].some((bar) => {
          const edge = bar.getBoundingClientRect();
          const meets = bottom > edge.top && top < edge.bottom && right > edge.left && left < edge.right;
          return !bar.contains(button) && meets;
        });
        if (under) return true;
        for (let box = button.parentElement; box && box !== document.body; box = box.parentElement) {
          if (getComputedStyle(box).overflowY === 'visible') continue;
          const edge = box.getBoundingClientRect();
          if (bottom <= edge.top || top >= edge.bottom) return true;
        }
        return false;
      };
      const modal = document.querySelector('dialog:modal');
      const all = [...(modal || document).querySelectorAll('button, a.button')].filter((b) => b.offsetWidth > 0 && b.checkVisibility() && !cut(b));
      const boxes = all.map((button) => [button.textContent, button.getBoundingClientRect()]);
      return boxes.flatMap(([name, a], at) =>
        boxes.slice(at + 1).flatMap(([other, b]) => {
          const across = Math.max(a.left, b.left) - Math.min(a.right, b.right);
          const down = Math.max(a.top, b.top) - Math.min(a.bottom, b.bottom);
          return across < 4 && down < 4 ? [`${name} and ${other}`] : [];
        }),
      );
    });
  let stages = 0;
  const stage = async (name) => {
    await pause();
    const [wide, width] = await app.evaluate(() => [document.documentElement.scrollWidth, innerWidth]);
    ensure(wide <= width, `${name}: the screen is ${wide} wide in ${width}`);
    stages += 1;
    if (shots) await app.screenshot({ path: `${shots}-${size.width}${dark ? '-dark' : ''}-${stages}-${name}.png` });
    const close = await crowded();
    ensure(close.length === 0, `${name}: crowded labels: ${close}`);
    const met = await touching();
    ensure(met.length === 0, `${name}: buttons touch: ${met}`);
  };
  // The page that is read, which has its picture.
  const picture = () => app.waitForFunction(() => document.querySelector('.leaf.here img')?.naturalHeight > 0);
  const addBook = async (file, title) => {
    await app.locator('input[type=file]').setInputFiles(file);
    await field('Title').fill(title);
    await button('Add book').click();
    await book(title).waitFor({ timeout: 90000 });
  };
  const openBook = async (title) => {
    await link(`Open ${title}`).press('Enter');
    await link('Read').press('Enter');
    await picture();
  };
  // A file with page numbers calls its pages by them, another by its sheets.
  const shown = (number) => new RegExp(`^(Page|Sheet) ${number} of \\d+$`);
  const goTo = async (typed) => {
    if (!(await app.locator('#go-to').count())) await app.locator('.where').click();
    const input = app.getByLabel(/^Go to (page|sheet)$/);
    await input.fill(String(typed));
    await input.press('Enter');
  };
  const toPage = async (number) => {
    await goTo(number);
    await see(shown(number));
    await picture();
  };
  const choose = async (from, words) => {
    await app.locator('#strip').focus();
    await app.keyboard.press('Escape');
    for (let i = 0; i < from; i++) await app.keyboard.press('ArrowRight');
    for (let i = 1; i < words; i++) await app.keyboard.press('Shift+ArrowRight');
    await button('Write one').waitFor();
  };
  // Words `from` to `from + count - 1` of page `number` of the file, dragged
  // over with the mouse, or with a finger on a phone.
  const sweep = async (number, from, count) => {
    const view = await app.evaluate(async (number) => {
      const book = location.hash.split('/')[2];
      return (await fetch(`/v1/books/${book}/pages/${number - 1}`)).json();
    }, number);
    const own = app.locator(`#sheet-${number - 1}`);
    await own.evaluate((sheet, top) => {
      sheet.scrollIntoView();
      window.scrollBy(0, top * sheet.getBoundingClientRect().height - innerHeight / 2);
    }, view.words[from - 1].place.top);
    const sheet = await own.boundingBox();
    const [first, last] = [from - 1, from + count - 2].map((at) => {
      const { place } = view.words[at];
      return {
        x: sheet.x + ((place.left + place.right) / 2) * sheet.width,
        y: sheet.y + ((place.top + place.bottom) / 2) * sheet.height,
      };
    });
    await (phone ? finger(first, last) : drag(first, last));
    await button('Write one').waitFor();
  };
  const drag = async (first, last) => {
    await app.mouse.move(first.x, first.y);
    await app.mouse.down();
    await app.mouse.move(last.x, last.y, { steps: 20 });
    await app.mouse.up();
  };
  const finger = async (first, last) => {
    const cdp = await context.newCDPSession(app);
    const touch = (type, point) =>
      cdp.send('Input.dispatchTouchEvent', { type, touchPoints: point ? [point] : [] });
    await touch('touchStart', first);
    await app.waitForTimeout(800);
    for (let i = 1; i <= 10; i++) {
      const x = first.x + ((last.x - first.x) * i) / 10;
      await touch('touchMove', { x, y: first.y + ((last.y - first.y) * i) / 10 });
    }
    await touch('touchEnd');
  };
  // Questions made through the program itself, each on a passage of its own.
  // One with `about` is made on the passage that begins with those words.
  const seed = (title, number, contents) =>
    app.evaluate(async ({ title, number, contents }) => {
      const ask = async (path, body) => {
        const headers = { 'content-type': 'application/json' };
        const sent = body && { method: 'POST', headers, body: JSON.stringify(body) };
        const reply = await fetch(path, sent || {});
        if (!reply.ok) throw new Error(`${path}: ${reply.status} ${await reply.text()}`);
        return reply.json();
      };
      const { id } = (await ask('/v1/books')).find((card) => card.title === title);
      const read = `/v1/books/${id}/pages/${number - 1}`;
      const { text, words } = await ask(read);
      for (const [at, { about, ...content }] of contents.entries()) {
        const named = words.findIndex((word) => text.slice(word.range.start).startsWith(about));
        if (about && named < 0) throw new Error(`the page has no words: ${about}`);
        const first = about ? named : at * 12;
        const passage = words.slice(first, first + 12);
        const range = { start: passage[0].range.start, end: passage.at(-1).range.end };
        const quotes = [await ask(`${read}/quote`, range)];
        await ask('/v1/questions', { id: crypto.randomUUID(), book: id, content, quotes });
      }
    }, { title, number, contents });
  const answers = async () => {
    try {
      await context.request.get(`${base}/v1/books`, { timeout: 1000 });
      return true;
    } catch {
      return false;
    }
  };
  // program.sh stops or starts the program when the file of that name appears.
  const program = async (wanted) => {
    await app.screenshot({ path: `${control}/${wanted}.png` });
    for (let i = 0; i < 100 && (await answers()) !== (wanted === 'start'); i++) {
      await app.waitForTimeout(100);
    }
    ensure((await answers()) === (wanted === 'start'), `the program did not ${wanted}`);
  };
  // Opens the page the program wrote, as `--open` does, and comes back to the
  // screen that was shown.
  const enter = async () => {
    const shown = app.url().split('#')[1];
    for (const file of [].concat(settings.entry)) {
      await app.goto(encodeURI(`file://${file}`));
      await app.waitForFunction(() => sessionStorage.getItem('key') && !location.hash.includes('key='));
    }
    if (shown) await app.goto(`${base}/#${shown}`);
  };
  const waiting = async (wait) => {
    const start = (Date.now() - began) / 1000;
    await wait();
    waits.push([start, (Date.now() - began) / 1000]);
  };
  const expect = (pattern) => expected.push(pattern);
  const judge = () => {
    const unexpected = problems.filter((p) => !expected.some((e) => e.test(p)));
    ensure(unexpected.length === 0, unexpected.join('\n'));
    const absent = expected.filter((e) => !problems.some((p) => e.test(p)));
    ensure(absent.length === 0, `expected, and did not happen: ${absent.join(' ')}`);
  };
  // Opens what each card keeps behind its one quiet control.
  const unfold = () => app.locator('details.more').evaluateAll((all) => all.forEach((one) => (one.open = true)));
  const kit = {
    settings, context, app, ensure, unfold, see, button, link, field, heading, book, pause, stage,
    picture, addBook, openBook, goTo, toPage, shown, choose, sweep, seed, program, waiting, expect, enter,
  };
  kit.run = async (script) => {
    let result;
    try {
      await enter();
      result = await script(kit);
      judge();
    } catch (error) {
      const shown = await app.locator('body').innerText().catch(() => '');
      if (shots) await app.screenshot({ path: `${shots}-failed.png` }).catch(() => {});
      throw new Error(`${error.message}\nSeen: ${problems.join('; ')}\nShown: ${shown}`);
    } finally {
      await context.close();
    }
    return { ...result, waits, video: record ? await app.video().path() : null };
  };
  return kit;
}
