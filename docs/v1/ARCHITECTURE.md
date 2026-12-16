# Architecture contract

The baseline below describes the design. For the current implementation
boundary see the [checkpoint map](README.md). In particular, the
[context predictor](P9_REUSE.md) and [Academia](P9_ACADEMIA.md) use
separate private images in the evaluation example. Academia partitions
the six-input program family into three bounded networks. Only frozen
evidence informs query order. Candidate growth uses temporary graphs.
The [hidden-layout trial](P9_ROBUST.md) reuses the query kernel.
Its private library combines the original table with a permutation of
the input rows. The judge alone sees the requested layout. No experiment
writes the production mixer or mind store.

Baseline ba24313ddf46cd1c0bd04e352d65a30c62d646d1. Monade alone. One release, incremental implementation. Preserve existing compression, CLI, GUI, deterministic decoding and persistence or provide tested migration.
Six logical layers: kernel (bit/integer operations, storage), geometry (physical Morton octree, logical 8D, associative 512-bit), memory (five logical kinds), Logos (verified functions), neural controller (selection and learning), cognition/interface (goals, evaluation, output). These are interfaces, not mandatory crates. Start with internal modules; split only when dependency boundaries justify it.
Logical coordinate: 3 recursion bits + 5 function family bits + 8 independent 3-bit axes. Physical 1:8 topology is not a metric on logical axes. Use distinct types and explicit conversion. Prefix match, categorical Hamming, Manhattan and squared Euclidean are distinct; choose by task, not by assumption. Define overflow, boundary and recursion semantics explicitly; modular arithmetic is an experimental option, not universal. 512-bit VSA identities are distinct from semantic coordinates. XOR binding/unbinding, permutation and majority bundle need noise and cleanup tests.
Five-bit field is family, not unique function ID or opcode. Provisional families 0 identity,1 read,2 write,3 search,4 compare,5 bind,6 unbind,7 bundle,8 project,9 permute,10 transform,11 compose,12 abstract,13 classify,14 associate,15 predict,16 infer,17 deduce,18 induce,19 abduce,20 negate,21 verify,22 select,23 plan,24 evaluate,25 learn,26 mutate,27 consolidate,28 forget,29 communicate,30–31 reserved. Not an approved ABI; distinguish primitives from learned skills.
Cognitive cycle: input -> goal -> retrieve -> select -> execute -> evaluate -> retry/stop -> structured answer -> experience. Budget steps, memory, time and recursion; deterministic operation budgets for reproducibility. Unknown and partial answers are valid. Keep statistical mixer, cognitive controller and function discovery separate learning systems. No external LLM as answer engine. Experimental features gated; preserve stable codec. Decoder-visible gates must depend only on shared causal state.
Suggested modules: memory/{working,statistical,semantic,episodic,epistemic,governor}; neural/{controller,experience,plasticity}; logos/{verify,compose,registry,search}; cognition/{goal,cycle,evaluate,output}; lab/{oracle,bench,ablation}. Existing core remains authoritative until migration tested.

## Reconciliation with historical Ludus and new requirements
The provisional five-bit family map above is not authoritative: historical Ludus v2 specifies 3-bit opcode + 2-bit local mode, subject to constitutional and code audit. Do not implement conflicting mapping or migrate data without explicit decision. See COGNITIVE_ARCHITECTURE_ADDENDUM.md for world contexts/time, relational memory, four cognitive modes, internal 3D, grounding, structured training and Lean verification. Preserve historical source and existing implementation; no Tesseract dependency.
