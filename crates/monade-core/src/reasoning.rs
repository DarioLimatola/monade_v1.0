//! Fuel-limited symbolic reasoning over graph-local evidence. Transitivity is a
//! query-time assumption supplied by the caller for one world, context, tick
//! and predicate. It is never inferred from a predicate's spelling.

use crate::relation::{Argument, Basis, Claim, Graph};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum ledger, frontier and verification operations per query.
pub const MAX_FUEL: usize = 65_536;

/// Query-local inference permission. No serialized operator codes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    /// Direct observations only.
    Direct,
    /// Allow composition of ordered pairs of this exact predicate.
    Transitive,
}

/// Checked outcome. Missing evidence is distinct from explicit negation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// Positive observation or verified path under the supplied rule.
    Supported,
    /// Direct negative observation.
    Contradicted,
    /// Supporting and refuting witnesses coexist.
    Conflicting,
    /// No proof available.
    Unknown,
    /// The work allowance expired.
    Partial,
}

impl Verdict {
    /// Text used in CLI reports.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Supported => "supported",
            Self::Contradicted => "contradicted",
            Self::Conflicting => "conflicting",
            Self::Unknown => "unknown",
            Self::Partial => "partial",
        }
    }
}

/// Structured evidence and termination trace for one reasoning episode.
#[derive(Debug)]
pub struct Answer {
    /// Outcome of verification.
    pub status: Verdict,
    /// Weakest source confidence in the proof, zero for unresolved results.
    pub confidence: u8,
    /// One-based graph witness IDs, in path order for a derived proof.
    pub evidence: Vec<usize>,
    /// Interpretable operation and termination trace.
    pub trace: Vec<String>,
    /// Ledger inspections, frontier operations and proof checks charged.
    pub steps: usize,
}

struct Fuel {
    limit: usize,
    used: usize,
}

impl Fuel {
    fn charge(&mut self, n: usize) -> Result<(), ()> {
        if n > self.limit - self.used {
            self.used = self.limit;
            return Err(());
        }
        self.used += n;
        Ok(())
    }
}

#[derive(Default)]
struct Votes {
    support: Option<(usize, u8)>,
    refuted: bool,
}

type Edges<'a> = BTreeMap<&'a Argument, BTreeMap<&'a Argument, Votes>>;
type Proof = Vec<(usize, u8)>;

/// Search every reachable simple path within fuel. Visiting an argument only
/// once globally could drop a clean alternative when one prefix has an
/// explicit counterexample. Prune a path if any of its *proper* subpaths is
/// directly refuted. Opposing testimony to the complete goal yields conflict.
fn prove(
    edges: &Edges<'_>,
    source: &Argument,
    target: &Argument,
    fuel: &mut Fuel,
) -> Result<Option<Proof>, ()> {
    let Some(initial) = edges.get(source) else {
        return Ok(None);
    };
    let mut stack = vec![initial.iter()];
    let mut route = vec![source];
    let mut on_route = BTreeSet::from([source]);
    let mut proof = Vec::new();
    while let Some(frame) = stack.last_mut() {
        fuel.charge(1)?;
        let Some((&next, votes)) = frame.next() else {
            stack.pop();
            on_route.remove(route.pop().expect("frame has node"));
            proof.pop();
            continue;
        };
        let Some(step) = votes.support else { continue };
        if votes.refuted || (on_route.contains(next) && next != target) {
            continue;
        }
        let mut valid = true;
        for (i, start) in route.iter().enumerate() {
            fuel.charge(1)?;
            if i == 0 && next == target {
                continue;
            }
            if edges
                .get(start)
                .and_then(|row| row.get(next))
                .is_some_and(|v| v.refuted)
            {
                valid = false;
                break;
            }
        }
        if !valid {
            continue;
        }
        if next == target {
            proof.push(step);
            return Ok(Some(proof));
        }
        if let Some(outgoing) = edges.get(next) {
            route.push(next);
            on_route.insert(next);
            proof.push(step);
            stack.push(outgoing.iter());
        }
    }
    Ok(None)
}

/// Answer against all applicable observations before accepting any proof.
/// Direct recall works for every supported arity and nested relation handles.
/// Only binary claims enable the explicitly requested transitive rule.
pub fn reason(graph: &Graph, goal: &Claim, time: i64, rule: Rule, fuel: usize) -> Answer {
    let mut meter = Fuel {
        limit: fuel.min(MAX_FUEL),
        used: 0,
    };
    let mut edges = Edges::new();
    let mut direct = Vec::new();
    let (mut positive, mut negative) = (0, 0);
    let mut trace = vec![format!("retrieve {rule:?} observations at tick {time}")];
    let mut run = || -> Result<(Verdict, u8, Vec<usize>), ()> {
        for row in 1.. {
            let Some((claim, e)) = graph.witness(row) else {
                break;
            };
            meter.charge(1)?;
            if claim.world != goal.world
                || claim.context != goal.context
                || claim.predicate != goal.predicate
                || e.basis != Basis::Observed
                || !(e.start..=e.end).contains(&time)
            {
                continue;
            }
            if claim == goal {
                direct.push(row);
                if e.positive {
                    positive = positive.max(e.confidence)
                } else {
                    negative = negative.max(e.confidence)
                }
            }
            if rule == Rule::Transitive && goal.roles.len() == 2 {
                let [a, b] = claim.roles.as_slice() else {
                    continue;
                };
                let votes = edges.entry(a).or_default().entry(b).or_default();
                if e.positive {
                    if votes.support.is_none_or(|(_, score)| e.confidence > score) {
                        votes.support = Some((row, e.confidence));
                    }
                } else {
                    votes.refuted = true;
                }
            }
        }
        if positive != 0 {
            return Ok(if negative == 0 {
                (Verdict::Supported, positive, std::mem::take(&mut direct))
            } else {
                (Verdict::Conflicting, 0, std::mem::take(&mut direct))
            });
        }
        if let (Rule::Transitive, [a, b]) = (rule, &goal.roles[..]) {
            trace.push("search transitive paths and check premises for counterevidence".into());
            if let Some(path) = prove(&edges, a, b, &mut meter)? {
                meter.charge(path.len())?;
                let weakest = path.iter().map(|(_, c)| *c).min().expect("nonempty proof");
                let mut ids: Vec<_> = path.into_iter().map(|(id, _)| id).collect();
                ids.append(&mut direct);
                return Ok(if negative != 0 {
                    (Verdict::Conflicting, 0, ids)
                } else {
                    (Verdict::Supported, weakest, ids)
                });
            }
        }
        Ok(if negative == 0 {
            (Verdict::Unknown, 0, vec![])
        } else {
            (Verdict::Contradicted, negative, std::mem::take(&mut direct))
        })
    };
    let (status, confidence, evidence) = run().unwrap_or((Verdict::Partial, 0, vec![]));
    trace.push(format!(
        "stop {} after {} operations",
        status.as_str(),
        meter.used
    ));
    Answer {
        status,
        confidence,
        evidence,
        steps: meter.used,
        trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relation::{Attribution, World};
    const REL: &str = "arbitrary";

    fn claim(a: &str, b: &str) -> Claim {
        Claim::binary(World::External, "lab", REL, a, b)
    }
    fn obs() -> Attribution {
        Attribution {
            source: "recorder".into(),
            basis: Basis::Observed,
            confidence: 100,
            positive: true,
            start: 2,
            end: 6,
        }
    }
    fn graph(pairs: &[(&str, &str, bool)]) -> Graph {
        let mut g = Graph::default();
        g.append(
            pairs
                .iter()
                .map(|&(a, b, positive)| (claim(a, b), Attribution { positive, ..obs() })),
        )
        .unwrap();
        g
    }

    #[test]
    fn only_a_declared_rule_composes_and_rows_resolve_in_order() {
        let g = graph(&[("a", "b", true), ("b", "c", true), ("a", "noise", true)]);
        let goal = claim("a", "c");
        assert_eq!(
            reason(&g, &goal, 3, Rule::Direct, 100).status,
            Verdict::Unknown
        );
        let verified = reason(&g, &goal, 3, Rule::Transitive, 100);
        assert_eq!(
            (verified.status, verified.evidence, verified.confidence),
            (Verdict::Supported, vec![1, 2], 100)
        );
        assert_eq!(
            reason(&g, &claim("c", "a"), 3, Rule::Transitive, 100).status,
            Verdict::Unknown
        );
    }

    #[test]
    fn refuted_segments_do_not_support_longer_chains_and_other_routes_can_work() {
        let mut g = graph(&[
            ("a", "b", true),
            ("b", "c", true),
            ("c", "d", true),
            ("a", "c", false),
        ]);
        let run = |g: &Graph, b| reason(g, &claim("a", b), 3, Rule::Transitive, 200);
        let counter = run(&g, "c");
        assert_eq!(
            (counter.status, counter.evidence),
            (Verdict::Conflicting, vec![1, 2, 4])
        );
        assert_eq!(run(&g, "d").status, Verdict::Unknown);
        g.append([(claim("a", "x"), obs()), (claim("x", "d"), obs())])
            .unwrap();
        assert_eq!(run(&g, "d").evidence, vec![5, 6]);
    }

    #[test]
    fn scope_time_and_basis_isolate_proofs() {
        let mut g = graph(&[("a", "b", true)]);
        let goal = claim("a", "c");
        let link = claim("b", "c");
        let mut other_world = link.clone();
        other_world.world = World::Imagined(1);
        let mut other_context = link.clone();
        other_context.context = "foreign".into();
        g.append([
            (other_world, obs()),
            (other_context, obs()),
            (
                link.clone(),
                Attribution {
                    basis: Basis::Hypothesis,
                    ..obs()
                },
            ),
            (
                link.clone(),
                Attribution {
                    basis: Basis::Inferred,
                    ..obs()
                },
            ),
            (link, Attribution { start: 5, ..obs() }),
        ])
        .unwrap();
        assert_eq!(
            reason(&g, &goal, 4, Rule::Transitive, 200).status,
            Verdict::Unknown
        );
        assert_eq!(
            reason(&g, &goal, 5, Rule::Transitive, 200).evidence,
            vec![1, 6]
        );
    }

    #[test]
    fn budget_exhaustion_and_cycles_stop_without_premature_certainty() {
        let g = graph(&[
            ("a", "b", true),
            ("b", "a", true),
            ("b", "c", true),
            ("a", "c", false),
        ]);
        let goal = claim("a", "c");
        let complete = reason(&g, &goal, 3, Rule::Transitive, 200);
        assert_eq!(complete.status, Verdict::Conflicting);
        for n in 0..complete.steps {
            let partial = reason(&g, &goal, 3, Rule::Transitive, n);
            assert_eq!(partial.steps, n);
            assert_eq!(partial.status, Verdict::Partial);
            assert!(partial.evidence.is_empty());
        }
        assert_eq!(
            reason(&g, &claim("a", "absent"), 3, Rule::Transitive, 200).status,
            Verdict::Unknown
        );
    }
    #[test]
    fn all_three_node_positive_graphs_agree_with_boolean_closure() {
        let names = ["q", "r", "s"];
        for mask in 0u16..512 {
            let mut adjacency = [[false; 3]; 3];
            let mut g = Graph::default();
            for (i, row) in adjacency.iter_mut().enumerate() {
                for (j, edge) in row.iter_mut().enumerate() {
                    *edge = mask & (1 << (3 * i + j)) != 0;
                    if *edge {
                        g.append([(claim(names[i], names[j]), obs())]).unwrap();
                    }
                }
            }
            // Independent Warshall oracle, including cycles back to the source.
            for k in 0..3 {
                for i in 0..3 {
                    for j in 0..3 {
                        adjacency[i][j] |= adjacency[i][k] && adjacency[k][j];
                    }
                }
            }
            for (i, row) in adjacency.iter().enumerate() {
                for (j, &reachable) in row.iter().enumerate() {
                    let result = reason(
                        &g,
                        &claim(names[i], names[j]),
                        3,
                        Rule::Transitive,
                        MAX_FUEL,
                    );
                    assert_eq!(
                        result.status,
                        if reachable {
                            Verdict::Supported
                        } else {
                            Verdict::Unknown
                        },
                        "mask {mask}, pair ({i},{j})"
                    );
                    if reachable {
                        let mut prior = Argument::Entity(names[i].into());
                        for id in result.evidence {
                            let (witness, origin) = g.witness(id).unwrap();
                            assert!(origin.positive);
                            assert_eq!(witness.roles[0], prior);
                            prior = witness.roles[1].clone();
                        }
                        assert_eq!(prior, Argument::Entity(names[j].into()));
                    }
                }
            }
        }
    }
}
