"""Require each altered reference program to compile and then fail an assertion."""
import pathlib
import subprocess
import tempfile

source = pathlib.Path(__file__).with_name("races.rs").read_text()
changes = [
    ("revision", "revision != self.revision", "revision == self.revision"),
    ("stale receipt", "if epoch != self.epoch", "if epoch > self.epoch"),
    ("late output", "Running || self.stopped ||", "Running ||"),
    ("failed setup", "!installed || !authorized", "!installed && !authorized"),
    ("cleanup", "!absent || !metered", "!absent && !metered"),
    ("deadline", "wake >= self.deadline", "wake > self.deadline"),
    ("retry cap", "self.charges >= self.cap", "self.charges > self.cap"),
    ("jitter redraw", "if self.wake.is_some()", "if false"),
]
with tempfile.TemporaryDirectory() as folder:
    path = pathlib.Path(folder)
    for name, old, new in changes:
        if source.count(old) != 1:
            raise ValueError(old)
        altered = path / "fault.rs"
        altered.write_text(source.replace(old, new))
        binary = path / "fault"
        subprocess.run(["rustc", "--edition=2021", "-Dwarnings", altered, "-o", binary], check=True)
        result = subprocess.run([binary], capture_output=True, timeout=30)
        if result.returncode != 101 or b"assertion" not in result.stderr:
            raise RuntimeError(name, result.stderr)
        print("Detected", name)
