// Run on a program with an empty data folder. Set window.e2e first, in the page:
// { base, pdf, other, videos }. `pdf` has running text on page `number`, and
// `other` is a second PDF that stays without questions.
async (page) => {
  const { base, pdf, other, videos, number = 1 } = await page.evaluate(() => window.e2e);
  const context = await page.context().browser().newContext({
    viewport: { width: 1280, height: 800 },
    recordVideo: { dir: videos, size: { width: 1280, height: 800 } },
  });
  const app = await context.newPage();
  const errors = [];
  app.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  app.on('pageerror', (e) => errors.push(e.message));
  const step = () => app.waitForTimeout(1500);
  const see = (text) => app.getByText(text, { exact: true }).first().waitFor({ timeout: 60000 });
  const book = (title) => app.locator('.book', { hasText: title });
  const add = async (file, title) => {
    await app.locator('input[type=file]').setInputFiles(file);
    await app.getByLabel('Title', { exact: true }).fill(title);
    await app.getByLabel('Title', { exact: true }).press('Enter');
    await book(title).waitFor({ timeout: 60000 });
  };
  const study = (title, count, right) => app.evaluate(async ({ title, count, right, number }) => {
    const ask = async (path, body) => {
      const sent = body && {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(body),
      };
      const reply = await fetch(path, sent || {});
      if (!reply.ok) throw new Error(`${path}: ${reply.status} ${await reply.text()}`);
      return reply.json();
    };
    const { id } = (await ask('/v1/books')).find((card) => card.title === title);
    const read = `/v1/books/${id}/pages/${number}`;
    const { words } = await ask(read);
    const answers = new Map();
    for (let at = 0; at < count; at += 1) {
      const passage = words.slice(at * 12, at * 12 + 8);
      const range = { start: passage[0].range.start, end: passage[7].range.end };
      const quote = await ask(`${read}/quote`, range);
      const answer = `answer ${at + 1}`;
      const content = { format: 'typed', prompt: `Question ${at + 1}?`, accepted: [answer], wrong: [] };
      const question = crypto.randomUUID();
      await ask('/v1/questions', { id: question, book: id, content, quotes: [quote] });
      answers.set(question, answer);
    }
    const { cards } = await ask('/v1/study/cards?limit=20');
    const grades = [];
    for (const { question } of cards.slice(0, right)) {
      const reply = { id: crypto.randomUUID(), question, text: answers.get(question), help: 'none', taken_ms: 4000 };
      grades.push((await ask('/v1/study/answers', reply)).grade);
    }
    return grades;
  }, { title, count, right, number });

  try {
    await app.goto(`${base}/#/books`);
    await see('No books yet. Add a PDF to begin.');
    await add(pdf, 'A studied book');
    await add(other, 'A book without questions');
    await book('A studied book').getByText('No questions yet').waitFor();
    await step();

    const grades = await study('A studied book', 5, 3);
    await app.reload();
    await see('Points out of 100 show how much of a book you will still know in a month.');
    await see('3 of 5 questions answered');
    await see('2 due now');
    const points = await book('A studied book').locator('strong').innerText();
    await book('A book without questions').getByText('No questions yet').waitFor();
    await step();

    for (const [width, height] of [[390, 844], [1280, 800]]) {
      for (const colorScheme of ['light', 'dark']) {
        await app.setViewportSize({ width, height });
        await app.emulateMedia({ colorScheme });
        await step();
        await app.screenshot({ path: `${videos}/score-${width}-${colorScheme}.png` });
      }
    }
    const rows = await app.locator('.book').allInnerTexts();
    return { errors, grades, points, rows };
  } finally {
    await context.close();
  }
}
