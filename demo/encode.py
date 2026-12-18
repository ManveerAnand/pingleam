"""Encode only the staged region. No desktop or input APIs here."""
from pathlib import Path
import json
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
TAKE = HERE / 'out'
OUT = HERE.parent / 'media'
FFMPEG = shutil.which('ffmpeg') or r'C:\ProgramData\chocolatey\bin\ffmpeg.exe'
FFPROBE = str(Path(FFMPEG).with_name('ffprobe.exe'))


def ff(*args, raw=False):
    return subprocess.run([FFMPEG, '-hide_banner', '-loglevel', 'error', '-y', *args],
                          check=True, stdout=subprocess.PIPE if raw else None).stdout


def probe(path):
    info = subprocess.check_output([FFPROBE, '-v', 'error', '-show_streams',
                                    '-show_format', '-of', 'json', path])
    return json.loads(info)


def check_size(path, limit):
    size = path.stat().st_size
    print(f'{path.name:26} {size:10,} bytes', flush=True)
    if size > limit:
        raise ValueError(f'{path.name} exceeds {limit:,} bytes')


def still(src, path, width, crop=None, at=0):
    # Use one palette for the entire still. Prefer true colour where it fits.
    inp = ['-ss', str(at), '-i', src]
    filt = (f'crop={crop},' if crop else '') + f'scale={width}:-2:flags=lanczos'
    ff(*inp, '-vf', filt + ',format=rgb24', '-frames:v', '1', '-compression_level', '9', path)
    if path.stat().st_size > 600000:
        ff(*inp, '-filter_complex', filt + ',trim=end_frame=1,split[a][b];'
           '[a]palettegen=reserve_transparent=0[p];[b][p]paletteuse=dither=bayer:bayer_scale=4',
           '-frames:v', '1', '-pix_fmt', 'pal8', path)
    check_size(path, 600000)


def video(name, args, graph, out=OUT):
    mp4 = out / f'{name}.mp4'
    gif = mp4.with_suffix('.gif')
    ff(*args, '-filter_complex', graph + ',fps=30,setsar=1,format=yuv420p[v]',
       '-map', '[v]', '-an', '-c:v', 'libx264', '-preset', 'fast', '-crf', '16',
       '-movflags', '+faststart', mp4)
    print(f'{mp4.name:26} {mp4.stat().st_size:10,} bytes', flush=True)
    limit = 8000000 if name == 'hero' else 5000000
    width = 1000 if name == 'hero' or name.startswith('off-record') else 900
    for colors in (256, 160, 96):
        # A shared palette and stationary dither keep untouched areas still.
        ff('-i', mp4, '-filter_complex',
           f'fps=15,scale={width}:-2:flags=lanczos,split[a][b];'
           f'[a]palettegen=max_colors={colors}:reserve_transparent=0[p];'
           '[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle',
           '-loop', '0', gif)
        if gif.stat().st_size <= limit:
            break
    check_size(gif, limit)


def comparison(left, right, label, left_at, right_at, width, height, region, duration, out=OUT):
    # DisplayMedia can downsample. Map the physical scene to the delivered frame.
    x, y, w, h = region
    stream = probe(right)['streams'][0]
    sx, sy = stream['width'] / width, stream['height'] / height
    if abs(sx - sy) > .01:
        raise ValueError('Unexpected display aspect ratio in stream')
    crop = ':'.join(str(round(n)) for n in (w * sx, h * sy, x * sx, y * sy))
    size = f"scale=720:{round(h * 360 / w) * 2}:flags=lanczos,setsar=1"
    font = "fontfile='C\\:/Windows/Fonts/SegUIVar.ttf':fontsize=32:fontcolor=0xfff9f5"
    graph = (
        f'[0:v]trim=start={left_at}:duration={duration},setpts=PTS-STARTPTS,fps=30,'
        f'crop={w}:{h}:0:0,{size}[a];'
        f'[1:v]trim=start={right_at}:duration={duration},setpts=PTS-STARTPTS,fps=30,'
        f'crop={crop},{size}[b];'
        '[a][b]hstack=shortest=1,pad=iw:ih+78:0:78:color=0x281630,'
        'drawbox=x=719:y=0:w=2:h=ih:color=0xffd6ed@0.28:t=fill,'
        f"drawtext={font}:text='Your screen':x=360-text_w/2:y=38-text_h/2,"
        f"drawtext={font}:text='{label}':x=1080-text_w/2:y=38-text_h/2"
    )
    name = 'off-record-' + ('recording' if label == 'Screen recording' else 'meeting')
    video(name, ['-i', left, '-i', right], graph, out)


def encode():
    meta = json.loads((TAKE / 'timeline.json').read_text())
    OUT.mkdir(exist_ok=True)
    for name, (src, start, duration) in meta['clips'].items():
        pace = f'setpts=(PTS-STARTPTS)*12/{duration},' if name == 'hero' else ''
        video(name, ['-ss', str(start), '-t', str(duration), '-i', TAKE / src],
              f'[0:v]{pace}scale=1440:-2:flags=lanczos')
    for name, (src, width, crop, at) in meta['stills'].items():
        still(TAKE / src, OUT / f'{name}.png', width, crop, at)
    screen_w, screen_h = meta['display']
    x, y, w, h = meta['region']
    left = TAKE / 'local.mkv'
    for label, src, start in meta['receivers']:
        is_share = src.endswith('.webm')
        comparison(left, TAKE / src, label, meta['local'], start,
                   screen_w if is_share else meta['width'], screen_h if is_share else h,
                   (x if is_share else 0, y if is_share else 0, w, h), meta['duration'])


if __name__ == '__main__':
    encode()
