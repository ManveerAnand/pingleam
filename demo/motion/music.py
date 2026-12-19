"""Original PinGleam theme, stems and UI sound effects, synthesized from scratch with numpy.

python music.py OUT_DIR
Every sample is generated here (no recordings, no samples, no loops from elsewhere), so the
output is original and free to use. Arrangement and SFX times come from src/timeline.json.
"""
import json, sys, wave
from pathlib import Path
import numpy as np
from scipy.signal import butter, sosfilt, fftconvolve

SR = 48000
HERE = Path(__file__).parent
T = json.loads((HERE / 'src' / 'timeline.json').read_text(encoding='utf-8'))
BEAT = 60 / T['bpm']
BAR = 4 * BEAT
rng = np.random.default_rng(7)  # fixed seed: re-renders are identical

# A minor, bright voicings: Am9, Fmaj7, Cadd9, G6. One chord per bar.
CHORDS = [[57, 60, 64, 71], [53, 57, 60, 64], [55, 60, 62, 64], [55, 59, 62, 64]]
ROOTS = [33, 29, 36, 31]
hz = lambda m: 440 * 2 ** ((m - 69) / 12)


def filt(x, kind, f, order=2):
    return sosfilt(butter(order, f, kind, fs=SR, output='sos'), x, axis=-1)


def env(n, a, d):
    """Attack (s) then exponential decay time-constant d (s)."""
    t = np.arange(n) / SR
    return np.minimum(t / max(a, 1e-4), 1) * np.exp(-np.maximum(t - a, 0) / d)


def saw(f, n, phase=0.0):
    return 2 * ((phase + f * np.arange(n) / SR) % 1) - 1


def add(buf, sig, t, gain=1.0):
    i = int(round(t * SR))
    if i >= buf.shape[-1]:
        return
    sig = sig[..., :buf.shape[-1] - i]
    buf[..., i:i + sig.shape[-1]] += gain * sig


def stereo(x, width=0.0):
    return np.stack([x * (1 - width), x * (1 + width)]) if x.ndim == 1 else x


# ---------- instruments ----------
def kick(muffled=False):
    n = int(.45 * SR); t = np.arange(n) / SR
    f = 46 + 110 * np.exp(-t / .045)
    body = np.sin(2 * np.pi * np.cumsum(f) / SR) * env(n, .002, .22)
    click = filt(rng.standard_normal(n), 'highpass', 2500) * env(n, .0005, .006) * .25
    k = np.tanh(1.6 * (body + (0 if muffled else click)))
    return k * .9


def clap():
    n = int(.5 * SR); x = np.zeros(n)
    noise = filt(rng.standard_normal(n), 'bandpass', [900, 4200])
    for k, off in enumerate([0, .009, .018]):
        i = int(off * SR); x[i:] += noise[:n - i] * env(n - i, .0005, .008) * (.7 + .15 * k)
    x += noise * env(n, .02, .11) * .6
    return x * .55


def hat(open_=False):
    n = int((.32 if open_ else .07) * SR)
    x = filt(rng.standard_normal(n), 'highpass', 7500)
    return x * env(n, .0005, .09 if open_ else .018) * .32


def pluck(m, n=int(.5 * SR)):
    f = hz(m)
    x = .6 * saw(f, n) + .4 * saw(f * 1.004, n, .3)
    x = filt(x * env(n, .002, .16), 'lowpass', min(5200, f * 7))
    return x * .3


def pad_note(m, n):
    f = hz(m)
    x = sum(saw(f * (1 + d), n, ph) for d, ph in [(-.011, .1), (-.004, .7), (0, .3), (.005, .9), (.012, .5)]) / 5
    return x


def riser(n):
    t = np.arange(n) / SR; p = t / t[-1]
    noise = rng.standard_normal(n)
    out = np.zeros(n); blk = 2400
    for i in range(0, n, blk):  # sweeping band-pass, block-wise
        c = 300 + 7000 * p[i] ** 2
        out[i:i + blk] = filt(noise[i:i + blk + 0], 'bandpass', [c * .7, min(c * 1.4, 20000)])[:blk]
    tone = np.sin(2 * np.pi * np.cumsum(220 + 660 * p ** 2) / SR) * .15
    return (out * .5 + tone) * p ** 2 * .5


def impact():
    n = int(2.6 * SR); t = np.arange(n) / SR
    boom = np.sin(2 * np.pi * np.cumsum(38 + 70 * np.exp(-t / .08)) / SR) * env(n, .003, .7)
    crash = filt(rng.standard_normal((2, n)), 'highpass', 3000) * env(n, .002, .55) * .18
    return stereo(np.tanh(1.5 * boom) * .85) + crash


def whoosh(n=int(.55 * SR)):
    p = np.linspace(0, 1, n)
    x = filt(rng.standard_normal(n), 'bandpass', [600, 5000]) * np.sin(np.pi * p) ** 2
    return np.stack([x * (1.2 - p), x * (.2 + p)]) * .22


def tick(f=3200, d=.012, gain=.35):
    n = int(.08 * SR)
    x = filt(rng.standard_normal(n), 'bandpass', [f * .6, f * 1.6]) * env(n, .0003, d)
    x += np.sin(2 * np.pi * f * .5 * np.arange(n) / SR) * env(n, .0005, d * .6) * .4
    return x * gain


def pop(f0=700, f1=1300, gain=.22):
    n = int(.16 * SR); t = np.arange(n) / SR
    return np.sin(2 * np.pi * np.cumsum(f0 + (f1 - f0) * np.minimum(t / .05, 1)) / SR) * env(n, .002, .045) * gain


def blip():
    n = int(.12 * SR)
    return np.sin(2 * np.pi * 1046.5 * np.arange(n) / SR) * env(n, .002, .03) * .18


def thump():
    n = int(.3 * SR); t = np.arange(n) / SR
    return np.sin(2 * np.pi * np.cumsum(60 + 90 * np.exp(-t / .03)) / SR) * env(n, .001, .08) * .6


def reverb(x, seconds=1.8, wet=.25):
    n = int(seconds * SR)
    ir = rng.standard_normal((2, n)) * np.exp(-np.arange(n) / SR / (seconds / 6.9))
    ir = filt(ir, 'lowpass', 6000)
    ir /= np.abs(ir).sum(axis=1, keepdims=True) ** .5 * 6
    y = np.stack([fftconvolve(x[c], ir[c])[:x.shape[1]] for c in range(2)])
    return x + wet * y


# ---------- arrangement ----------
def compose(music, total):
    bars = music['bars']
    n = int(total * SR) + SR
    drums, bass, pads, arp, fx = (np.zeros((2, n)) for _ in range(5))
    kicks = []
    intro = range(music['intro'][0], music['intro'][1] + 1)
    opened = range(music['open'][0], music['open'][1] + 1) if music['open'] else range(0)
    final = music['final']

    def section(b):
        if b in intro: return 'intro'
        if b in music['breaks']: return 'break'
        if b >= final: return 'final'
        if b in opened: return 'open'
        return 'full'

    for b in range(1, bars + 1):
        t0 = (b - 1) * BAR; s = section(b); ch = (b - 1) % 4
        # drums
        if s in ('intro', 'full', 'open'):
            for q in range(4):
                if s == 'full' or q % 2 == 0:
                    add(drums, stereo(kick(s == 'intro')), t0 + q * BEAT, .55 if s == 'intro' else 1)
                    kicks.append(t0 + q * BEAT)
        if s == 'full':
            for q in (1, 3):
                add(drums, stereo(clap(), .1), t0 + q * BEAT, .8)
            for k in range(16):
                add(drums, stereo(hat(), .3 * (1 if k % 2 else -1)), t0 + k * BEAT / 4, [.55, .25, .9, .3][k % 4])
            for q in range(4):
                add(drums, stereo(hat(True), -.2), t0 + (q + .5) * BEAT, .35)
        if s == 'open':
            for k in range(0, 16, 2):
                add(drums, stereo(hat(), .2), t0 + k * BEAT / 4, .35)
        if b == music['fill']:  # snare roll into the next section
            hits = [8 + i for i in range(8)]  # 16ths on beats 3-4
            for i, k in enumerate(hits):
                add(drums, stereo(clap(), .1), t0 + k * BEAT / 4, .35 + .06 * i)
            for i in range(8):  # 32nds on the last beat
                add(drums, stereo(clap(), .1), t0 + 3 * BEAT + i * BEAT / 8, .5 + .05 * i)
        # bass: sustained sub + offbeat 8th mid bass in full sections
        if s in ('full', 'open', 'break'):
            m = ROOTS[ch]; L = int(BAR * SR)
            sub = np.sin(2 * np.pi * hz(m) * np.arange(L) / SR) * env(L, .01, 8)
            add(bass, stereo(sub * (.4 if s == 'break' else .55)), t0)
            if s == 'full':
                for q in range(4):
                    L8 = int(BEAT / 2 * SR)
                    mid = filt(saw(hz(m + 12), L8), 'lowpass', 380) * env(L8, .004, .09)
                    add(bass, stereo(np.tanh(2 * mid) * .3), t0 + (q + .5) * BEAT)
        if s == 'final' and b == final:
            L = int(4 * BAR * SR)
            sub = np.sin(2 * np.pi * hz(ROOTS[0]) * np.arange(L) / SR) * env(L, .01, 1.6)
            add(bass, stereo(sub * .5), t0)
        # pad
        if s != 'final':
            L = int(BAR * SR) + int(.05 * SR)
            chord = sum(pad_note(m, L) for m in CHORDS[ch]) / 4
            fade = np.minimum(1, np.minimum(np.arange(L), L - np.arange(L)) / (.03 * SR))
            add(pads, np.stack([chord, np.roll(chord, 240)]) * fade * (1.3 if s == 'break' else .9 if s == 'intro' else .5), t0)
        elif b == final:
            L = int((bars - final + 1) * BAR * SR)
            chord = sum(pad_note(m, L) for m in CHORDS[0] + [76]) / 5
            add(pads, np.stack([chord, np.roll(chord, 240)]) * env(L, .02, 1.9) * .6, t0)
        # arp: 16ths over chord tones an octave up
        if s in ('full', 'open', 'break') and not (s == 'full' and b == music['drops'][0]):
            tones = sorted(CHORDS[ch]); order = [0, 2, 1, 3, 2, 3, 1, 2]
            up = 12 if (b >= music['drops'][-1] and s == 'full') else 0
            for k in range(16):
                m = tones[order[k % 8]] + 12 + (12 if k % 8 == 7 else 0) + up
                add(arp, stereo(pluck(m), .35 * (1 if k % 2 else -1)), t0 + k * BEAT / 4, .8 if s != 'break' else .6)
        # fx
        if b + 1 in music['drops']:
            r = riser(int(BAR * SR)); add(fx, stereo(r), t0)
        if b in music['drops'] or b == final:
            add(fx, impact(), t0, .9)
    # pad: low-pass, sidechain, reverb
    pads = filt(filt(pads, 'lowpass', 2600), 'highpass', 140)
    arp = filt(arp, 'highpass', 250)
    d = int(.75 * BEAT * SR)  # dotted-8th ping-pong delay
    delayed = np.zeros_like(arp); delayed[0, d:] = arp[1, :-d] * .35; delayed[1, 2 * d:] = arp[0, :-2 * d] * .25
    arp = arp + delayed
    t = np.arange(n) / SR
    duck = np.ones(n)
    for k in kicks:
        i = int(k * SR); m = min(n - i, int(.4 * SR))
        duck[i:i + m] *= 1 - .65 * np.exp(-np.arange(m) / SR / .085)
    pads, bass = pads * duck, bass * (.35 + .65 * duck)
    arp = arp * (.6 + .4 * duck)
    pads = reverb(pads, 2.2, .35); arp = reverb(arp, 1.6, .25)
    drums = filt(drums, 'highpass', 30)
    # muffled intro: low-pass everything before the first drop
    cut = int((music['drops'][0] - 1) * BAR * SR)
    for st in (drums, pads, arp):
        low = filt(st, 'lowpass', 420)
        xf = np.clip((np.arange(n) - cut) / (.02 * SR), 0, 1)
        st[:] = low * (1 - xf) + st * xf
    # final fade-out to silence at the end of the piece
    end = int(total * SR); fade = int(3.5 * SR)
    g = np.ones(n); g[end - fade:end] = np.linspace(1, 0, fade) ** 2; g[end:] = 0
    stems = {'drums': drums * .8, 'bass': bass * .9, 'music': (pads * .55 + arp * .5), 'fx': fx * .5}
    return {k: v * g for k, v in stems.items()}


def ui_sfx(timeline, total):
    n = int(total * SR) + SR
    out = np.zeros((2, n)); f = T['fps']
    for s in timeline['segments']:
        at = lambda fr: (s['from'] + fr) / f
        k = s.get('keys')
        if k:
            caps = k['caps']; press = k.get('press', [])
            if len(press) == len(caps):
                for p in press: add(out, stereo(tick()), at(p))
            else:
                for p in press:
                    add(out, stereo(tick(2600, .016, .45)), at(p))
                    if k.get('slam'): add(out, stereo(thump()), at(p))
            if k.get('hold'): add(out, stereo(tick(2200, .01, .25)), at(k['hold'][1]))
            if k.get('flip'): add(out, stereo(tick(3600, .012, .4)), at(k['flip']['at']))
        for c in s.get('clicks', []): add(out, stereo(pop()), at(c['at']))
        if 'bookmark' in s: add(out, stereo(pop(900, 1500, .18)), at(s['bookmark']))
        for fa in s.get('factsAt', []): add(out, stereo(pop(600, 900, .12)), at(fa))
        if s['kind'] == 'split':
            if s['from'] == min(x['from'] for x in timeline['segments'] if x['kind'] == 'split'):
                add(out, whoosh(), at(-14), 1.0)
            add(out, stereo(blip()), at(24))
        if s['kind'] in ('offcard', 'end'):
            add(out, whoosh(), at(-20), .8)
    return out


def limit(x, ceiling=.89):
    """Look-ahead peak limiter (5 ms) with 80 ms release."""
    peak = np.abs(x).max(axis=0)
    la = int(.005 * SR)
    need = np.minimum(1, ceiling / np.maximum(peak, 1e-9))
    from scipy.ndimage import minimum_filter1d
    g = minimum_filter1d(need, 2 * la + 1)
    rel = np.exp(-1 / (.08 * SR)); out = np.empty_like(g); cur = 1.0
    for i in range(len(g)):  # simple one-pole release
        cur = g[i] if g[i] < cur else g[i] + (cur - g[i]) * rel
        out[i] = cur
    g = np.convolve(out, np.ones(la) / la, mode='same')
    return x * np.minimum(g, need)


def master(mix):
    mix = filt(mix, 'highpass', 25)
    mix = np.tanh(mix * 1.15) / 1.15  # gentle bus saturation
    return limit(mix)


def write(path, x):
    x = np.clip(x, -1, 1)
    i32 = np.ascontiguousarray((x.T * (2 ** 23 - 1)).astype('<i4'))
    raw = i32.view(np.uint8).reshape(-1, 4)[:, :3].tobytes()
    with wave.open(str(path), 'wb') as w:
        w.setnchannels(2); w.setsampwidth(3); w.setframerate(SR); w.writeframes(raw)


def main(out):
    out = Path(out); (out / 'stems').mkdir(parents=True, exist_ok=True)
    for name, key in (('pingleam-theme', 'trailer'), ('pingleam-short', 'short')):
        tl = T[key]; total = tl['frames'] / T['fps']
        stems = compose(tl['music'], total)
        n = int(total * SR)
        music = sum(stems.values())[:, :n]
        if key == 'trailer':
            for k, v in stems.items(): write(out / 'stems' / f'{k}.wav', v[:, :n] * .7)
        write(out / f'{name}-raw.wav', master(music))
        sfx = ui_sfx(tl, total)[:, :n]
        write(out / f'sfx-{key}.wav', limit(sfx))
        write(out / f'mix-{key}-raw.wav', master(music + sfx * 1.1))
        print('wrote', name, round(total, 2), 's')


if __name__ == '__main__':
    main(sys.argv[1])
