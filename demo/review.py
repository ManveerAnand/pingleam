"""Offline checks and four full-display samples per take. Never edits the footage."""
import argparse
import json
from pathlib import Path
import subprocess as sp

from encode import FFMPEG, FFPROBE, probe


def sheet(folder, shot):
    rows = []
    out = folder / 'review'
    out.mkdir(exist_ok=True)
    for path in sorted(folder.glob(shot + '-take*.*')):
        if path.suffix not in ('.mp4', '.webm'):
            continue
        info = probe(path)
        stream, = info['streams']
        if path.suffix == '.webm':
            # MediaRecorder often omits the container duration.
            packets = sp.check_output([FFPROBE, '-v', 'error', '-show_entries', 'packet=pts_time',
                                       '-of', 'json', path])
            duration = float(json.loads(packets)['packets'][-1]['pts_time'])
        else:
            duration = float(stream['duration'])
            if stream['r_frame_rate'] != '60/1' or duration < (3 if shot == 'E1-tray' else 4):
                raise ValueError(f'Check incomplete capture {path.name}')
        rate = stream['avg_frame_rate']
        print(path.name, round(duration, 3), stream['width'], stream['height'], 'VFR' if rate == '0/0' else rate)
        row = out / (path.stem + '.jpg')
        if not row.exists() or row.stat().st_mtime < path.stat().st_mtime:
            sp.run([FFMPEG, '-loglevel', 'error', '-y', '-threads', '2', '-i', path, '-vf',
                    f'fps=4/{duration},scale=400:-2,tile=4x1', '-frames:v', '1', '-q:v', '2',
                    '-update', '1', row], check=True)
        rows.append(row)
    if len(rows) > 1:
        sources = [arg for row in rows for arg in ['-i', row]]
        sp.run([FFMPEG, '-loglevel', 'error', '-y', *sources, '-filter_complex', f'vstack=inputs={len(rows)}',
                '-frames:v', '1', '-q:v', '2', '-update', '1', out / (shot + '.jpg')], check=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('shots', nargs='+')
    parser.add_argument('--out', type=Path, default=Path('D:/PinGleamFootage'))
    args = parser.parse_args()
    for name in args.shots:
        sheet(args.out, name)
