import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { chromium, firefox, webkit } from 'playwright';
import { address, answer, click, draw, frame, frames, hover, open, text } from './graph.mjs';

/** Browsers round the edges of a box differently. */
const near = (actual, expected) => assert.ok(Math.abs(actual - expected) <= 1, `${actual} is not ${expected}`);

const STACKS = 'main;parse;read_the_whole_configuration_file 30\nmain;parse;token 10\nmain;render 60\n';
const engines = { chromium, firefox, webkit };
const names = (process.env.BROWSERS ?? 'chromium').split(',');

for (const name of names) {
  let browser;
  const check = (title, body) => test(`${name}: ${title}`, () => body());
  before(async () => { browser = await engines[name].launch(); });
  after(async () => { await browser.close(); });

  check('fills the window and follows its size', async () => {
    const page = await open(browser, draw(STACKS));
    near((await frames(page)).all.width, 980);
    await page.setViewportSize({ width: 600, height: 400 });
    await page.waitForFunction(() => document.getElementById('frames').getAttribute('width') === '580');
    near((await frames(page)).render.width, 348);
    assert.deepEqual(page.errors, []);
  });

  check('a fixed width stays', async () => {
    const page = await open(browser, draw(STACKS, ['--width', '500']));
    near((await frames(page)).all.width, 480);
  });

  check('labels fit, and keep the end or the start', async () => {
    const narrow = { width: 400, height: 400 };
    const end = await frames(await open(browser, draw(STACKS), narrow));
    const start = await frames(await open(browser, draw(STACKS, ['--truncate-text-right']), narrow));
    assert.match(end.read_the_whole_configuration_file.label, /^\.\..*file $/);
    assert.match(start.read_the_whole_configuration_file.label, /^read.*\.\.$/);
    for (const frame of [...Object.values(end), ...Object.values(start)]) assert.ok(frame.fits, frame.label);
  });

  check('zoom, zoom out and reset', async () => {
    const page = await open(browser, draw(STACKS));
    const first = await frames(page);
    await click(page, frame(page, 'parse'));
    let now = await frames(page);
    near(now.parse.width, 980);
    near(now.token.width, 245);
    assert.equal(now.main.faded && now.main.shown, true);
    assert.equal(now.render.shown, false);
    assert.equal((await address(page)).searchParams.get('x'), '0');
    await click(page, frame(page, 'main'));
    now = await frames(page);
    assert.equal(now.render.shown, true);
    near(now.render.width, first.render.width);
    await click(page, page.locator('#unzoom'));
    assert.deepEqual(await frames(page), first);
    assert.equal((await address(page)).search, '');
    assert.equal(await page.locator('#unzoom').isVisible(), false);
    assert.deepEqual(page.errors, []);
  });

  check('a link with a zoom and a search opens as it was', async () => {
    const page = await open(browser, draw(STACKS));
    await click(page, frame(page, 'parse'));
    const asked = answer(page, 'tok');
    await click(page, page.locator('#search'));
    await asked;
    const link = await address(page);
    assert.equal(link.searchParams.get('s'), 'tok');
    const again = await open(browser, link.href);
    assert.deepEqual(await frames(again), await frames(page));
    assert.equal(await text(again, 'matched'), 'Matched: 25.0%');
  });

  check('search marks, counts nested matches once, and resets', async () => {
    const page = await open(browser, draw(STACKS));
    const first = await frames(page);
    const asked = answer(page, '^(parse|token|render)');
    await page.keyboard.press('Control+f');
    assert.match(await asked, /regular expression/);
    const now = await frames(page);
    assert.equal(now.parse.fill, 'rgb(230,0,230)');
    assert.equal(now.main.fill, first.main.fill);
    assert.equal(await text(page, 'matched'), 'Matched: 100%');
    assert.equal(await text(page, 'search'), 'Reset Search');
    await click(page, page.locator('#search'));
    assert.deepEqual(await frames(page), first);
    assert.equal(await text(page, 'search'), 'Search');
  });

  check('a cancelled or broken search changes nothing', async () => {
    const page = await open(browser, draw(STACKS));
    const first = await frames(page);
    for (const reply of [null, '(']) {
      const asked = answer(page, reply);
      await page.keyboard.press('F3');
      await asked;
      assert.deepEqual(await frames(page), first);
    }
  });

  check('the pointer shows the full name', async () => {
    const page = await open(browser, draw(STACKS));
    await hover(page, frame(page, 'token'));
    assert.equal(await text(page, 'details'), 'Function: token (10 samples, 10.00%)');
    await page.mouse.move(5, 5);
    assert.equal((await text(page, 'details')).trim(), '');
  });

  check('an icicle graph zooms the other way round', async () => {
    const page = await open(browser, draw(STACKS, ['--inverted']));
    await click(page, frame(page, 'parse'));
    const now = await frames(page);
    near(now.token.width, 245);
    assert.deepEqual([now.main.faded, now.render.shown], [true, false]);
  });

  check('names cannot run as code', async () => {
    const nasty = `main;</title><script>window.bad=1</script> 5\nmain;"onload="bad=1 5\n`;
    const page = await open(browser, draw(nasty, ['--nametype', `"];window.bad=1;//</script>]]>`, '--title', '<script>window.bad=1</script>']));
    assert.equal(await page.evaluate(() => window.bad), undefined);
    assert.deepEqual(page.errors, []);
    assert.equal(Object.keys(await frames(page)).length, 4);
  });

  check('without the script the graph is still drawn', async () => {
    const page = await open(browser, draw(STACKS, ['--no-javascript']));
    assert.equal((await frames(page)).main.shown, true);
  });
}
