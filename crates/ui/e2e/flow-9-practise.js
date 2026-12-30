// Run on a program with an empty data folder. Settings:
// { base, entry, pdf, second, dark }. `pdf` has a table of contents in which two
// entries with sections of their own stand side by side, as sp330 has; `second`
// is any other PDF with text.
async (kit) => {
  const { app, see, stage, link, heading, ensure, addBook, settings } = kit;
  if (settings.dark) await app.emulateMedia({ colorScheme: 'dark' });
  const [first, other] = ['Units', 'Another book'];
  const api = (path, body) =>
    app.evaluate(async ({ path, body }) => {
      const headers = { 'content-type': 'application/json', authorization: `Bearer ${sessionStorage.getItem('key')}` };
      const sent = body ? { method: 'POST', headers, body: JSON.stringify(body) } : { headers };
      const reply = await fetch(path, sent);
      if (!reply.ok) throw new Error(`${path}: ${reply.status} ${await reply.text()}`);
      return reply.json();
    }, { path, body });
  const ask = async (book, place, count) => {
    const page = `/v1/books/${book}/pages/${place.page}`;
    const { words } = await api(page);
    const from = words.findIndex((word) => word.range.start >= place.character);
    for (let at = 0; at < count; at++) {
      const passage = words.slice(from + at, from + at + 4);
      const range = { start: passage[0].range.start, end: passage.at(-1).range.end };
      const content = { format: 'typed', prompt: `Question ${at + 1} of page ${place.page}, ${place.character}?`, accepted: ['metre'], wrong: [] };
      await api('/v1/questions', { id: crypto.randomUUID(), book, content, quotes: [await api(`${page}/quote`, range)] });
    }
  };

  await app.goto(`${settings.base}/#/books`);
  await addBook(settings.pdf, first);
  await addBook(settings.second, other);
  const books = await api('/v1/books');
  const id = (title) => books.find((card) => card.title === title).id;
  const tree = await api(`/v1/books/${id(first)}/sections`);
  const parents = tree.map((section, at) => {
    for (let above = at - 1; above >= 0; above--) if (tree[above].level < section.level) return above;
    return null;
  });
  const childrenOf = (at) => tree.map((_, child) => child).filter((child) => parents[child] === at);
  const chapters = tree.map((_, at) => at).filter((at) => tree[at].level > 0 && childrenOf(at).length > 1);
  ensure(chapters.length > 1, 'the contents have no two chapters with sections');
  const [one, two] = chapters.map((chapter) => childrenOf(chapter)[1]);
  await ask(id(first), tree[one].start, 2);
  await ask(id(first), tree[two].start, 3);
  await ask(id(other), { page: 0, character: 0 }, 1);

  const counted = async (total) => {
    await see(`Question 1 of ${total}`);
    ensure((await app.locator('.count').innerText()) === `Question 1 of ${total}`, 'another count');
  };
  const path = (at) => (at === null ? [] : [...path(parents[at]), at]);
  const row = (at) => app.locator('.nodes [data-row]').filter({ hasText: tree[at].title }).first();

  await link('Books').click();
  await link(`Open ${first}`).press('Enter');
  await heading(first);
  await see('0 of 5 questions answered');
  await stage('book');
  for (const at of path(one)) await row(at).press('Enter');
  await app.locator('.question-row').first().waitFor();
  await stage('section');
  await app.getByRole('button', { name: /^Practise this \w+ 2$/ }).press('Enter');
  await counted(2);
  await app.goBack();
  await app.getByRole('button', { name: /^Practise this book 5$/ }).waitFor();

  await link('Pick what to practise').press('Enter');
  await heading('What do we practise?');
  await see('Tick a book, a chapter or a section.');
  const flip = async (at) => {
    const button = app.getByRole('button', { name: `Open ${tree[at].title}`, exact: true }).first();
    if (await button.count()) await button.click();
  };
  for (const section of [one, two]) {
    for (const at of path(section).slice(0, -1)) await flip(at);
    await row(section).press(' ');
  }
  await see('5 questions from');
  const second = app.getByRole('checkbox').filter({ hasText: other });
  await second.press(' ');
  await see('6 questions from');
  ensure((await row(path(two).at(-2)).getAttribute('aria-checked')) === 'mixed', 'the chapter is not shown as partly ticked');
  await stage('picked');

  await link('Today').click();
  await app.goBack();
  await see('6 questions from');
  ensure((await row(two).getAttribute('aria-checked')) === 'true', 'the tick was lost');
  await app.getByRole('button', { name: /^Practise 6$/ }).press('Enter');
  await counted(6);
  await app.reload();
  await counted(6);
  for (let turn = 1; turn <= 6; turn++) {
    await app.getByLabel('Your answer').fill('metre');
    await app.keyboard.press('Enter');
    const next = app.getByRole('button', { name: /^(Next question|Finish)$/ });
    await next.press('Enter');
    await next.waitFor({ state: 'detached' });
  }
  await heading('Done for now');
  await see(`You practised ${tree[one].title}`);
  await stage('done');
  await app.getByRole('button', { name: 'Again', exact: true }).press('Enter');
  await counted(6);

  await link('Books').click();
  await link(`Open ${other}`).press('Enter');
  await heading(other);
  await app.getByRole('button', { name: /^Practise this book 1$/ }).press('Enter');
  await counted(1);
  await app.getByLabel('Your answer').fill('metre');
  await app.keyboard.press('Enter');
  await app.getByRole('button', { name: /^(Next question|Finish)$/ }).press('Enter');
  await link('Back to the book').press('Enter');
  await heading(other);
  return { counted: [2, 6, 1] };
}
