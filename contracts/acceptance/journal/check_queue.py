"""Linux process-level checks. Pass the compiled queue example as argv[1]."""
import fcntl
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile


def call(command, *args, data=b"", error=None, failures=0):
    result = subprocess.run(
        [sys.argv[1], command, root, *args], input=data, capture_output=True, timeout=10,
        env=dict(os.environ, ZIP_QUEUE_FIXTURE_FAILURES=str(failures)),
    )
    if error:
        assert result.returncode and error in result.stderr, result
    else:
        assert result.returncode == 0, result
    return result.stdout.strip()


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp) / "empty"
    call("init")
    blank = root / "results"
    root = Path(tmp) / "main"
    call("init")
    call("init", error=b"fresh directory")
    call("submit", "0", error=b"expected")
    call("submit", "1", data=b"x" * 1025, error=b"exceeds")
    call("submit", "1", data=b"\xff", error=b"UTF-8")
    assert call("submit", "9", data=b"a b") == b"submitted 1"
    assert call("submit", "2", data=b"x") == b"submitted 2"
    assert call("submit", "9", data=b"a b") == b"replay 1"
    call("submit", "9", data=b"c", error=b"conflict")
    fd = os.open(root, os.O_DIRECTORY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        call("run", error=b"queue busy")
    finally:
        os.close(fd)
    assert call("status", "9") == b"pending"
    assert call("run") == b"completed 9 2"
    assert call("status", "9") == b"completed 2"
    # Model a committed launch with no terminal publication in disposable data.
    blank.replace(root / "results")
    assert call("status", "9") == b"recovery_required"
    assert call("run") == b"completed 2 1"
    assert call("run") == b"idle"
    assert call("status", "9") == b"recovery_required"
    assert call("status", "2") == b"completed 1"
    for n in range(10, 136):
        call("submit", str(n), data=b"x" * 1024)
    call("submit", "136", error=b"queue full")
    assert call("submit", "2", data=b"x") == b"replay 2"

    root = Path(tmp) / "retry"
    call("init")
    call("submit", "1", data=b"one two")
    assert call("run", failures=2) == b"retry 1 1\nretry 1 2\ncompleted 1 2"
    assert call("status", "1") == b"completed 2"
    call("submit", "2", data=b"never")
    assert call("run", failures=3) == b"retry 2 1\nretry 2 2\nfailed 2"
    assert call("status", "2") == b"failed"
    assert call("run") == b"idle"
    call("submit", "3", data=b"restart")
    with subprocess.Popen(
        [sys.argv[1], "run", root], stdout=subprocess.PIPE,
        env=dict(os.environ, ZIP_QUEUE_FIXTURE_FAILURES="1"),
    ) as worker:
        try:
            assert select.select([worker.stdout], [], [], 5)[0]
            assert worker.stdout.readline() == b"retry 3 1\n"
        finally:
            worker.kill()
            worker.wait(timeout=5)
    assert call("status", "3") in (b"retry_wait", b"retry_ready")
    runners = [
        subprocess.Popen([sys.argv[1], "run", root], stdout=subprocess.PIPE,
                         env=dict(os.environ, ZIP_QUEUE_FIXTURE_FAILURES="1"))
        for _ in range(2)
    ]
    outputs = [proc.communicate(timeout=10)[0].strip() for proc in runners]
    assert all(proc.returncode == 0 for proc in runners)
    assert sorted(outputs) == [b"completed 3 1", b"idle"], outputs
    assert call("status", "3") == b"completed 1"
    assert call("run") == b"idle"

    for point, code, state in [
        ("staged", 81, b"recovery_required"),
        ("committed", 82, b"completed 2"),
    ]:
        root = Path(tmp) / point
        call("init")
        call("submit", "42", data=b"atomic outcome")
        interrupted = subprocess.run(
            [sys.argv[1], "run", root], timeout=10, capture_output=True,
            env=dict(os.environ, ZIP_QUEUE_FIXTURE_FAILURES="0",
                     ZIP_QUEUE_FIXTURE_INTERRUPT=point),
        )
        assert interrupted.returncode == code, interrupted
        assert not interrupted.stdout
        assert call("status", "42") == state
        assert call("run") == b"idle"
        assert call("status", "42") == state
        call("submit", "43", data=b"next")
        assert call("run") == b"completed 43 1"
print("Queue process checks passed")
