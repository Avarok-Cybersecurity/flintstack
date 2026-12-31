// Generates assets/mark.svg and assets/mark-ondark.svg from the palette: stacked frames that narrow
// towards a spark. Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const FRAMES = [
  { x: 5, w: 54 },
  { x: 5, w: 34 },
  { x: 41.5, w: 12 },
  { x: 11, w: 22 },
  { x: 17, w: 11 },
];
const ROW = [0, 1, 1, 2, 3];
const HEIGHT = 9;
const PITCH = 11.5;
const BASE_Y = 50;

export const loadPalette = () => JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));

export function markBody({ frame, spark }) {
  const rects = FRAMES.map(
    ({ x, w }, i) => `<rect x="${x}" y="${BASE_Y - ROW[i] * PITCH}" width="${w}" height="${HEIGHT}" rx="1.5" fill="${frame}"/>`,
  );
  return [...rects, `<path d="M45 4 L48.6 14.4 L59 18 L48.6 21.6 L45 32 L41.4 21.6 L31 18 L41.4 14.4 Z" fill="${spark}"/>`].join('\n  ');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const p = loadPalette();
  for (const [file, colours] of [['mark.svg', p.mark.light], ['mark-ondark.svg', p.mark.dark]]) {
    writeFileSync(
      new URL(`../assets/${file}`, import.meta.url),
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${p.name}">\n  <title>${p.name}</title>\n  ${markBody(colours)}\n</svg>\n`,
    );
  }
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
