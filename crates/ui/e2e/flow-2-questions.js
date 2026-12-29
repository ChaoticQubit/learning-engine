// Run on a program with an empty data folder. Settings: { base, pdf }. `pdf` is
// the SI brochure of the BIPM, whose page 30 the questions are about.
async (kit) => {
  const { app, see, stage, button, link, field, ensure, settings } = kit;
  const passage = () => app.locator('.passage blockquote').innerText();
  const make = async (from, count, starts) => {
    await kit.sweep(30, from, count);
    const picked = await passage();
    ensure(picked.startsWith(starts) && picked.split(/\s+/).length === count, `picked: ${picked}`);
    await stage('passage');
    await button('Make a question').click();
    await kit.heading('New question');
  };
  const save = async (name) => {
    await stage(name);
    await button('Save').click();
    await see('Question saved.');
    await stage(`${name}-saved`);
  };
  await app.goto(`${settings.base}/#/books`);
  await kit.addBook(settings.pdf, 'The SI');
  await kit.openBook('The SI');
  await kit.toPage(30);
  await stage('page');

  await make(64, 9, 'Counting quantities');
  await field('Question').fill('Which unit do counting quantities have?');
  await field('Answer').fill('one');
  await save('written');

  await make(74, 8, 'The unit one');
  await field('Blank a word').check();
  await app.locator('.gap-words button', { hasText: /^neutral$/ }).click();
  await save('blank');

  await make(116, 9, 'Plane and solid');
  await field('Choose one').check();
  await field('Question').fill('In which unit is a plane angle expressed?');
  await field('Right answer').fill('radian');
  await field('Wrong answers, one on each line').fill('steradian\nhertz');
  await save('choice');

  await link('See the questions of this book').click();
  await app.locator('.question').nth(2).waitFor();
  const listed = await app.locator('.question').allInnerTexts();
  const holds = (words) => ensure(listed.some((one) => one.includes(words)), `not listed: ${words}`);
  holds('Which unit do counting quantities have?');
  holds('The unit one is the ____ element');
  holds('In which unit is a plane angle expressed?');
  ensure(listed.length === 3, `${listed.length} questions are listed`);
  await stage('list');
  return { listed };
}
