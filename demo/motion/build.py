"""One command for the whole motion trailer package.

python build.py [FOOTAGE_DIR]          (default D:/PinGleamFootage)
Reads only the raw takes; writes everything to FOOTAGE_DIR/motion. Re-running is safe.
Steps: music -> clip proxies -> Remotion renders -> loudness + mux -> stills -> review sheets.
"""
import json, re, shutil, subprocess, sys
from pathlib import Path

HERE = Path(__file__).parent.resolve()
REPO = HERE.parent.parent
FOOT = Path(sys.argv[1] if len(sys.argv) > 1 else 'D:/PinGleamFootage').resolve()
OUT = FOOT / 'motion'
WORK = OUT / 'work'
PUB = WORK / 'public'
REVIEW = OUT / 'review'
MUSIC = OUT / 'music'
T = json.loads((HERE / 'src' / 'timeline.json').read_text(encoding='utf-8'))
FPS = T['fps']


def run(*args, **kw):
    print('>', ' '.join(str(a) for a in args)[:200], flush=True)
    return subprocess.run([str(a) for a in args], check=True, **kw)


def ff(*args):
    run('ffmpeg', '-y', '-nostdin', '-hide_banner', '-loglevel', 'error', *args)


def probe(f):
    return json.loads(subprocess.run(['ffprobe', '-v', 'error', '-show_streams', '-show_format', '-of', 'json', str(f)],
                                     capture_output=True, check=True).stdout)


def proxies():
    """Each clip is cut, cropped to its box and retimed to exactly its segment length at 60 fps."""
    (PUB / 'clips').mkdir(parents=True, exist_ok=True)
    for key in ('trailer', 'short'):
        for s in T[key]['segments']:
            if 'src' not in s:
                continue
            box = s.get('cam', [None])[0] or T['boxes'][s['box']]
            for suffix, src, start, rate in (('', s['src'], s['in'], s['rate']),
                                             ('-b', s.get('other'), s.get('otherIn'), s.get('otherRate', s['rate']))):
                if not src:
                    continue
                dest = PUB / 'clips' / f"{s['id']}{suffix}.mp4"
                stamp = json.dumps([s, box, (FOOT / src).stat().st_mtime, 'bf0'])
                tag = dest.with_suffix('.json')
                if dest.exists() and tag.exists() and tag.read_text() == stamp:
                    continue
                x, y, w, h = box
                vfr = src.endswith('.webm')  # Chrome share: variable frame rate, normalise before trimming
                pre = [] if vfr else ['-ss', f'{start:.4f}']
                trim = f'fps={FPS},trim=start={start:.4f},' if vfr else ''
                ff(*pre, '-i', FOOT / src, '-an', '-vf',
                   f'{trim}crop={w}:{h}:{x}:{y},setpts=(PTS-STARTPTS)/{rate},fps={FPS}',
                   '-frames:v', s['dur'], '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-g', '30', '-bf', '0',
                   '-pix_fmt', 'yuv420p', dest)
                n = int(probe(dest)['streams'][0].get('nb_frames', 0))
                if n != s['dur']:
                    raise SystemExit(f'{dest.name}: {n} frames, expected {s["dur"]} (source too short?)')
                tag.write_text(stamp)
    # fonts and icon from the repo (small files)
    (PUB / 'fonts').mkdir(exist_ok=True)
    for f in ('syne-latin.woff2', 'plus-jakarta-sans-latin.woff2', 'jetbrains-mono-latin.woff2'):
        shutil.copy2(REPO / 'site' / 'fonts' / f, PUB / 'fonts' / f)
    shutil.copy2(REPO / 'brand' / 'final' / 'icon.svg', PUB / 'icon.svg')


def loudnorm(src, dest, extra=()):
    """Two-pass EBU R128 to -14 LUFS, true peak -1.5 dBTP (linear gain when possible)."""
    p = subprocess.run(['ffmpeg', '-hide_banner', '-nostats', '-i', str(src), '-af',
                        'loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json', '-f', 'null', '-'],
                       capture_output=True, text=True).stderr
    m = json.loads(re.findall(r'\{[^{}]*\}', p)[-1])
    af = (f"loudnorm=I=-14:TP=-1.5:LRA=11:measured_I={m['input_i']}:measured_TP={m['input_tp']}:"
          f"measured_LRA={m['input_lra']}:measured_thresh={m['input_thresh']}:offset={m['target_offset']}:linear=true,"
          'aresample=48000')
    ff('-i', src, '-af', af, *extra, dest)


def music():
    run(sys.executable, HERE / 'music.py', MUSIC)
    shutil.copy2(HERE / 'MUSIC-LICENSE.md', MUSIC / 'LICENSE.md')
    for raw in MUSIC.glob('*-raw.wav'):
        loudnorm(raw, raw.with_name(raw.name.replace('-raw', '')), ['-c:a', 'pcm_s24le'])
        raw.unlink()


def remotion(*args):
    npx = shutil.which('npx.cmd') or shutil.which('npx')
    run(npx, 'remotion', *args, '--public-dir', PUB, cwd=HERE)


def render():
    WORK.mkdir(parents=True, exist_ok=True)
    common = ['--codec', 'h264', '--crf', '14', '--pixel-format', 'yuv420p', '--muted', '--image-format', 'jpeg',
              '--jpeg-quality', '95', '--concurrency', '6']
    remotion('render', 'src/index.ts', 'Trailer', WORK / 'trailer-video.mp4', *common)
    remotion('render', 'src/index.ts', 'Short', WORK / 'short-video.mp4', *common)
    remotion('still', 'src/index.ts', 'Poster', OUT / 'poster-motion.png')
    remotion('still', 'src/index.ts', 'Thumb', OUT / 'thumb-motion.png')


def mux(video, audio, dest):
    """Re-encode to the delivery spec: H.264 High, yuv420p, 60 fps, AAC 320k 48 kHz, faststart."""
    v = ['-c:v', 'libx264', '-profile:v', 'high', '-preset', 'slow', '-crf', '16', '-pix_fmt', 'yuv420p',
         '-r', FPS, '-movflags', '+faststart']
    if audio:
        ff('-i', video, '-i', audio, '-map', '0:v', '-map', '1:a', *v, '-c:a', 'aac', '-b:a', '320k', '-ar', 48000,
           '-ac', 2, '-shortest', dest)
    else:
        ff('-i', video, '-an', *v, dest)


def finish():
    # music() wrote mix-*.wav already normalised to -14 LUFS; they are working files, not deliverables.
    for f in ('mix-trailer.wav', 'mix-short.wav', 'sfx-trailer.wav', 'sfx-short.wav'):
        if (MUSIC / f).exists():
            (MUSIC / f).replace(WORK / f)
    mux(WORK / 'trailer-video.mp4', WORK / 'mix-trailer.wav', OUT / 'trailer-motion-16x9.mp4')
    mux(WORK / 'short-video.mp4', WORK / 'mix-short.wav', OUT / 'short-motion-9x16.mp4')
    # No music; keeps the UI sound effects so a new track can be laid under it.
    mux(WORK / 'trailer-video.mp4', WORK / 'sfx-trailer.wav', OUT / 'trailer-motion-silent.mp4')


def review():
    REVIEW.mkdir(exist_ok=True)
    lines = []
    for name in ('trailer-motion-16x9', 'short-motion-9x16', 'trailer-motion-silent'):
        f = OUT / f'{name}.mp4'
        info = probe(f); v = next(s for s in info['streams'] if s['codec_type'] == 'video')
        dur = float(info['format']['duration'])
        tall = v['height'] > v['width']
        cols = 10 if not tall else 10
        rows = -(-int(round(dur)) // cols)
        ff('-i', f, '-vf', f"fps=1,scale={'216:384' if tall else '384:216'},"
           f"drawtext=fontfile='C\\:/Windows/Fonts/arial.ttf':text='%{{eif\\:t\\:d}}s':x=4:y=4:fontsize=18:"
           f"fontcolor=white:box=1:boxcolor=black@0.6,tile={cols}x{rows}:padding=4:color=0x111111",
           '-frames:v', 1, '-q:v', 3, '-update', 1, REVIEW / f'{name}-sheet.jpg')
        e = subprocess.run(['ffmpeg', '-hide_banner', '-nostats', '-i', str(f), '-af', 'ebur128=peak=true', '-f', 'null',
                            '-'], capture_output=True, text=True).stderr if name != 'trailer-motion-silent' else ''
        summary = e[e.rfind('Summary:'):] if e else '(no music; SFX only, not loudness-normalised)\n'
        size = f.stat().st_size
        lines.append(f"## {name}.mp4\n{v['width']}x{v['height']} {v['avg_frame_rate']} fps {v['profile']} "
                     f"{v['pix_fmt']}, {dur:.3f} s, {size / 1e6:.1f} MB\n```\n{summary.strip()}\n```\n")
    (REVIEW / 'loudness.md').write_text('# Loudness (ffmpeg ebur128, true peak)\n\n' + '\n'.join(lines), encoding='utf-8')
    print('\n'.join(lines))


if __name__ == '__main__':
    steps = {'music': music, 'proxies': proxies, 'render': render, 'finish': finish, 'review': review}
    only = [a for a in sys.argv[2:] if a in steps]
    for name, step in steps.items():
        if not only or name in only:
            print(f'== {name}', flush=True)
            step()
