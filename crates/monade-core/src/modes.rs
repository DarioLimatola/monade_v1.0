//! Single-goal experimental Studium → Ludus → Somnium → Reflectio session.
//! A local caller supplies byte-transform observations, independent admission evidence
//! and later outcome reports. A repeatable source ID means common provenance; independence
//! of distinct source IDs is a caller assumption. Sealed evaluation belongs outside this API.
//! Scheduling, the identity control and verification rules are supplied. Only the transform
//! is selected from examples. This session cannot modify a compression mind.

use crate::functions::{disagreements, Example, FunctionId, Library, Value, BYTE_CHOICES};

/// Policy for one additional training observation before proposing a function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestionPolicy {
    /// Blind control, use the first offered input regardless of predictions.
    First,
    /// Seek the largest number of disagreeing pairs, keeping the first tie.
    Disagreement,
}

/// One observed transformation and the external source that supplied it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Observation {
    /// Origin identity, shared by copies of evidence from the same origin.
    pub source: u64,
    /// Input byte.
    pub input: u8,
    /// Reported output byte.
    pub target: u8,
}

/// Which operation the deterministic session can perform next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Receive fit observations.
    Studium,
    /// Explore and validate in a hypothetical registry.
    Ludus,
    /// Judge the proposal against new evidence.
    Somnium,
    /// Communicate and check delayed reports.
    Reflectio,
}

/// Evidence-bearing events in chronological order. Indices are local experience IDs.
#[derive(Clone, Debug)]
pub enum Event {
    /// Observations share this session's goal. Both agreements and failures are retained.
    Observed(Phase, Observation),
    /// A request for one fresh observation. The pool contains training inputs only.
    Question {
        /// Selection policy fixed before receiving the answer.
        policy: QuestionPolicy,
        /// Offered inputs and counts of disagreeing pairs of fitting programs.
        pool: Vec<(u8, u32)>,
        /// The only input authorized for the subsequent teaching step.
        selected: u8,
    },
    /// A candidate passed or failed the discovery and independent validation split.
    Proposed(Option<FunctionId>),
    /// Admission comparison with a supplied identity control on the same inputs.
    Judged {
        /// Exact hits by the proposal.
        hits: usize,
        /// Exact hits by the control.
        control_hits: usize,
        /// Number of judge observations.
        total: usize,
        /// Whether the proposal became the active function.
        accepted: bool,
    },
    /// A bounded local response awaiting an external outcome.
    Answered {
        /// Input to the byte transform.
        input: u8,
        /// Recipient’s recorded unaided answer when a paired assessment was requested.
        unaided: Option<u8>,
        /// Selected function and result, or an abstention.
        answer: Option<(FunctionId, u8)>,
        /// Reference to the admission comparison.
        judge: Option<usize>,
    },
    /// A later independent outcome linked to a particular response.
    Outcome {
        /// Index of the response.
        response: usize,
        /// Evidence as supplied, including counterevidence.
        observation: Observation,
        /// Exact match, or unavailable for abstentions.
        correct: Option<bool>,
        /// Recipient’s answer after receiving the response, if measured.
        recipient: Option<u8>,
    },
    /// The pre-consolidation empty registry was restored after counterevidence.
    RolledBack(FunctionId),
}

/// Counters used by Reflectio. Each proxy is reported separately and is specific to this task.
#[derive(Default, Debug)]
pub struct Signals {
    /// Number of distinct inputs for which Studium collected evidence (curiosity).
    pub new_inputs: usize,
    /// Number of later reports contradicting an issued prediction (coherence).
    pub contradictions: usize,
    /// Reserved evaluation fuel across session actions (economy; an upper bound).
    pub reserved_fuel: usize,
    /// Exact hits on unseen admission inputs (generalization).
    pub held_hits: usize,
    /// Size of the independent admission sample (verification).
    pub verified_inputs: usize,
    /// Number of delayed, checkable responses.
    pub attempted: usize,
    /// Correct predictions with a later independent outcome (competence).
    pub correct: usize,
    /// Paired recipient assessments with a recorded answer before and after the response.
    pub recipient_pairs: usize,
    /// Incorrect unaided answer followed by a correct recipient answer after a correct response.
    pub recipient_improved: usize,
    /// Correct unaided answer followed by an incorrect recipient answer.
    pub recipient_regressed: usize,
    /// Local requests answered with insufficient evidence.
    pub abstentions: usize,
}

/// Bounded local controller. One consolidation attempt per session prevents repeated admission
/// probes from becoming a tuning loop. An explicit rollback returns to the empty initial policy.
pub struct Session {
    phase: Phase,
    seen: [bool; 256],
    sources: Vec<u64>,
    train: Vec<Example>,
    awaiting: Option<u8>,
    registry: Library,
    pending: Option<(FunctionId, Library)>,
    active: Option<FunctionId>,
    judge: Option<usize>,
    fuel: usize,
    pending_feedback: usize,
    events: Vec<Event>,
    signals: Signals,
}

impl Session {
    /// Create a single-goal session with a common operation ceiling.
    pub fn new(fuel: usize) -> Self {
        Self {
            phase: Phase::Studium,
            seen: [false; 256],
            sources: Vec::new(),
            train: Vec::new(),
            awaiting: None,
            registry: Library::default(),
            pending: None,
            active: None,
            judge: None,
            fuel,
            pending_feedback: 0,
            events: Vec::new(),
            signals: Signals::default(),
        }
    }

    /// Current mode.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    /// Working-memory trace and exact observations.
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    /// Independently measurable instinct proxies.
    pub fn signals(&self) -> &Signals {
        &self.signals
    }

    fn reserve(&mut self, cost: usize, events: usize) -> Result<(), &'static str> {
        if self.events.len() + 2 * self.pending_feedback + events > 256 {
            return Err("session event limit");
        }
        self.fuel = self
            .fuel
            .checked_sub(cost)
            .ok_or("session fuel exhausted")?;
        self.signals.reserved_fuel += cost;
        Ok(())
    }

    fn check_split(&self, p: Phase, examples: &[Observation]) -> Result<(), &'static str> {
        if self.phase != p || !(4..=32).contains(&examples.len()) {
            return Err("phase or split size");
        }
        let mut seen = self.seen;
        for e in examples {
            if self.sources.contains(&e.source) {
                return Err("shared provenance across splits");
            }
            if std::mem::replace(&mut seen[usize::from(e.input)], true) {
                return Err("repeated input");
            }
        }
        Ok(())
    }

    fn record_split(&mut self, examples: &[Observation]) {
        for e in examples {
            self.seen[usize::from(e.input)] = true;
            if !self.sources.contains(&e.source) {
                self.sources.push(e.source);
            }
            self.events.push(Event::Observed(self.phase, *e));
        }
    }

    /// Receive a bounded fitting split.
    pub fn study(&mut self, observations: &[Observation]) -> Result<(), &'static str> {
        self.check_split(Phase::Studium, observations)?;
        self.reserve(observations.len(), observations.len())?;
        self.record_split(observations);
        self.train = examples(observations);
        self.signals.new_inputs = self.train.len();
        self.phase = Phase::Ludus;
        Ok(())
    }

    /// Optional one-shot acquisition. The caller offers only fresh training
    /// inputs, with no labels. Even unchosen inputs are excluded from later
    /// splits. Both policies perform the same search under the same ceiling.
    pub fn question(&mut self, pool: &[u8], policy: QuestionPolicy) -> Result<u8, &'static str> {
        if self.phase != Phase::Ludus
            || self.awaiting.is_some()
            || self.train.len() >= 32
            || !(1..=32).contains(&pool.len())
            || self
                .events
                .iter()
                .any(|e| matches!(e, Event::Question { .. }))
        {
            return Err("question outside acquisition window");
        }
        let mut seen = self.seen;
        for &input in pool {
            if std::mem::replace(&mut seen[usize::from(input)], true) {
                return Err("repeated question input");
            }
        }
        self.reserve(BYTE_CHOICES * (self.train.len() + pool.len()) + 1, 2)?;
        let scores = disagreements(&self.train, pool);
        let mut best = 0;
        for i in 1..scores.len() {
            if scores[i] > scores[best] {
                best = i;
            }
        }
        let selected = pool[if policy == QuestionPolicy::First {
            0
        } else {
            best
        }];
        self.seen = seen;
        self.awaiting = Some(selected);
        self.events.push(Event::Question {
            policy,
            pool: pool.iter().copied().zip(scores).collect(),
            selected,
        });
        Ok(selected)
    }

    /// Supply an external observation for the selected input before validation.
    /// The question's reservation already covers recording this observation.
    pub fn teach(&mut self, e: Observation) -> Result<(), &'static str> {
        if self.awaiting != Some(e.input) || self.sources.contains(&e.source) {
            return Err("unexpected answer or reused origin");
        }
        self.record_split(&[e]);
        self.train.push(Example {
            input: e.input,
            target: e.target,
        });
        self.signals.new_inputs += 1;
        self.awaiting = None;
        Ok(())
    }

    /// Discover a primitive in a private registry and validate on a disjoint split.
    pub fn explore(&mut self, validation: &[Observation]) -> Result<(), &'static str> {
        if self.awaiting.is_some() {
            return Err("missing answer to training question");
        }
        self.check_split(Phase::Ludus, validation)?;
        // Current Library::discover enumerates at most 521 primitives (1 + 8 + 256 + 256).
        self.reserve(
            BYTE_CHOICES * self.train.len() + validation.len(),
            validation.len() + 1,
        )?;
        let mut fork = self.registry.clone();
        let id = fork.discover(&self.train, &examples(validation), self.sources[0])?;
        self.record_split(validation);
        self.events.push(Event::Proposed(id));
        self.pending = id.map(|id| (id, fork));
        self.phase = if id.is_some() {
            Phase::Somnium
        } else {
            Phase::Reflectio
        };
        Ok(())
    }

    /// Compare the candidate and identity on identical new observations. Promote only a perfect
    /// improvement over the control. The caller must obtain this split independently.
    pub fn consolidate(&mut self, judge: &[Observation]) -> Result<bool, &'static str> {
        self.check_split(Phase::Somnium, judge)?;
        self.reserve(judge.len() * 2, judge.len() + 1)?;
        let (id, lib) = self.pending.take().ok_or("missing proposal")?;
        let mut hits = 0;
        for e in judge {
            hits += usize::from(lib.apply(id, Value::Byte(e.input))? == Value::Byte(e.target));
        }
        let control_hits = judge.iter().filter(|e| e.input == e.target).count();
        let accepted = hits == judge.len() && hits > control_hits;
        self.record_split(judge);
        self.judge = Some(self.events.len());
        self.events.push(Event::Judged {
            hits,
            control_hits,
            total: judge.len(),
            accepted,
        });
        self.signals.held_hits = hits;
        self.signals.verified_inputs = judge.len();
        if accepted {
            self.registry = lib;
            self.active = Some(id);
        }
        self.phase = Phase::Reflectio;
        Ok(accepted)
    }

    /// Reply to one local request with an inferred result or abstention, linked to judge evidence.
    pub fn respond(&mut self, input: u8) -> Result<(usize, Option<u8>), &'static str> {
        self.respond_with_baseline(input, None)
    }

    /// Issue one extrapolation on a fresh input. An optional unaided recipient answer is
    /// committed before the model replies, enabling a paired communication measurement.
    pub fn respond_with_baseline(
        &mut self,
        input: u8,
        unaided: Option<u8>,
    ) -> Result<(usize, Option<u8>), &'static str> {
        if self.phase != Phase::Reflectio {
            return Err("not in Reflectio");
        }
        if self.seen[usize::from(input)] {
            return Err("response input already used");
        }
        // Reserve feedback and rollback before issuing a response. These resources
        // remain available even if further communication consumes the rest of the budget.
        self.reserve(2, 3)?;
        self.pending_feedback += 1;
        self.seen[usize::from(input)] = true;
        let answer = if let Some(id) = self.active {
            let Value::Byte(output) = self.registry.apply(id, Value::Byte(input))? else {
                return Err("expected byte output");
            };
            Some((id, output))
        } else {
            self.signals.abstentions += 1;
            None
        };
        let response = self.events.len();
        self.events.push(Event::Answered {
            input,
            unaided,
            answer,
            judge: self.judge,
        });
        Ok((response, answer.map(|(_, v)| v)))
    }

    /// Verify a past response once, rejecting source reuse, repeated inputs and self-evidence.
    /// A contradicted function becomes dormant. Its original evidence stays in the trace.
    pub fn feedback(&mut self, response: usize, e: Observation) -> Result<(), &'static str> {
        self.feedback_with_recipient(response, e, None)
    }

    /// Record a delayed outcome and an optional recipient answer, checked against the
    /// independent observation. Paired changes are descriptive, not a causal effect.
    pub fn feedback_with_recipient(
        &mut self,
        response: usize,
        e: Observation,
        recipient: Option<u8>,
    ) -> Result<(), &'static str> {
        let Some(Event::Answered {
            input,
            answer,
            unaided,
            ..
        }) = self.events.get(response)
        else {
            return Err("unknown response");
        };
        if *input != e.input
            || self.sources.contains(&e.source)
            || self
                .events
                .iter()
                .any(|t| matches!(t, Event::Outcome{response:r,..} if *r==response))
        {
            return Err("outcome overlaps evidence or input mismatch");
        }
        let answer = *answer;
        let correct = answer.map(|(_, v)| v == e.target);
        let rollback = answer.filter(|(id, v)| Some(*id) == self.active && *v != e.target);
        if let (Some(before), Some(after)) = (*unaided, recipient) {
            self.signals.recipient_pairs += 1;
            self.signals.recipient_improved +=
                usize::from(correct == Some(true) && before != e.target && after == e.target);
            self.signals.recipient_regressed +=
                usize::from(before == e.target && after != e.target);
        }
        self.sources.push(e.source);
        self.pending_feedback -= 1;
        self.events.push(Event::Outcome {
            response,
            observation: e,
            correct,
            recipient,
        });
        if let Some(ok) = correct {
            self.signals.attempted += 1;
            if ok {
                self.signals.correct += 1;
            } else {
                self.signals.contradictions += 1;
            }
        }
        if let Some((id, _)) = rollback {
            self.active = None;
            self.registry = Library::default();
            self.events.push(Event::RolledBack(id));
        }
        Ok(())
    }
}

fn examples(observations: &[Observation]) -> Vec<Example> {
    observations
        .iter()
        .map(|e| Example {
            input: e.input,
            target: e.target,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(source: u64, start: u8) -> Vec<Observation> {
        (start..start + 8)
            .map(|input| Observation {
                source,
                input,
                target: input ^ 177,
            })
            .collect()
    }
    #[test]
    fn independent_confirmation_and_counterexample_roll_back() {
        let mut s = Session::new(10000);
        s.study(&sample(1, 0)).unwrap();
        s.explore(&sample(2, 8)).unwrap();
        assert!(s.consolidate(&sample(3, 16)).unwrap());
        let (r, p) = s.respond(99).unwrap();
        assert_eq!(p, Some(99 ^ 177));
        let confirm = Observation {
            source: 4,
            input: 99,
            target: 99 ^ 177,
        };
        s.feedback(r, confirm).unwrap();
        assert!(s.feedback(r, confirm).is_err());
        let (r, _) = s.respond(100).unwrap();
        s.feedback(
            r,
            Observation {
                source: 5,
                input: 100,
                target: 0,
            },
        )
        .unwrap();
        assert_eq!(s.respond(101).unwrap().1, None);
        assert_eq!(s.signals().correct, 1);
        assert_eq!(s.signals().contradictions, 1);
        assert!(s.events().iter().any(|e| matches!(e, Event::RolledBack(_))));
    }
    #[test]
    fn reject_shared_origin_budget_and_disconfirmed_candidate() {
        let mut s = Session::new(8);
        s.study(&sample(1, 0)).unwrap();
        assert!(s.explore(&sample(1, 8)).is_err());
        assert!(s.explore(&sample(2, 8)).is_err());
        assert_eq!(s.phase(), Phase::Ludus);
        assert_eq!(s.events().len(), 8);
        let mut s = Session::new(10000);
        s.study(&sample(1, 0)).unwrap();
        s.explore(&sample(2, 8)).unwrap();
        let mut judge = sample(3, 16);
        judge[1].target ^= 1;
        assert!(!s.consolidate(&judge).unwrap());
        assert_eq!(s.respond(99).unwrap().1, None);
    }
    fn trained(fuel: usize) -> Session {
        let mut s = Session::new(fuel);
        s.study(&sample(1, 0)).unwrap();
        s.explore(&sample(2, 8)).unwrap();
        assert!(s.consolidate(&sample(3, 16)).unwrap());
        s
    }

    #[test]
    fn provenance_and_paired_recipient_outcomes_are_distinct_from_accuracy() {
        let mut s = trained(10_000);
        for (i, before, after) in [(0, 0, 9), (1, 9, 10), (2, 11, 11)] {
            let input = (9 + i) ^ 177;
            let (r, p) = s.respond_with_baseline(input, Some(before)).unwrap();
            assert_eq!(p, Some(9 + i));
            let e = Observation {
                source: 4 + u64::from(i),
                input,
                target: 9 + i,
            };
            if i > 0 {
                assert!(s.feedback(r, Observation { source: 4, ..e }).is_err());
            }
            s.feedback_with_recipient(r, e, Some(after)).unwrap();
        }
        assert_eq!(
            (
                s.signals().correct,
                s.signals().recipient_pairs,
                s.signals().recipient_improved
            ),
            (3, 3, 2)
        );
    }

    #[test]
    fn final_fuel_and_event_reservations_cover_rollback() {
        for initial in [8 + 521 * 8 + 8 + 2 * 8 + 2, 50_000] {
            let mut s = trained(initial);
            let mut pending = Vec::new();
            for x in 24..=255 {
                match s.respond(x) {
                    Ok((r, _)) => pending.push((r, x)),
                    Err(_) => break,
                }
            }
            assert!(!pending.is_empty());
            for (r, input) in pending {
                s.feedback(
                    r,
                    Observation {
                        source: 1000 + u64::from(input),
                        input,
                        target: (input ^ 177) ^ 1,
                    },
                )
                .unwrap();
            }
            assert_eq!(
                s.events()
                    .iter()
                    .filter(|e| matches!(e, Event::RolledBack(_)))
                    .count(),
                1
            );
            assert!(s.events().len() <= 256);
            assert!(s.signals().reserved_fuel <= initial);
        }
    }

    #[test]
    fn one_training_question_cannot_probe_the_judge_or_reuse_an_origin() {
        let mut s = Session::new(30000);
        let mut train = sample(1, 0);
        for e in &mut train {
            e.target = e.input + 32;
        }
        s.study(&train).unwrap();
        assert!(s.question(&[0, 32], QuestionPolicy::First).is_err());
        assert!(s.question(&[32, 32], QuestionPolicy::First).is_err());
        let x = s
            .question(&[8, 32, 33], QuestionPolicy::Disagreement)
            .unwrap();
        assert_eq!(x, 32);
        assert!(s.explore(&sample(2, 16)).is_err());
        let e = Observation {
            source: 4,
            input: x,
            target: x + 32,
        };
        assert!(s.teach(Observation { source: 1, ..e }).is_err());
        assert!(s.teach(Observation { input: 33, ..e }).is_err());
        s.teach(e).unwrap();
        assert!(s.teach(e).is_err());
        assert!(s.question(&[99], QuestionPolicy::First).is_err());
        assert_eq!(s.explore(&sample(2, 8)), Err("repeated input"));
        assert_eq!(
            s.explore(&sample(4, 16)),
            Err("shared provenance across splits")
        );
        assert_eq!(s.signals().new_inputs, 9);
        let mut low = Session::new(8);
        low.study(&train).unwrap();
        assert_eq!(
            low.question(&[32], QuestionPolicy::Disagreement),
            Err("session fuel exhausted")
        );
        assert_eq!(low.events().len(), train.len());
    }

    #[test]
    fn discovery_abstains_on_identity_tie_or_new_counterexample() {
        let data = |source, start, flip| {
            (start..start + 8)
                .map(|input: u8| Observation {
                    source,
                    input,
                    target: if flip { input.wrapping_add(32) } else { input },
                })
                .collect::<Vec<_>>()
        };
        for flip in [false, true] {
            let mut s = Session::new(10_000);
            s.study(&data(1, 0, flip)).unwrap();
            assert_eq!(
                s.explore(&data(1, 8, flip)),
                Err("shared provenance across splits")
            );
            s.explore(&data(2, 8, flip)).unwrap();
            assert!(!s.consolidate(&data(3, 32, flip)).unwrap());
            assert_eq!(s.respond(99).unwrap().1, None);
        }
    }
}
