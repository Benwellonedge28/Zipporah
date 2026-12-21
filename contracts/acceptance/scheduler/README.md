# Dispatch and cancellation rehearsal

From this directory run `sh check.sh` with rustc, rustfmt and GNU timeout. Run `python3 faults.py` to compile eight temporary altered copies and require assertion failures. No external crates are used.

Based on 809e541, races.rs manually encodes selected conditions from dispatch-fixtures.json (001, 003, 004, 006 and the denial part of 009), crates/scheduler/specifications/modules/retry.md and crates/runtime/specifications/modules/{supervisor,isolation}.md.

Each build runs 128 two-thread races in each of four categories. A barrier aligns contenders and a mutex serializes the modeled state transitions. Scheduling is uncontrolled. Directed output and stop tests guarantee both orderings. Duplicate retry requests share one jitter draw and wake at tick 38. Separately, four child processes wait on stdin for permission to print a marker. Only the authorized, prepared and uncancelled case should print it.

The fixture assumes one job, a trusted caller, a synthetic adapter and in-memory state. It models missing teardown evidence. The pipe checks launch gating only. Native containment, actual locator loss, persistent retry after a crash, cross-process claim coordination and full scheduler policy remain outside this test.
