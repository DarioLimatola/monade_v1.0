# Parliament shared blackboard
Coordinator is sole writer of this index. Specialists submit concise structured reports through the available agent messaging mechanism or separate task artifacts; coordinator integrates them. A Git file is persistent shared state, not a real-time message bus. Never assume isolated agents see uncommitted changes. Pass the current board snapshot and relevant evidence when dispatching tasks.
## Protocol
1. Read AGENTS.md, decision register, progress and relevant board entries before dispatch.
2. Assign unique task ID, WP, owner, dependencies, scope, exclusive write paths, budget and acceptance criteria. No duplicate assignments or overlapping writes unless explicitly coordinated.
3. Specialists return task ID, base commit, finding, evidence (file/function/line or test command and actual result), proposal, risks, unresolved questions and changed paths. Distinguish observed, inferred and proposed. Reference existing findings instead of repeating analysis.
4. Skeptic and QA challenge high-risk changes independently; coordinator records objections, resolutions and dissent. No fabricated consensus or test results. Actual subagents only when supported; otherwise label simulated perspectives.
5. Coordinator integrates patches sequentially, checks conflicts, runs acceptance tests, updates board and PROGRESS.md, and records architectural decisions in DECISIONS.md only with appropriate approval.
6. On budget exhaustion, checkpoint current state, unfinished tasks, exact next command and blockers. Resume from latest verified commit; do not redo completed work. Prefer small scoped tasks and concise evidence over full transcript replication. Do not fetch or merge remote changes blindly over local work.
## Task states
OPEN / ASSIGNED / BLOCKED / REVIEW / VERIFIED / REJECTED. VERIFIED requires actual acceptance evidence.
## Active tasks
| ID | WP | Owner | State | Dependencies | Write scope | Acceptance |
|---|---|---|---|---|---|---|
| BOOT-01 | WP0 | Coordinator | OPEN | none | baseline reports | record actual build/test results and reconcile any existing Codex work |
## Findings and objections
No specialist reports imported yet. Existing static review is in REVIEW.md; consult extended review if present.
## Handoff
Original source baseline ba24313ddf46cd1c0bd04e352d65a30c62d646d1. Existing Codex session status unknown; reconcile rather than restart. No implementation status inferred from this board.

## Council handoff — 2026-12-10
O1–O10 and neural directions N1–N8 approved; see COUNCIL_RESOLUTIONS.md and NEURAL_LEARNING_COUNCIL.md. Documentation updates are not completion of implementation tasks. BOOT-01 remains the first reconciliation checkpoint unless actual Codex work establishes otherwise. Coordinator must recover existing task branches/patches and test evidence, reconcile latest develop docs, then assign unique dependent tasks and exclusive write paths for WP0–WP9/checkpoints A–H. Keep nine specialist roles in AGENTS.md; record dissent, evidence and remaining blockers. No blind restart.

## Extended council handoff
X1–X8 ADG, B1–B9 Critica and P1–P12 recursive neural contracts approved. See XOR_DIFFERENTIAL_GEOMETRY.md, CRITICA.md, RECURSIVE_NEURAL_CONTRACTS.md and RESUME_HANDOFF.md. Coordinator reconciles actual prior work and resumes earliest unmet dependency; do not mark tasks VERIFIED from documentation. Register ADG-0 measurement and neural oracle/sidecar work only after checking existing task IDs and scopes. Maintain nine specialist roles and checkpoint after each accepted slice.
