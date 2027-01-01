#!/usr/bin/env node
// Renders the benchmark charts (assets/bench-<family>[-dark].svg), the README's benchmark section
// and its headline from bench/results/*.jsonl, as listed in bench/charts.json. Every benchmark
// number in the README comes from here.
// Usage: node scripts/bench-charts.mjs --write | --check   (--check fails on any stale output)
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { cell, digits, fmtMB, fmtMs, fmtRatio, loadRecords } from './bench/data.mjs';
import { barChart } from './bench/svg.mjs';

const mode = process.argv[2];
if (mode !== '--write' && mode !== '--check') throw new Error('usage: bench-charts.mjs --write | --check');
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const config = JSON.parse(readFileSync(join(root, 'bench/charts.json'), 'utf8'));
if (config.inputs.length === 0) throw new Error('bench/charts.json lists no inputs');
const { records, machine, cores } = loadRecords(config.inputs.map((file) => join(root, file)));
const [ours, theirs] = config.contenders;
const threadsOf = (threads) => (threads === 'all' ? cores : threads);
const pair = (workload, threads) =>
  [ours, theirs].map((c) => cell(records, workload, c.id, threadsOf(threads)));

const outputs = new Map();
const sections = [];
let repetitions = Infinity;
for (const family of config.families) {
  const groups = family.workloads.map((w) => ({
    label: w.label,
    values: pair(w.id, w.threads[0]).map((c) => c.mbPerSecond),
  }));
  const subtitle = `MB of input per second, default options on ${cores} logical cores, higher is better`;
  for (const theme of ['light', 'dark']) {
    const chart = barChart({ title: family.title, subtitle, groups, series: [ours.label, theirs.label], theme });
    outputs.set(`assets/bench-${family.id}${theme === 'dark' ? '-dark' : ''}.svg`, chart);
  }
  const rows = family.workloads.flatMap((w) =>
    w.threads.map((threads) => {
      const [a, b] = pair(w.id, threads);
      repetitions = Math.min(repetitions, a.count, b.count);
      return `| ${w.label} | ${digits(a.inputBytes / 1e6)} MB | ${threadsOf(threads)} | ${fmtMs(a.ms)} | ${fmtMs(b.ms)} | ${fmtRatio(a.ms, b.ms)} | ${fmtMB(a.peakBytes)} | ${fmtMB(b.peakBytes)} |`;
    }),
  );
  sections.push([
    `### ${family.title}`,
    '',
    '<picture>',
    `  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-${family.id}-dark.svg">`,
    `  <img src="assets/bench-${family.id}.svg" alt="${family.title}: MB per second for each workload, from the times in the table below" width="100%">`,
    '</picture>',
    '',
    `| workload | input | threads | ${ours.label} | ${theirs.label} | faster | memory | memory, inferno |`,
    '|---|---:|---:|---:|---:|---:|---:|---:|',
    ...rows,
  ].join('\n'));
}

const replace = (text, name, body) => {
  const start = text.indexOf(`<!-- ${name}:start`);
  const from = text.indexOf('-->', start) + 3;
  const end = text.indexOf(`<!-- ${name}:end -->`);
  if (start < 0 || end < from) throw new Error(`README.md has no ${name} markers`);
  return text.slice(0, from) + body + text.slice(end);
};
const [a, b] = pair(config.headline.workload, config.headline.threads);
const headline = `${fmtRatio(a.ms, b.ms)} faster than ${theirs.label} from ${digits(a.inputBytes / 1e6)} MB of \`perf script\` output ${config.headline.input} to the finished SVG (${fmtMs(a.ms)} against ${fmtMs(b.ms)}, ${threadsOf(config.headline.threads)} threads)`;
const loads = records.map((r) => r.load1);
const links = config.inputs.map((file) => `[\`${file}\`](${file})`).join(', ');
const section = `
Machine: ${machine}. One-minute load average before the runs: ${Math.min(...loads)} to ${Math.max(...loads)}. Each cell is the median of ${repetitions} fresh processes; each process reports the median of 5 runs after a warm-up, from input in memory to output in memory. "memory" is what the first run added to the process at its peak. Raw data: ${links}.

${sections.join('\n\n')}
`;
let readme = readFileSync(join(root, 'README.md'), 'utf8');
readme = replace(readme, 'headline', headline);
readme = replace(readme, 'bench', section);
const badge = /\d+\.\d+(?=%C3%97%20faster%20than%20inferno)/g;
if ((readme.match(badge) ?? []).length !== 1) throw new Error('README.md has no speed badge');
readme = readme.replace(badge, (b.ms / a.ms).toFixed(2));
outputs.set('README.md', readme);

let stale = 0;
for (const [name, text] of outputs) {
  const path = join(root, name);
  if ((existsSync(path) ? readFileSync(path, 'utf8') : null) === text) continue;
  if (mode === '--write') writeFileSync(path, text);
  else {
    console.error(`stale: ${name}`);
    stale += 1;
  }
}
if (stale > 0) process.exit(1);
console.log(mode === '--write' ? 'charts and README sections written' : 'charts and README sections are current');
