# Qualified GDB adapter

**ZIP-DEBUGGING-ADAPTERS-GDB-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/gdb.rs`

## Boundary and inputs

Use the exact pinned enrolled executable and debugger edition, authorized target identity, ABI and approved capability set. Build adapter requests from typed operations in a bounded local synthetic application session. Keep arbitrary command text and unreviewed scripts outside the interface.

## Behavior and failure handling

Verify ownership before requesting launch or an expressly allowed attachment. Apply the composed Terminal limits and read-only diagnostic policy where applicable. Mismatched identity or unsupported required commands block. Termination remains under the original supervisor.

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-GDB-T01.** Submit an unknown target identity and an undeclared command in separate tests. Verify both deny before any attachment or debugger process begins.
