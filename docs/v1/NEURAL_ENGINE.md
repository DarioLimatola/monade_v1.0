# Neural engine experimental specification

## WP5 evidence

In the [hidden-layout follow-up](P9_ROBUST.md) seven cumulative rounds
under static noise recovered 23 of 24 source identities versus 16 in
one round. Repeating incomplete rows left 13 of 24 identities resolved.
Source observations are costly. No production learning law was selected.

The [Academia pilot](P9_ACADEMIA.md) learns a set of candidate rules
per supplied skill. Each observed row contributes at most one majority
vote to the fit. Recent evidence adapts faster than cumulative counts
after an abrupt reversal here. A wrong singleton can still predict every
held output correctly. Separate slots limit interference by design.
Composition uses the resulting masks to order questions. Growth proposals
remain ineligible because syntax sharing costs as little or less.

The [cache control and longitudinal pilot](P9_REUSE.md) measure distinct
effects. The former tests repeated graph construction. The latter updates
integer frequency counts for observed contexts and tests a frozen guess.
It neither trains Tensor8 gates nor selects an RRL controller. See
[the experiment index](README.md) for prior negative routing controls.

## Design constraints

Do not replace existing mixer: it learns local prediction weights (Q16/Q8); bulk learning currently bypasses mixer adaptation. Audit latest code. Controller learns which operation to execute, not next-token probability. Compare A deterministic selector, B integer local-learning network, C binary recurrent network, D plastic growth/pruning variant. Same state/action interface, seeds, training examples, operation and memory budgets. No mandated neuron count or claim that binary is faster.
State: goal encoding, retrieved evidence/features, current working state, uncertainty, remaining budget, prior action/outcome. Action: function ID or retrieval/verification/stop, typed validity mask. Record episode with state, action, result, cost, evidence, verification and delayed outcome. No target information in inference features. Fixed-point arithmetic with explicit scales, saturation and overflow tests. Candidate local update: signed reward-modulated eligibility trace, e <- decay(e)+pre*post, w <- saturate(w+eta*delta*e), integer rescaling specified by implementation. This is a proposed baseline, not an approved learning law. Compare against random, frozen, greedy and replay controls. Delayed reward/credit assignment must be tested separately.
Reward proposal R = wa*A + wi*I - wc*C - we*E; correctness from verifier, information gain from causal observations, cost measured, errors penalized. Generalization G measured on independent held-out tasks, not fed back from final test. Tune on validation only. Report accuracy/cost Pareto frontier, calibration, forgetting, transfer, learning curves.
Selective learning: fast observation, adaptive updates on surprise/novelty/uncertainty/relevance, deep search/replay under budget. Compare equal-compute random gating and always-update. Keep replay provenance and bounded capacity. Dynamic plane activation must preserve codec causality. Plasticity: propose growth only after sustained validation stagnation, prune by measured marginal utility; rollback if independent validation worsens. Persist weights, topology, RNG, counters and replay metadata; test resume equivalence.
Acceptance: learned selector beats deterministic/random controls on unseen tasks at matched budget before calling it superior; otherwise retain experimental status. No hand-coded target-specific answer paths.

## Approved functional responsibilities
O4 approves predictive, associative and cognitive learning responsibilities, structural plasticity and recursive Logos interaction; not necessarily separate physical networks. O6 includes communication and information exchange alongside curiosity, coherence, economy, generalization, verification and competence. Model asking, answering, explaining, correction and authorized sharing as bounded actions; reward useful verified information, not word count or agreement. Exact learning law remains open. See COUNCIL_RESOLUTIONS.md.

## Neural council authorization
Implement the approved experimental directions N1–N8 in NEURAL_LEARNING_COUNCIL.md within WP5 and related WP3/4/6/7/8/9 interfaces. RRL is the integration hypothesis, not a required winner. Compare deterministic, local integer, eligibility, counterfactual, structural growth and fixed-point surrogate-backprop controls; promote only validated mechanisms. Three learning timescales, seven instinct components, predictive/associative/cognitive responsibilities, and recursive Logos interaction are approved directions. Exact numerical formats and learning rules remain experimental.

## Recursive contracts
P1–P12 approved; see RECURSIVE_NEURAL_CONTRACTS.md. Build from existing Atom/Tensor8 and Score semantics, preserving mixer and codec. Optional adaptive sidecar, discrete gate and connection proposals, typed sparse compositions and explicit recurrence; compare logic-only, threshold and hybrid at matched budgets. Do not equate signed weights with lifecycle scores or discard required latent state. Implement small verified slices in sequence, then integrate ADG and Critica.
