# REST API v1

This page defines the target workflow and the checks required before release.

## Prerequisites and behavior

Default server bind is loopback. Require authenticated session for all workspace-scoped actions; health exposes only version readiness and capabilities exposes context-appropriate feature flags. Remote access requires explicit HTTPS and audience-bound credentials.

## Procedure

Use JSON UTF-8 and route prefix /api/v1. Mutation requests carry Idempotency-Key and expected_revision when changing a durable record. A 202 operation returns operation_id and a status URI. A duplicate key with a different body returns 409. Errors have code, message, request_id, retryable and optional safe details.

## Verification and recovery

Return 400 invalid input, 401 invalid session, 403 deny, 404 absent or concealed resource, 409 stale revision, 413 body limit, 429 bounded admission and 503 unavailable side effect. Use SSE sequence IDs for progress; an expired cursor returns 410 and a snapshot URI. Resolve `api.max_request_bytes` and `api.max_principal_concurrency` from validated configuration and tighten using operation-specific policy and availability.

[Architecture](../../ARCHITECTURE.md) · [Requirements](../../REQUIREMENTS.md)

## Route ownership and methods

Paths are relative to `/api/v1`. Collection reads use `limit` and opaque `cursor`. Resolve `api.default_page_items` and `api.max_page_items` at request admission; reject out-of-range requests before fetching or allocating results. Mutations reference the repository or assignment by immutable ID. Routes for unreleased subsystems return a structured `unsupported_capability` response.

| Path | Method and contract |
| --- | --- |
| /health, /capabilities | GET readiness or version, feature and limit negotiation |
| /sessions | POST authenticate/pair; DELETE revoke the current session |
| /users, /workspaces | GET authorized identities and workspaces; POST workspace creation with owner scope |
| /repositories | GET scoped list; POST register repo identity and location |
| /repositories/{id} | GET metadata and latest pinned revision |
| /repositories/{id}/inspect, /instructions, /pull-requests | GET pinned snapshot summary, applicable instructions or scoped PR state |
| /assignments | GET owner-visible list; POST `{repository_id, base_revision, requirements, scope, budget}` |
| /assignments/{id} | GET state, state revision, latest checkpoint and outstanding effects |
| /assignments/{id}/plan | POST normalized plan and output digest |
| /assignments/{id}/run, /pause, /resume, /cancel | POST revision-checked lifecycle command |
| /assignments/{id}/progress | GET SSE with `Last-Event-ID` and subject authorization |
| /assignments/{id}/evidence | GET filtered evidence and scoped artifact references |
| /agents, /models, /workflows | GET registered capability set; POST scoped definition or model registration |
| /inference | POST authorized generation or embedding request; SSE for streamed generation when negotiated |
| /memory, /knowledge, /search | GET scoped results; POST explicit query when filters exceed query-string budget |
| /artifacts, /approvals, /permissions | GET scoped artifacts and policy decisions; POST approved decision/grant operation on the respective collection |
| /resources, /audit, /plugins, /mesh | GET authorized operational state; POST explicit versioned plugin or mesh mutation when enabled |
| /events | GET SSE with topic scope and resume cursor |

A status response returns `{id, state, state_revision, checkpoint, outstanding_effects, updated_at}`. A progress event supplies `{stream_id, sequence, kind, occurred_at, payload}` with no credentials or prompt text. On a revision conflict return the current revision and require the client to re-read and replan. Approval submission binds request ID and immutable effect digest. Authorization happens again inside the effect boundary.

## Recovery after a lost acknowledgement

This proposed v1 extension requires the negotiated capability `operation_lookup_v1`. A peer without the capability leaves an uncertain submission unresolved. Never switch providers or invent a new key.

| Path | Method | Request and result |
| --- | --- | --- |
| /operations/{id} | GET | Authorize the operation in the selected workspace. Return its current state and authorized receipt reference, if settled. This is the status URI returned on acceptance. |
| /operations/lookup | POST | Read-only query using the original Idempotency-Key header and a JSON body with workspace_id, operation, target_id and request_digest. No dispatch or new operation record. |

Use an authenticated session to derive the principal. Never accept a principal supplied by the request body. The operation is the original negotiated method and route template. The target is the immutable resource ID or null for collection creation. The digest is the tagged SHA-256 of the exact original request body bytes, including any expected revision. Preserve those bytes across a retry. Reject unknown fields, invalid encodings and oversized bodies before lookup. Do not log keys or bodies.

Bind the original key to principal and workspace under the operation journal fence. Check live authority before revealing a record. Compare operation, target and digest to the stored binding. A changed binding returns 409 without disclosing the prior request. A match returns 200 with `{state, operation_id, status_uri, receipt_id}`. Use opaque string IDs, a same-origin relative status URI and null for an unavailable field. Pending carries the original operation ID. Settled carries a receipt ID for the terminal result, including failure. Unknown covers ambiguous side effects, gaps in retention and rewound history. Absent requires durable proof the original operation cannot still be accepted, including fencing any in-flight submission. An empty query alone never proves absence.

Use lowercase states `pending`, `settled`, `unknown` and `absent`. Only an independently proven unsent command may be retried automatically with the same identity under the [SDK retry rule](../../crates/sdk/specifications/modules/assignments.md). Reconcile uncertain submissions before any further action. A revoked caller receives denial or concealment even on a matching replay. An unavailable lookup leaves the original outcome unknown. Assignment verification stays local to the typed gateway until a remote capability and route are specified.

Test a lost 202, two matching queries, a changed digest, a revoked session and a restored journal missing the original receipt. Require one original dispatch, stable operation identity, conflict, denial and unknown respectively. Exclude secret fields and provider diagnostics from client output.

The authorized receipt binds the original nonnil command UUID, operation ID, target, request digest, actor, workspace and any effect ID. A replay may have a fresh request correlation ID while retaining the original command and effect. Reject a malformed command UUID without converting numeric identifiers. Derive public messages from a reviewed code table and discard raw upstream text. Keep user-supplied data out of error summaries.
