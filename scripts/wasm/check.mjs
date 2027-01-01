// node scripts/wasm/check.mjs: the SVG drawn inside WebAssembly equals the native one, byte for byte.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const run = (args, cwd) => execFileSync('cargo', args, { cwd, stdio: 'inherit' });

run(['build', '--release', '--locked', '--target', 'wasm32-unknown-unknown', '--target-dir', join(root, 'target')], here);
const wasm = new WebAssembly.Module(readFileSync(join(root, 'target/wasm32-unknown-unknown/release/flintstack_wasm_check.wasm')));
const imports = WebAssembly.Module.imports(wasm);
if (imports.length > 0) throw new Error(`the module asks for ${JSON.stringify(imports)}`);
const { svg, memory } = new WebAssembly.Instance(wasm).exports;
const packed = BigInt.asUintN(64, svg());
const start = Number(packed >> 32n);
const inWasm = Buffer.from(new Uint8Array(memory.buffer, start, Number(packed & 0xffffffffn)));

const sample = readFileSync(join(here, 'src/lib.rs'), 'utf8').match(/SAMPLE: &str = "\\\n([\s\S]*?)";/)[1].replaceAll('\\t', '\t');
const dir = mkdtempSync(join(tmpdir(), 'flintstack-wasm-'));
writeFileSync(join(dir, 'in.perf'), sample);
run(['run', '--quiet', '--locked', '--example', 'perf_to_svg', '--', join(dir, 'in.perf'), join(dir, 'out.svg')], root);
const native = readFileSync(join(dir, 'out.svg'));

if (inWasm.length === 0 || !inWasm.equals(native)) {
  throw new Error(`WebAssembly drew ${inWasm.length} bytes, native ${native.length}, and they differ`);
}
console.log(`wasm: ${inWasm.length} bytes of SVG, equal to the native ones, no imports`);
