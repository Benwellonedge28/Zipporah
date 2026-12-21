# Assignment ID boundary

**ZIP-ASSIGNMENTS-IDENTIFIER-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the pure decision boundary.

**Planned source:** `crates/assignments/src/identifier.rs`

## Type and decoding

`AssignmentId(Identifier)` has one private field. Import Identifier and IdKind from Foundation. Export `AssignmentId::new(id: Identifier) -> Result<Self, AssignmentError>`, `AssignmentId::parse(kind: IdKind, text: &str) -> Result<Self, AssignmentError>`, `identifier(self) -> Identifier` and `write(&self, out: &mut [u8; 36])`. The value is Copy, Eq and Hash. The wire adapter owns the surrounding field type or explicit kind tag. A canonical UUID string alone cannot distinguish a workspace from an assignment.

Reject any kind other than Assignment before parsing bytes. Delegate lexical and nil checks to Foundation and translate either failure to InvalidSpec. The typed constructor checks the already validated value's kind. Write lowercase hyphenated UUID bytes into the supplied array without a terminator. Never infer ownership from a UUID version, string prefix or namespace. A caller cannot retag an arbitrary external UUID as proof of membership. Look up the assignment only under the current workspace grant.

No allocation, ambient ID generator, clock or persistent side effect. The maximum lexical input accepted is 36 bytes. The assignment field in the [aggregate](persistence.md) fixes the kind. A generic transport must preserve the kind alongside the UUID.

## Acceptance

**ZIP-ASSIGNMENTS-IDENTIFIER-T01.** A workspace identifier cannot be decoded as assignment ID.

Run the `identifier` test in the [executable reference](../../../../contracts/acceptance/assignments/decisions.rs) through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The owner of failures is the [assignment error contract](error.md). The reference imports Foundation and mirrors only the error variants it exercises. No application dependency or service port is added.

Independent semantic review of the proposed signature, caller preconditions and negative fixtures remains open. [Assignment lifecycle](../../../../specifications/1200-assignments/assignments.md) and storage integration must be verified separately before production use.
