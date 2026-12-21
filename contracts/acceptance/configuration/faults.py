"""Run temporary faulty copies. A compiler failure never counts as detection."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
source = (here / 'reload.rs').read_text()
faults = [
    ('active.authority != base.authority', 'active.authority < base.authority', 'reload_bounds'),
    ('active.revision != base.revision', 'active.revision < base.revision', 'competing_writers'),
    ('if cancelled {', 'if cancelled && false {', 'reload_bounds'),
    ('.min(base.limits.layer)', '.min(base.limits.layer.max(24))', 'reload_bounds'),
    ('.min(policy)', '.min(policy.max(24))', 'reload_bounds'),
    ('size > self.bytes', 'size >= self.bytes', 'queue_reload'),
    ('items.min(permit)', 'items.max(permit)', 'queue_reload'),
    ('return Some(end);', 'return end.checked_add(1);', 'rt_drain_deadline_07'),
    ('remaining.min(s.limits.drain)', 'remaining.max(s.limits.drain)', 'rt_drain_deadline_02'),
]
with tempfile.TemporaryDirectory() as tmp:
    for name in ['contracts/acceptance/configuration/check.py',
                 'contracts/acceptance/runtime/drain-policy-fixtures.json',
                 'configurations/defaults/limits.toml']:
        dest = Path(tmp) / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(here.parents[2] / name, dest)
    work = Path(tmp) / 'contracts/acceptance/configuration'
    for old, new, test in faults:
        if source.count(old) != 1:
            raise ValueError(old)
        (work / 'reload.rs').write_text(source.replace(old, new))
        result = subprocess.run([sys.executable, work/'check.py'], capture_output=True,
                                text=True, timeout=30)
        if not result.returncode or f'test {test} ... FAILED' not in result.stdout:
            raise RuntimeError((old,result.stdout,result.stderr))
        print('Detected', new, 'by', test)
