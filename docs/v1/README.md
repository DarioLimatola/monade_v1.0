# Monade 1.0 development guide

**WP5, checkpoint D.** The current P9 work is isolated in the
[active_eval example](../../crates/monade-core/examples/active_eval.rs).
This guide describes `main` (recovery work merged 2026-12-17). The Cargo package
is 0.9.11. Experiments and unreleased changelog entries have their own
history. The owner has not approved a 1.0 release.

## Get oriented

- [User guide and runnable commands](../../README.md)
- [Plan and dependencies](PLAN.md) and [checkpoint sequence](RESUME_HANDOFF.md)
- [Chronological results](PROGRESS.md) and [specialist assignments](BLACKBOARD.md)
- [Engineering conventions](../../CONTEXT.md) and [agent mandate](../../AGENTS.md)
- [Constitution](../design/constitution.md) and [wire format](../spec/bits-v1.md)

## Checkpoint map

| Checkpoint | Work packages | Evidence and remaining work |
| --- | --- | --- |
| A | WP0–2 | Codec, storage and benchmark checks exist. Whole-process memory control and larger corpus comparisons remain open. |
| B | WP3, WP6 | Geometry and evidence queries have finite checks. Long-term relational recall remains open. |
| C | WP4 | Typed programs and bounded composition have tests. Larger compositions and general Rust refinement remain open. |
| D | WP5 | The [robustness study](P9_ROBUST.md) tests hidden wiring and unreliable evidence. No controller has passed the integration gate. |
| E | WP5–7 | Integrate the four cognitive modes, communication and independent criticism. |
| F | WP3, WP6–7 | Extend world and time pilots to isolated procedural simulation. |
| G | WP7–8 | Evaluate perception and grounded dialogue with evidence and abstention. |
| H | WP1, WP9 | Integrate Academia, Genesis, dialogue, perception and scaling. Require independent evaluation and owner review. |

## P9 evidence in order

| Study | Question |
| --- | --- |
| [Archive](P9_ARCHIVE.md) | Can a verified subgraph sleep, wake and roll back safely? |
| [Relevance](P9_RELEVANCE.md) | Can queries distinguish programs within a finite family? |
| [Credit](P9_CREDIT.md) | Can past utility justify excluding candidates? |
| [Order](P9_ORDER.md) | Can search order reduce work while retaining every fit? |
| [Index](P9_INDEX.md) | When is a row index worth rebuilding? |
| [Reuse and learning curve](P9_REUSE.md) | Does an archive beat equal caching, and what improves with training? |
| [Academia](P9_ACADEMIA.md) | How do earlier observations affect questions, adaptation and the cost of new graphs? |
| [Robustness](P9_ROBUST.md) | Does transfer still save labels when the pairing and layout are hidden? |

Next proposed study **R-P9-BUDGET** compares selective source acquisition
with fixed budgets and cold search within checkpoint D.

## Contracts and controls

The [decision register](DECISIONS.md), [council resolutions](COUNCIL_RESOLUTIONS.md),
[neural council](NEURAL_LEARNING_COUNCIL.md), [differential geometry](XOR_DIFFERENTIAL_GEOMETRY.md),
[Critica](CRITICA.md) and [recursive contracts](RECURSIVE_NEURAL_CONTRACTS.md)
record approved directions. They do not establish measured ability.

- [Architecture](ARCHITECTURE.md), [cognitive extensions](COGNITIVE_ARCHITECTURE_ADDENDUM.md),
  [historical Ludus text](LUDUS_SPEC_V2_ORIGINAL.txt) and [research questions](RESEARCH_FRONTIERS.md)
- [Neural engine](NEURAL_ENGINE.md), [Logos](LOGOS_V2.md), [cognitive memory](COGNITIVE_MEMORY.md),
  [relational memory](RELATIONAL_MEMORY.md) and [perception](PERCEPTION.md)
- [Test suite](TEST_SUITE.md), [scaling](SCALING_EXPERIMENT.md),
  [formal verification](FORMAL_VERIFICATION.md) and [Lean commands](../../formal/README.md)
- [Historical review](REVIEW.md) and [full review](CODE_REVIEW_FULL.md).
  Recheck findings against the current commit before acting on them.
