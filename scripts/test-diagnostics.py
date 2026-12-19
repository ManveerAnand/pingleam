"""Test a GUI-subsystem logger probe; never starts PinGleam or creates windows."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

probe = Path(sys.argv[1]).resolve()
assert probe.name == 'diagnostic_probe.exe', 'Only the no-window probe may be started'
assert probe.is_file(), probe
with tempfile.TemporaryDirectory(prefix='pingleam-diagnostic-probe-') as temporary:
    for mode in ['thread', 'ffi', 'main', 'unguarded-ffi', 'default-thread', 'default-main']:
        directory = Path(temporary, mode)
        env = dict(os.environ, LOCALAPPDATA=str(directory), RUST_BACKTRACE='1')
        env.pop('WINDOW_PIN_TEST_DIR', None)
        run = subprocess.run([str(probe), mode], env=env, capture_output=True,
                             timeout=30, creationflags=subprocess.CREATE_NO_WINDOW)
        if mode.startswith('default-'):
            assert (run.returncode == 0) == (mode == 'default-thread')
            print(f'{mode}: exit={run.returncode} stderr_bytes={len(run.stderr)}')
            continue
        log = directory / 'dev.windowtools.pingleam/logs/pingleam.log'
        text = log.read_text(encoding='utf-8')
        assert ' start version=' in text
        assert ' panic message=diagnostic ' in text
        assert 'location=diagnostic_probe.rs:' in text
        assert 'diagnostic_probe' in text
        assert temporary not in text
        assert (run.returncode == 0) == (mode not in ['main', 'unguarded-ffi'])
        if mode == 'ffi':
            assert 'callback-panic-contained probe-ffi' in text
        if mode not in ['main', 'unguarded-ffi']:
            assert 'probe-survived' in text
        print(f'{mode}: exit={run.returncode} durable_panic_log=yes stderr_bytes={len(run.stderr)}')
print('Diagnostic probe checks passed; no PinGleam process started.')
