// Run on a program with an empty data folder. Settings: { base, entry }. The
// book is made here: three roman sheets, then pages numbered from 1, with the
// sentence low on the fifth sheet, which is printed "2".
async (kit) => {
  const { app, context, see, stage, button, link, field, heading, ensure, addBook, seed } = kit;
  const sentence = 'Heavy water freezes at about four degrees.';
  const printed = ['i', 'ii', 'iii', '1', '2', '3'];
  const text = (at) => (at === 4 ? sentence : `Sheet ${printed[at]} speaks of other things.`);
  const roman = () => {
    const kids = printed.map((_, at) => `${4 + at * 2} 0 R`).join(' ');
    const ranges = '0 << /S /r >> 3 << /S /D >>';
    const objects = [
      `<< /Type /Catalog /Pages 2 0 R /PageLabels << /Nums [${ranges}] >> >>`,
      `<< /Type /Pages /Kids [${kids}] /Count ${printed.length} >>`,
      '<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
    ];
    printed.forEach((label, at) => {
      const low = at === 4 ? 70 : 540;
      const page = '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 420 600]';
      objects.push(`${page} /Contents ${5 + at * 2} 0 R /Resources << /Font << /F1 3 0 R >> >> >>`);
      const content = `BT /F1 11 Tf 40 ${low} Td (${text(at)}) Tj ET BT /F1 14 Tf 205 30 Td (${label}) Tj ET`;
      objects.push(`<< /Length ${content.length} >>\nstream\n${content}\nendstream`);
    });
    let file = '%PDF-1.7\n';
    const places = objects.map((body, at) => {
      const place = `${String(file.length).padStart(10, '0')} 00000 n \n`;
      file += `${at + 1} 0 obj\n${body}\nendobj\n`;
      return place;
    });
    const count = objects.length + 1;
    const table = file.length;
    file += `xref\n0 ${count}\n0000000000 65535 f \n${places.join('')}`;
    file += `trailer\n<< /Size ${count} /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`;
    return { name: 'water.pdf', mimeType: 'application/pdf', buffer: Buffer.from(file) };
  };

  await see('Which book do we walk first?');
  await link('Add a book').press('Enter');
  await addBook(roman(), 'Water');
  const content = { format: 'typed', prompt: 'When does heavy water freeze?', accepted: ['four'], wrong: [] };
  await seed('Water', 5, [content]);

  await app.goto(`${kit.settings.base}/#/study`);
  await button('I do not know').press('Enter');
  await heading('Not right');
  const named = app.locator('.source .from');
  await named.filter({ hasText: /^Page 2$/ }).waitFor();
  await stage('named-under-the-answer');

  const [opened] = await Promise.all([context.waitForEvent('page'), named.click()]);
  await opened.locator('.where', { hasText: /^Page 2 of 6$/ }).waitFor();
  await opened.getByRole('img', { name: 'Page 2, Water' }).waitFor();
  const mark = opened.locator('.sought').first();
  await mark.waitFor();
  ensure(!opened.url().includes('Heavy'), `the address holds the words: ${opened.url()}`);
  const found = await opened.evaluate(async (sentence) => {
    const [, book, sheet] = location.hash.match(/book\/([^/]+)\/page\/(\d+)/);
    const headers = { authorization: `Bearer ${sessionStorage.getItem('key')}` };
    const read = (path) => fetch(`/v1/books/${book}${path}`, { headers }).then((r) => r.json());
    const { text, words } = await read(`/pages/${sheet - 1}`);
    const labels = await read('/labels');
    const start = text.indexOf(sentence);
    const first = words.find((word) => word.range.start === start);
    const picture = document.querySelector(`#sheet-${sheet - 1} img`).getBoundingClientRect();
    const marked = document.querySelector('.sought').getBoundingClientRect();
    return {
      label: labels[sheet - 1],
      start,
      footer: text.trim().endsWith('2'),
      off: [
        (marked.left - picture.left) / picture.width - first.place.left,
        (marked.top - picture.top) / picture.height - first.place.top,
      ],
      seen: marked.top >= 0 && marked.bottom <= innerHeight,
    };
  }, sentence);
  ensure(found.label === '2' && found.footer, `the picture is of page ${found.label}`);
  ensure(found.start >= 0, 'the page has not the sentence');
  ensure(found.off.every((by) => Math.abs(by) < 0.01), `the mark is off by ${found.off}`);
  ensure(found.seen, 'the mark is out of view');
  // The picture itself: dark points inside the mark, none near the top.
  const ink = await opened.evaluate(() => {
    const image = document.querySelector('.sought').closest('.sheet').querySelector('img');
    const canvas = document.createElement('canvas');
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    const draw = canvas.getContext('2d');
    draw.drawImage(image, 0, 0);
    const picture = image.getBoundingClientRect();
    const mark = document.querySelector('.sought').getBoundingClientRect();
    const dark = (left, top, width, height) => {
      const scale = canvas.width / picture.width;
      const points = draw.getImageData(left * scale, top * scale, width * scale, height * scale).data;
      return points.filter((value, at) => at % 4 === 0 && value < 128).length;
    };
    return {
      marked: dark(mark.left - picture.left, mark.top - picture.top, mark.width, mark.height),
      above: dark(0, 0, picture.width, picture.height / 4),
    };
  });
  ensure(ink.marked > 0 && ink.above === 0, `the picture has other text: ${JSON.stringify(ink)}`);
  if (kit.settings.shots) await opened.screenshot({ path: `${kit.settings.shots}-marked.png` });

  await app.goto(`${kit.settings.base}/#/books`);
  await link('Open Water').press('Enter');
  await link('Read').press('Enter');
  const status = (name) => app.locator('.where', { hasText: name });
  await status(/^Page 2 of /).waitFor();
  const go = kit.goTo;
  await go('i');
  await status(/^Page i of /).waitFor();
  await go('2');
  await status(/^Page 2 of /).waitFor();
  await go('ii');
  await status(/^Page ii of /).waitFor();
  await go('5');
  await see('No page is numbered “5”.');
  await stage('no-such-number');
  await button('Show: Sheet 5 of the PDF').press('Enter');
  await status(/^Page 2 of /).waitFor();
  await app.getByRole('link', { name: 'Books', exact: true }).click();
  await link('Open Water').press('Enter');
  await link('Questions').press('Enter');
  await see('Page 2 · Written answer');
  await stage('listed');

  let answer;
  const late = new Promise((go) => (answer = go));
  const questions = /\/v1\/books\/[^/]+\/questions$/;
  await opened.route(questions, (route) => late.then(() => route.continue()));
  const answered = opened.waitForResponse(questions);
  await opened.reload();
  await opened.locator('.where', { hasText: /^Page 2 of 6$/ }).waitFor();
  await opened.mouse.move(400, 400);
  await opened.mouse.wheel(0, 2000);
  await opened.locator('.where', { hasText: /^Page [3-6] of 6$/ }).waitFor();
  await opened.waitForTimeout(500);
  const place = () => opened.evaluate(() => Math.round(scrollY));
  const left = await place();
  answer();
  await answered;
  await opened.waitForTimeout(800);
  ensure((await place()) === left, `a late passage pulled the reader from ${left} to ${await place()}`);
  return { found, ink };
}
