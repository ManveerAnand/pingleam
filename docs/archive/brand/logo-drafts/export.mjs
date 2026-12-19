import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { Resvg } from '@resvg/resvg-js'
import pngToIco from 'png-to-ico'

const direction = process.argv[2]
if (!['tether', 'overlap', 'pin-cutout'].includes(direction)) {
  throw new Error('Use node export.mjs tether|overlap|pin-cutout')
}

const out = `out/${direction}`
mkdirSync(out, { recursive: true })

function frame(source, size, ink = '#0B1220') {
  const svg = readFileSync(`${direction}-${source}.svg`, 'utf8').replaceAll('#0B1220', ink)
  return new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render().asPng()
}

const appSizes = [16, 20, 24, 32, 40, 48, 64, 256]
const app = appSizes.map(size => frame(size < 32 ? 'app-small' : 'app', size))
writeFileSync(`${out}/app.ico`, await pngToIco(app))

for (const [name, ink] of [['dark', '#0B1220'], ['white', '#FFFFFF']]) {
  const tray = [16, 20, 24, 32].map(size => frame(`tray-${size}`, size, ink))
  writeFileSync(`${out}/tray-${name}-ink.ico`, await pngToIco(tray))
}
