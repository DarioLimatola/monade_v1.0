//! SM-01. Exact relational recall experiment; all input assertions are supplied.
//! Run with `cargo run -p monade-core --example relational_memory`.
//! The evidence TSV is a laboratory fixture, independent of production checkpoints.

#[path = "relational/epistemic.rs"]
mod epistemic;

use epistemic::{Basis, Memory};
use std::collections::BTreeMap;

const MAX_NODES: usize = 4096;
const MAX_ASSERTIONS: usize = 16_384;
const MAX_DEPTH: usize = 8;

// Symbols are borrowed from the bounded fixture. Explicit variants ensure that
// an entity named "1" cannot alias a relation handle with that number.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Argument<'a> {
    Entity(&'a str),
    Relation(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum World {
    External,
    Imagined(u32),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Claim<'a> {
    world: World,
    context: &'a str,
    predicate: &'a str,
    roles: Vec<Argument<'a>>,
}

#[derive(Clone, Debug)]
struct Attribution<'a> {
    source: &'a str,
    basis: Basis,
    confidence: u8,
    positive: bool,
    start: i64,
    end: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Status {
    Supported,
    Contradicted,
    Conflicting,
    Unknown,
}

/// A query retains every matching ledger occurrence, grouped by the supplied
/// origin identifier. Independent corroboration requires independent origins:
/// distinct identifiers alone cannot establish their real-world independence.
#[derive(Debug, Default, PartialEq, Eq)]
struct EvidenceTrace<'a> {
    by_origin: BTreeMap<&'a str, Vec<(usize, bool)>>,
}

impl EvidenceTrace<'_> {
    fn status(&self) -> Status {
        let observations = || self.by_origin.values().flatten();
        match (
            observations().any(|(_, positive)| *positive),
            observations().any(|(_, positive)| !*positive),
        ) {
            (true, false) => Status::Supported,
            (false, true) => Status::Contradicted,
            (true, true) => Status::Conflicting,
            (false, false) => Status::Unknown,
        }
    }
}

#[derive(Default)]
struct Graph<'a> {
    // IDs are local to this append-only graph. An assertion identifies an
    // occurrence separately from the world-qualified proposition it concerns.
    nodes: Vec<(Claim<'a>, usize)>,
    ids: BTreeMap<Claim<'a>, usize>,
    ledger: Vec<(usize, Attribution<'a>)>,
}

impl<'a> Graph<'a> {
    fn append(
        &mut self,
        updates: impl IntoIterator<Item = (Claim<'a>, Attribution<'a>)>,
    ) -> Result<(), &'static str> {
        let start = (self.nodes.len(), self.ledger.len());
        for (claim, evidence) in updates {
            if let Err(error) = self.record(claim, evidence) {
                for (claim, _) in self.nodes.drain(start.0..) {
                    self.ids.remove(&claim);
                }
                self.ledger.truncate(start.1);
                return Err(error);
            }
        }
        Ok(())
    }

    fn record(&mut self, claim: Claim<'a>, evidence: Attribution<'a>) -> Result<(), &'static str> {
        if self.ledger.len() >= MAX_ASSERTIONS {
            return Err("evidence budget exceeded");
        }
        if !epistemic::symbol(claim.predicate)
            || !epistemic::symbol(claim.context)
            || !epistemic::symbol(evidence.source)
            || !(1..=8).contains(&claim.roles.len())
            || evidence.start > evidence.end
            || evidence.confidence == 0
        {
            return Err("invalid claim or attribution");
        }

        let mut depth = 1;
        for arg in &claim.roles {
            match arg {
                Argument::Entity(name) if !epistemic::symbol(name) => return Err("invalid entity"),
                Argument::Entity(_) => (),
                Argument::Relation(id) => {
                    let (referent, d) = self.nodes.get(*id).ok_or("unresolved relation")?;
                    if referent.world != claim.world {
                        return Err("cross-world reference");
                    }
                    depth = depth.max(d + 1);
                }
            }
        }
        if depth > MAX_DEPTH {
            return Err("depth budget exceeded");
        }
        let id = match self.ids.get(&claim) {
            Some(id) => *id,
            None => {
                if self.nodes.len() >= MAX_NODES {
                    return Err("node budget exceeded");
                }
                let id = self.nodes.len();
                self.ids.insert(claim.clone(), id);
                self.nodes.push((claim, depth));
                id
            }
        };
        self.ledger.push((id, evidence));
        Ok(())
    }

    fn import(&mut self, evidence: &'a Memory, world: World) -> Result<(), &'static str> {
        self.append(evidence.records().map(|(_, r)| {
            (
                Claim {
                    world,
                    context: &r.context,
                    predicate: &r.relation,
                    roles: vec![Argument::Entity(&r.subject), Argument::Entity(&r.object)],
                },
                Attribution {
                    source: &r.source,
                    basis: r.basis,
                    confidence: r.confidence,
                    positive: r.positive,
                    start: r.start,
                    end: r.end,
                },
            )
        }))
    }

    // Only attributed observations enter this direct-evidence control. A trace
    // identifies the exact ledger rows that support or challenge the query.
    fn query(&self, claim: &Claim<'a>, time: i64) -> EvidenceTrace<'a> {
        let mut evidence = EvidenceTrace::default();
        if let Some(id) = self.ids.get(claim) {
            for (row, (_, e)) in self
                .ledger
                .iter()
                .enumerate()
                .filter(|(_, (node, _))| node == id)
            {
                if e.basis == Basis::Observed && (e.start..=e.end).contains(&time) {
                    evidence
                        .by_origin
                        .entry(e.source)
                        .or_default()
                        .push((row + 1, e.positive));
                }
            }
        }
        evidence
    }
}

fn binary<'a>(
    world: World,
    context: &'a str,
    predicate: &'a str,
    a: &'a str,
    b: &'a str,
) -> Claim<'a> {
    Claim {
        world,
        context,
        predicate,
        roles: vec![Argument::Entity(a), Argument::Entity(b)],
    }
}

const FIXTURE: &str = "MONADE-EVIDENCE\t1\n\
camera\tobserved\t200\troom\tleft\ta\tb\t+\t2\t6\n\
report\tobserved\t75\troom\tleft\ta\tb\t-\t4\t8\n\
camera\tobserved\t200\tother\tgauche\ta\tb\t+\t2\t6\n";

fn main() -> Result<(), String> {
    let source = Memory::parse(FIXTURE)?;
    let mut graph = Graph::default();
    graph.import(&source, World::External)?;
    let fact = binary(World::External, "room", "left", "a", "b");
    let about = Claim {
        world: World::External,
        context: "room",
        predicate: "mentions",
        roles: vec![
            Argument::Entity("observer"),
            Argument::Relation(graph.ids[&fact]),
        ],
    };
    graph.append([(
        about,
        Attribution {
            source: "log",
            basis: Basis::Observed,
            confidence: 100,
            positive: true,
            start: 2,
            end: 6,
        },
    )])?;
    for time in [1, 2, 4, 8] {
        let trace = graph.query(&fact, time);
        println!(
            "tick {time} {:?} evidence {:?}",
            trace.status(),
            trace.by_origin
        );
    }
    let snapshot = source.snapshot();
    let replay = Memory::parse(&snapshot)?;
    assert_eq!(source.get(1), replay.get(1));
    println!(
        "anchored label at tick 2: {:?}",
        replay.aligned_relation("room", "other", "left", 2)
    );
    let hypothetical = binary(World::Imagined(1), "room", "left", "a", "b");
    assert_eq!(graph.query(&hypothetical, 2).status(), Status::Unknown);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_recall_preserves_roles_context_time_and_competing_observations() {
        let source = Memory::parse(FIXTURE).unwrap();
        let mut g = Graph::default();
        g.import(&source, World::External).unwrap();
        let c = binary(World::External, "room", "left", "a", "b");
        assert_eq!(g.query(&c, 4).status(), Status::Conflicting);
        assert_eq!(g.query(&c, 2).status(), Status::Supported);
        assert_eq!(g.query(&c, 8).status(), Status::Contradicted);
        assert_eq!(g.query(&c, 1).status(), Status::Unknown);
        for other in [
            binary(World::External, "room", "left", "b", "a"),
            binary(World::External, "other", "left", "a", "b"),
            binary(World::Imagined(1), "room", "left", "a", "b"),
        ] {
            assert_eq!(g.query(&other, 2).status(), Status::Unknown);
        }
    }

    #[test]
    fn copied_observations_keep_their_origin_and_cannot_outvote_counterevidence() {
        let mut source = Memory::parse(FIXTURE).unwrap();
        source
            .append(
                "camera\tobserved\t255\troom\tleft\ta\tb\t+\t4\t4\n\
camera\tobserved\t255\troom\tleft\ta\tb\t-\t4\t4",
            )
            .unwrap();
        let mut graph = Graph::default();
        graph.import(&source, World::External).unwrap();
        let fact = binary(World::External, "room", "left", "a", "b");
        let trace = graph.query(&fact, 4);
        assert_eq!(trace.status(), Status::Conflicting);
        assert_eq!(trace.by_origin.len(), 2);
        assert_eq!(
            trace.by_origin["camera"],
            [(1, true), (4, true), (5, false)]
        );
        assert_eq!(trace.by_origin["report"], [(2, false)]);
        for (origin, assertions) in trace.by_origin {
            for (id, sign) in assertions {
                let row = source.get(id).unwrap();
                assert_eq!((row.source.as_str(), row.positive), (origin, sign));
            }
        }
        let trace = graph.query(&fact, 3);
        assert_eq!(trace.status(), Status::Supported);
        assert_eq!(trace.by_origin.len(), 1);
    }

    #[test]
    fn recursive_references_share_propositions_and_fail_atomically() {
        let source = Memory::parse(FIXTURE).unwrap();
        let mut graph = Graph::default();
        graph.import(&source, World::Imagined(1)).unwrap();
        assert_eq!((graph.nodes.len(), graph.ledger.len()), (2, 3));
        let e = graph.ledger[0].1.clone();
        let nested = Claim {
            world: World::Imagined(1),
            context: "room",
            predicate: "describes",
            roles: vec![Argument::Relation(0)],
        };
        let escaped = Claim {
            world: World::External,
            ..nested.clone()
        };
        assert_eq!(
            graph.append([(nested.clone(), e.clone()), (escaped, e.clone())]),
            Err("cross-world reference")
        );
        assert_eq!(
            (graph.nodes.len(), graph.ids.len(), graph.ledger.len()),
            (2, 2, 3)
        );
        graph.append([(nested.clone(), e.clone())]).unwrap();
        assert_eq!(graph.query(&nested, 3).status(), Status::Supported);
        let forward = Claim {
            roles: vec![Argument::Relation(graph.nodes.len())],
            ..nested
        };
        assert_eq!(graph.append([(forward, e)]), Err("unresolved relation"));
    }

    #[test]
    fn speculative_reports_do_not_establish_direct_observation() {
        let source = Memory::parse(&FIXTURE.replace("observed", "hypothesis")).unwrap();
        let mut graph = Graph::default();
        graph.import(&source, World::External).unwrap();
        assert_eq!(
            graph
                .query(&binary(World::External, "room", "left", "a", "b"), 2)
                .status(),
            Status::Unknown
        );
    }

    #[test]
    fn alignment_abstains_on_reversed_roles_ties_and_disputed_anchors() {
        let mut m = Memory::parse(
            "MONADE-EVIDENCE\t1\n\
camera\tobserved\t200\troom\tleft\ta\tb\t+\t2\t6\n\
camera\tobserved\t200\tother\twrong\tb\ta\t+\t2\t6\n\
copy\tinferred\t200\tother\tguessed\ta\tb\t+\t2\t6",
        )
        .unwrap();
        let align = |m: &Memory| {
            m.aligned_relation("room", "other", "left", 2)
                .map(str::to_owned)
        };
        assert_eq!(align(&m), None);
        m.append("scene\tobserved\t200\tother\tx\ta\tb\t+\t2\t6")
            .unwrap();
        assert_eq!(align(&m).as_deref(), Some("x"));
        m.append(
            "scene\tobserved\t200\tother\tx\ta\tb\t+\t2\t6\n\
scene\tobserved\t200\tother\ty\ta\tb\t+\t2\t6",
        )
        .unwrap();
        assert_eq!(align(&m), None);
        m.append("s2\tobserved\t1\tother\ty\ta\tb\t-\t2\t6")
            .unwrap();
        assert_eq!(align(&m).as_deref(), Some("x"));
        m.append("s3\tobserved\t1\troom\tleft\ta\tb\t-\t2\t6")
            .unwrap();
        assert_eq!(align(&m), None);
    }

    #[test]
    fn malformed_transaction_preserves_ids_and_snapshot() {
        let mut source = Memory::parse(FIXTURE).unwrap();
        let before = source.snapshot();
        assert!(source
            .append("s\tobserved\t1\tx\tr\ta\tb\t+\t0\t1\nbroken")
            .is_err());
        assert_eq!(source.snapshot(), before);
        assert_eq!(Memory::parse(&before).unwrap().snapshot(), before);
    }

    #[test]
    fn deeper_than_budget_is_rejected_without_overwriting_evidence() {
        let source = Memory::parse(FIXTURE).unwrap();
        let mut g = Graph::default();
        g.import(&source, World::External).unwrap();
        let e = g.ledger[0].1.clone();
        let mut id = 0;
        for _ in 1..MAX_DEPTH {
            let claim = Claim {
                world: World::External,
                context: "room",
                predicate: "related",
                roles: vec![Argument::Relation(id)],
            };
            g.append([(claim.clone(), e.clone())]).unwrap();
            id = g.ids[&claim];
        }
        let deep = Claim {
            world: World::External,
            context: "room",
            predicate: "related",
            roles: vec![Argument::Relation(id)],
        };
        assert_eq!(g.append([(deep, e)]), Err("depth budget exceeded"));
        assert_eq!(g.nodes[id].1, MAX_DEPTH);
    }
}
