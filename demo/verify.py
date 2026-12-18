"""Decode all deliverables, produce local review sheets and check the comparison frames."""
from encode import OUT, TAKE, ff, probe, check_size


def verify():
    TAKE.mkdir(exist_ok=True)
    for name in ['hero', 'pick', 'opacity', 'click-through', 'unpin-all',
                 'off-record-meeting', 'off-record-recording']:
        proof = name.startswith('off-record')
        for ext in ['mp4', 'gif']:
            path = OUT / f'{name}.{ext}'
            info = probe(path)
            stream, = info['streams']
            duration = float(info['format']['duration'])
            if not (11.8 < duration < 12.2 if name == 'hero' else 4 <= duration <= (9 if proof else 8)):
                raise ValueError(f'{path.name} has duration {duration}')
            if ext == 'gif':
                if stream['width'] != (1000 if name == 'hero' or proof else 900):
                    raise ValueError('GIF width mismatch')
                if abs(int(stream['nb_frames']) / duration - 15) > .2:
                    raise ValueError('GIF frame rate mismatch')
                check_size(path, 8000000 if name == 'hero' else 5000000)
            else:
                if (stream['codec_name'], stream['pix_fmt'], stream['r_frame_rate']) != (
                        'h264', 'yuv420p', '30/1'):
                    raise ValueError('Unexpected MP4 format')
                data = path.read_bytes()
                if not 0 < data.index(b'moov') < data.index(b'mdat'):
                    raise ValueError('MP4 needs faststart')
                print(f'{path.name:26} {len(data):10,} bytes   {duration:.2f}s')
            # Check the overlapping part of both notes positions in every frame.
            # A dark landscape should remain much darker than the light notes.
            if proof:
                pixels = ff('-xerror', '-i', path, '-vf',
                            'scale=1440:714,crop=1440:106:0:460,scale=10:1:flags=area,format=gray',
                            '-fps_mode', 'passthrough', '-f', 'rawvideo', '-', raw=True)
                delta = [a - b for a, b in zip(pixels[2::10], pixels[7::10])]
                if min(delta) < 40:
                    raise ValueError(f'Inspect {path.name}, frame {delta.index(min(delta))}')
                print(f'    {len(delta)} frames checked, minimum notes contrast {min(delta)}')
            ff('-xerror', '-i', path, '-vf', 'fps=2,scale=350:-2,tile=4x6',
               '-frames:v', '1', '-q:v', '2', TAKE / (path.name + '.jpg'))
    for name in ['app-dark', 'app-light', 'picker', 'flyout']:
        path = OUT / (name + '.png')
        check_size(path, 600000)
        ff('-xerror', '-i', path, '-f', 'null', '-')


if __name__ == '__main__':
    verify()
