# Monade Scaling Experiment

## Current pilots and remaining corpus work

[Robustness](P9_ROBUST.md) measures 144 paired target trials across
eight seeds. Count source acquisition once per seed when both layouts
share it. Charge the full source cost when reporting one layout alone.
Neither repeated targets nor different policies are independent tasks.

[Academia](P9_ACADEMIA.md) runs four independent schedules of one million
single-label episodes with twelve saved stages. It revisits four input
rows per skill in six encodings. Its per-seed result at 10,000 episodes
matches its terminal target query count. Report source and target labels
separately. The curriculum supplies the feature mapping and slot pairs.
Repeated presentations do not increase the number of independent tasks.

The [P9 learning curve](P9_REUSE.md) measures 0 to 1,000,000 synthetic
episodes with six saved stages. The unit is a verified four-role training
table. There are only 18 distinct training tables and 256 contexts.
This pilot does not measure text compression, independent natural-language
tasks or the multi-gigabyte corpus schedule below.

## Proposed text scaling protocol

Research proposal, not an approved change to WP0–WP9.
Reported latest runs (author report, logs not independently verified): Monade 1.600 BPC, PPMd 1.650 BPC, assuming milli-BPC; relative advantage 3.03%. Corpus, configuration, training size and commit must be recovered before comparison with historical runs.
Train incrementally at cumulative 10, 50, 100, 250, 500 MB, 1, 2, 5, 10 GB. Fixed independent deduplicated validation, frozen and prequential modes separately, cold-pure and cold-structural controls. Record corpus hashes, seed, commit, configuration, actual bytes, wall/CPU time, peak RSS, checkpoint size, BPC, exact codec roundtrip, concepts, functions, semantic and compositional tests. Compare equal memory/compute budgets and ablate mixer, Logos, concepts and consolidation. Distinguish bulk statistical training from full adaptive learning. Fit curves only after measurement; saturation and improvement are both possible. Historical 0.7 MB/s is not a scaling guarantee. Sub-1 BPC is an aspirational matched-corpus prediction target, not proof of LLM capabilities.
## Emerging relational memory hypothesis
Author's idea: the mind should retain relationships between data rather than primarily retaining data themselves. Preserve as a research discussion, not a finalized architectural decision. Investigate identities, typed directed relations, contextual/temporal evidence, functional rules and exceptions as complementary representations; irreducible observations and provenance must remain available when exact reconstruction or verification requires them. Compare raw episodic storage, statistical association, relational storage and learned functional consolidation under equal budgets. Measure reconstruction, novel inference, transfer, forgetting, memory cost and prediction. Do not equate lossless compression with semantic understanding. Link to RESEARCH_FRONTIERS.md RF05–RF07, Genesis and Logos Dialogue. No implementation mandate.
