// Draws graphs with the flintstack program and opens them in a browser.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const program = process.env.FLINTSTACK;
if (!program) throw new Error('FLINTSTACK must name the flintstack program');
const folder = mkdtempSync(join(tmpdir(), 'flintstack-'));
let count = 0;

/** Draws folded stacks and returns the address of the SVG file. */
export function draw(stacks, options = []) {
  const file = join(folder, `${(count += 1)}.svg`);
  writeFileSync(file, execFileSync(program, ['flamegraph', ...options], { input: stacks }));
  return pathToFileURL(file).href;
}

/** Opens a graph; `errors` collects every script error and console error. */
export async function open(browser, address, viewport = { width: 1000, height: 400 }) {
  const page = await browser.newPage({ viewport });
  page.errors = [];
  page.on('pageerror', (error) => page.errors.push(String(error)));
  page.on('console', (message) => message.type() === 'error' && page.errors.push(message.text()));
  await page.goto(address);
  return page;
}

/** What a reader sees of each frame, by the start of its title. */
export const frames = (page) =>
  page.evaluate(() =>
    Object.fromEntries(
      [...document.getElementById('frames').children].map((node) => {
        const [title, rect, text] = node.children;
        const box = rect.getBoundingClientRect();
        return [
          title.textContent.split(' (')[0],
          {
            shown: getComputedStyle(node).display !== 'none',
            faded: getComputedStyle(node).opacity !== '1',
            left: Math.round(box.left),
            width: Math.round(box.width),
            label: text.textContent,
            fits: text.getComputedTextLength() <= box.width,
            fill: rect.getAttribute('fill'),
          },
        ];
      }),
    ),
  );

/** The page's own address. `page.url()` learns about a change made by the script only later. */
export const address = async (page) => new URL(await page.evaluate(() => location.href));

export const text = (page, id) => page.locator(`#${id}`).textContent();

/** The middle of an element's box, for the mouse: scrolling to SVG text does not work everywhere. */
async function middle(locator) {
  const { x, y, width, height } = await locator.evaluate((node) => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return { x, y, width, height };
  });
  return [x + width / 2, y + height / 2];
}

export const frame = (page, name) =>
  page.locator('#frames > *', { has: page.locator('title', { hasText: new RegExp(`^${name} \\(`) }) }).locator('rect');

export async function click(page, locator) {
  await page.mouse.click(...(await middle(locator)));
}

export async function hover(page, locator) {
  await page.mouse.move(...(await middle(locator)));
}

/** Answers the next prompt. Returns what it asked. */
export function answer(page, reply) {
  return new Promise((resolve) => {
    page.once('dialog', async (dialog) => {
      const message = dialog.message();
      await (reply === null ? dialog.dismiss() : dialog.accept(reply));
      resolve(message);
    });
  });
}
