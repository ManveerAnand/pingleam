// Windows export adapted from ../logo/export.mjs. From brand/final on Node 22+:
// npm install --no-save --package-lock=false @resvg/resvg-js@2.6.2 png-to-ico@3.0.2
// node export.mjs
import { readFileSync, writeFileSync, copyFileSync } from 'node:fs'
import { Resvg } from '@resvg/resvg-js'
import pngToIco from 'png-to-ico'

const out = '../../src-tauri/icons'
function frame(source, size) {
  const svg = readFileSync(`${source}.svg`, 'utf8')
  return new Resvg(svg, { fitTo: { mode: 'width', value: size }, font: { loadSystemFonts: false } }).render().asPng()
}

// Tauri reads the first layer in development.
const appSizes = [32, 16, 20, 24, 40, 48, 64, 256]
const app = new Map([...appSizes, 128, 512].map(size =>
  [size, frame(size <= 32 ? 'icon-small' : 'icon', size)]))
writeFileSync(`${out}/icon.ico`, await pngToIco(appSizes.map(size => app.get(size))))
for (const [name, size] of [['32x32', 32], ['128x128', 128], ['128x128@2x', 256], ['icon', 512]]) {
  writeFileSync(`${out}/${name}.png`, app.get(size))
}
copyFileSync('icon-small.svg', '../../site/favicon.svg')

// Place the exact exported pixels on each strip at native resolution.
const image = (x, y, size, png) =>
  `<image x="${x-size/2}" y="${y-size/2}" width="${size}" height="${size}" xlink:href="data:image/png;base64,${png.toString('base64')}"/>`
const label = (x, y, text, size = 14, align = 'middle') =>
  `<text x="${x}" y="${y}" font-family="Segoe UI" font-size="${size}" text-anchor="${align}" fill="#422d49">${text}</text>`
let board = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="840" height="590">
  <rect width="840" height="590" fill="#f9f5fa"/>`
board += label(36, 49, 'Orchid Prism', 28, 'start') + label(804, 47, '07   /   WINDOWS', 14, 'end')
board += image(164, 195, 256, app.get(256)) + label(164, 344, '256 px')
board += label(36, 392, 'System tray', 20, 'start')
for (const [index, theme] of ['light', 'dark'].entries()) {
  const bg = index ? '#242225' : '#ffffff'
  const ink = index ? '#ffffff' : '#252227'
  const y = 473 + index * 70
  for (const [left, top, width, height] of [[320, 111 + index * 118, 484, 112], [36, y-32, 768, 64]]) {
    board += `<rect x="${left}" y="${top}" width="${width}" height="${height}" rx="10" fill="${bg}"/>`
  }
  for (const [i, size] of [48, 32, 16].entries()) {
    const x = 402 + i * 160
    if (!index) board += label(x, 95, size + ' px')
    board += image(x, 167 + index * 118, size, app.get(size))
  }
  for (const [i, size] of [16, 20, 24, 32].entries()) {
    const png = frame(`tray-${theme}${size === 16 ? '' : '-' + size}`, size)
    writeFileSync(`${out}/tray-${theme}-${size}.png`, png)
    const x = 132 + i * 192
    if (!index) board += label(x, 424, `${size / 16 * 100}%   /   ${size} px`)
    board += image(x, y, size, png)
    board += `<g transform="translate(${x} ${y}) scale(${size / 16})" stroke="${ink}" stroke-linecap="round" fill="none" stroke-width="1.4">
      <path d="M-35 2l5-5 5 5M23-3Q30-9 37-3M25.5-.5Q30-4.5 34.5-.5M28 2Q30 0 32 2M30 4.5v.2"/>
    </g>`
  }
}
writeFileSync('preview.png', new Resvg(board + '</svg>').render().asPng())
