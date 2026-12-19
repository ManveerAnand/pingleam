// Quick look at single frames without a full render.
// node frames.mjs <Composition> <frame> [frame...]   -> FOOTAGE/motion/work/test/<comp>-<frame>.png
import {bundle} from '@remotion/bundler';
import {renderStill, selectComposition} from '@remotion/renderer';
import path from 'node:path';
import fs from 'node:fs';

const foot = process.env.PINGLEAM_FOOTAGE || 'D:/PinGleamFootage';
const publicDir = path.join(foot, 'motion/work/public');
const outDir = path.join(foot, 'motion/work/test');
fs.mkdirSync(outDir, {recursive: true});
const [id, ...frames] = process.argv.slice(2);
const serveUrl = await bundle({entryPoint: path.resolve('src/index.ts'), publicDir});
const composition = await selectComposition({serveUrl, id});
for (const f of frames.map(Number)) {
  const output = path.join(outDir, `${id}-${f}.png`);
  await renderStill({serveUrl, composition, frame: f, output});
  console.log(output);
}
