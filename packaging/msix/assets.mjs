import { Resvg } from '@resvg/resvg-js'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'

const assets = process.argv[2]
mkdirSync(assets, { recursive: true })
const source = name => readFileSync(new URL(`../../brand/final/${name}.svg`, import.meta.url), 'utf8')
const small = source('icon-small')
const regular = source('icon')

function render(name, width, height, size) {
  // Center the original square artwork without stretching the wide tile or splash.
  const x = Math.floor((width - size) / 2)
  const y = Math.floor((height - size) / 2)
  const icon = (size <= 32 ? small : regular).replace(/width="\d+" height="\d+"/,
    `x="${x}" y="${y}" width="${size}" height="${size}"`)
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${icon}</svg>`
  const png = new Resvg(svg, { font: { loadSystemFonts: false } }).render()
  if (png.width !== width || png.height !== height) throw Error(name)
  writeFileSync(join(assets, `${name}.png`), png.asPng())
}

for (const scale of [100, 125, 150, 200, 250, 300, 400]) {
  const px = n => Math.round(n * scale / 100)
  for (const [name, w, h, size] of [
    ['Square44x44Logo', 44, 44, 44],
    ['Square150x150Logo', 150, 150, 120],
    ['Wide310x150Logo', 310, 150, 120],
    ['StoreLogo', 50, 50, 50],
    ['SplashScreen', 620, 300, 150],
  ]) render(`${name}.scale-${scale}`, px(w), px(h), px(size))
}

for (const size of [16, 20, 24, 30, 32, 36, 40, 44, 48, 60, 64, 72, 80, 96, 256]) {
  for (const form of ['', '_altform-unplated', '_altform-lightunplated']) {
    render(`Square44x44Logo.targetsize-${size}${form}`, size, size, size)
  }
}
