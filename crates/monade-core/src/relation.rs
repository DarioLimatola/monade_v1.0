//! Bounded exact relational evidence, independent of the statistical predictor.
//! Direct recall preserves conflicting observations, scope, provenance and time.
//! Handles belong to a live graph and have no persistent encoding.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

pub mod document;
/// Bound on the complete TSV document, in bytes.
pub use document::MAX_BYTES as MAX_EVIDENCE_BYTES;

/// Whether a source recorded, inferred, or merely suggested a claim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Basis {
    /// Report from a source.
    Observed,
    /// Inference attributed to the named source.
    Inferred,
    /// Conjecture, excluded from verified answers.
    Hypothesis,
}

fn symbol(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 240
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

const MAX_NODES: usize = 4096;
const MAX_ASSERTIONS: usize = 16_384;
/// Maximum nested relation depth.
pub const MAX_DEPTH: usize = 8;

/// Opaque identity of an exact proposition in a single live graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct RelationId {
    graph: u64,
    slot: usize,
}

/// An ordered role filled by a named entity or an existing relation.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Argument {
    /// Entity symbol within the claim context.
    Entity(String),
    /// Exact proposition handle.
    Relation(RelationId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
/// Provenance world of an assertion.
pub enum World {
    /// Attributed external observations.
    External,
    /// Isolated simulated world.
    Imagined(u32),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
/// Exact world-qualified ordered proposition.
pub struct Claim {
    /// Scope of this proposition.
    pub world: World,
    /// Namespace qualifying the symbols.
    pub context: String,
    /// Relation name.
    pub predicate: String,
    /// One to eight ordered arguments.
    pub roles: Vec<Argument>,
}

#[derive(Clone, Debug)]
/// Provenance and validity interval of a supplied assertion.
pub struct Attribution {
    /// Declared origin of the assertion, including copies.
    pub source: String,
    /// How the assertion was obtained.
    pub basis: Basis,
    /// Source-assigned confidence in 1..=255.
    pub confidence: u8,
    /// True for positive polarity, false for explicit negation.
    pub positive: bool,
    /// First valid tick, inclusive.
    pub start: i64,
    /// Last valid tick, inclusive.
    pub end: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Four possible states of direct evidence for a claim.
pub enum Status {
    /// Only positive observations.
    Supported,
    /// Only negative observations.
    Contradicted,
    /// Positive and negative observations.
    Conflicting,
    /// No applicable observation.
    Unknown,
}

/// A query retains every matching ledger occurrence, grouped by the supplied
/// origin identifier. Independent corroboration requires independent origins:
/// distinct identifiers alone cannot establish their real-world independence.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EvidenceTrace<'a> {
    /// Per origin, one-based witness IDs and their polarities.
    pub by_origin: BTreeMap<&'a str, Vec<(usize, bool)>>,
}

impl EvidenceTrace<'_> {
    /// Resolve the status from all signs, without vote counts.
    pub fn status(&self) -> Status {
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

/// Bounded append-only graph of exact propositions and their attributed assertions.
pub struct Graph {
    namespace: u64,
    // IDs are local to this append-only graph. An assertion identifies an
    // occurrence separately from the world-qualified proposition it concerns.
    nodes: Vec<(Claim, usize)>,
    ids: BTreeMap<Claim, RelationId>,
    ledger: Vec<(RelationId, Attribution)>,
}

impl Default for Graph {
    fn default() -> Self {
        // Process-local handles never cross graph, checkpoint or process boundaries.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let namespace = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("exhausted graph namespaces");
        Self {
            namespace,
            nodes: Vec::new(),
            ids: BTreeMap::new(),
            ledger: Vec::new(),
        }
    }
}

impl Graph {
    /// Appends a batch atomically. Invalid records roll back the entire batch.
    pub fn append(
        &mut self,
        updates: impl IntoIterator<Item = (Claim, Attribution)>,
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

    fn record(&mut self, claim: Claim, evidence: Attribution) -> Result<(), &'static str> {
        if self.ledger.len() >= MAX_ASSERTIONS {
            return Err("evidence budget exceeded");
        }
        if !symbol(&claim.predicate)
            || !symbol(&claim.context)
            || !symbol(&evidence.source)
            || !(1..=8).contains(&claim.roles.len())
            || evidence.start > evidence.end
            || evidence.confidence == 0
        {
            return Err("invalid claim or attribution");
        }

        let mut depth = 1;
        for arg in &claim.roles {
            match arg {
                Argument::Entity(name) if !symbol(name) => return Err("invalid entity"),
                Argument::Entity(_) => (),
                Argument::Relation(id) => {
                    if id.graph != self.namespace {
                        return Err("foreign relation handle");
                    }
                    let (referent, d) = self.nodes.get(id.slot).ok_or("unresolved relation")?;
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
                let id = RelationId {
                    graph: self.namespace,
                    slot: self.nodes.len(),
                };
                self.ids.insert(claim.clone(), id);
                self.nodes.push((claim, depth));
                id
            }
        };
        self.ledger.push((id, evidence));
        Ok(())
    }

    /// Parses an entire laboratory TSV document as external reports. The document
    /// grammar does not establish a persisted engine ABI.
    pub fn from_evidence_tsv(text: &str) -> Result<Self, String> {
        let mut graph = Self::default();
        graph.append_evidence_tsv(text, World::External)?;
        Ok(graph)
    }

    /// Imports a complete versioned TSV document into one world or leaves the
    /// graph intact on any parsing, validation, or capacity error.
    pub fn append_evidence_tsv(&mut self, text: &str, world: World) -> Result<(), String> {
        let evidence = document::Memory::parse(text)?;
        self.import(&evidence, world).map_err(str::to_owned)
    }

    /// Imports a parsed document as one transaction.
    pub fn import(
        &mut self,
        evidence: &document::Memory,
        world: World,
    ) -> Result<(), &'static str> {
        self.append(evidence.records().map(|(_, r)| {
            (
                Claim::binary(world, &r.context, &r.relation, &r.subject, &r.object),
                Attribution {
                    source: r.source.clone(),
                    basis: r.basis,
                    confidence: r.confidence,
                    positive: r.positive,
                    start: r.start,
                    end: r.end,
                },
            )
        }))
    }

    /// Finds an exact proposition ID, valid within this graph.
    pub fn id(&self, claim: &Claim) -> Option<RelationId> {
        self.ids.get(claim).copied()
    }

    /// Resolves a one-based occurrence ID from this graph's trace.
    pub fn witness(&self, id: usize) -> Option<(&Claim, &Attribution)> {
        let (node, evidence) = self.ledger.get(id.checked_sub(1)?)?;
        Some((&self.nodes[node.slot].0, evidence))
    }

    /// Only attributed observations enter this direct-evidence control. A trace
    /// identifies the exact ledger rows that support or challenge the query.
    pub fn query(&self, claim: &Claim, time: i64) -> EvidenceTrace<'_> {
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
                        .entry(e.source.as_str())
                        .or_default()
                        .push((row + 1, e.positive));
                }
            }
        }
        evidence
    }
}

impl Claim {
    /// Constructs a binary proposition with ordered entity roles.
    pub fn binary(world: World, context: &str, predicate: &str, a: &str, b: &str) -> Self {
        Self {
            world,
            context: context.into(),
            predicate: predicate.into(),
            roles: vec![Argument::Entity(a.into()), Argument::Entity(b.into())],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use document::Memory;
    const FIXTURE: &str = "MONADE-EVIDENCE\t1\n\
camera\tobserved\t200\troom\tleft\ta\tb\t+\t2\t6\n\
report\tobserved\t75\troom\tleft\ta\tb\t-\t4\t8\n\
camera\tobserved\t200\tother\tgauche\ta\tb\t+\t2\t6\n";

    #[test]
    fn recursive_references_share_propositions_and_fail_atomically() {
        let source = Memory::parse(FIXTURE).unwrap();
        let mut graph = Graph::default();
        graph.import(&source, World::Imagined(1)).unwrap();
        assert_eq!((graph.nodes.len(), graph.ledger.len()), (2, 3));
        let e = graph.ledger[0].1.clone();
        let nested = Claim {
            world: World::Imagined(1),
            context: "room".into(),
            predicate: "describes".into(),
            roles: vec![Argument::Relation(graph.ledger[0].0)],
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
            roles: vec![Argument::Relation(RelationId {
                graph: graph.namespace,
                slot: graph.nodes.len(),
            })],
            ..nested
        };
        assert_eq!(graph.append([(forward, e)]), Err("unresolved relation"));
    }

    #[test]
    fn deeper_than_budget_is_rejected_without_overwriting_evidence() {
        let source = Memory::parse(FIXTURE).unwrap();
        let mut g = Graph::default();
        g.import(&source, World::External).unwrap();
        let e = g.ledger[0].1.clone();
        let mut id = g.ledger[0].0;
        for _ in 1..MAX_DEPTH {
            let claim = Claim {
                world: World::External,
                context: "room".into(),
                predicate: "related".into(),
                roles: vec![Argument::Relation(id)],
            };
            g.append([(claim.clone(), e.clone())]).unwrap();
            id = g.ids[&claim];
        }
        let deep = Claim {
            world: World::External,
            context: "room".into(),
            predicate: "related".into(),
            roles: vec![Argument::Relation(id)],
        };
        assert_eq!(g.append([(deep, e)]), Err("depth budget exceeded"));
        assert_eq!(g.nodes[id.slot].1, MAX_DEPTH);
    }
    #[test]
    fn trace_resolves_occurrences_and_graphs_cannot_reuse_handles() {
        let mut graph = Graph::from_evidence_tsv(FIXTURE).unwrap();
        let other = Graph::from_evidence_tsv(FIXTURE).unwrap();
        let fact = Claim::binary(World::External, "room", "left", "a", "b");
        assert_ne!(graph.id(&fact), other.id(&fact));
        for (origin, occurrences) in graph.query(&fact, 4).by_origin {
            for (id, sign) in occurrences {
                let (claim, evidence) = graph.witness(id).unwrap();
                assert_eq!(claim, &fact);
                assert_eq!(
                    (evidence.source.as_str(), evidence.positive),
                    (origin, sign)
                );
            }
        }
        let nested = Claim {
            roles: vec![Argument::Relation(other.id(&fact).unwrap())],
            ..fact
        };
        let report = graph.witness(1).unwrap().1.clone();
        assert_eq!(
            graph.append([(nested, report)]),
            Err("foreign relation handle")
        );
        assert!(graph.witness(0).is_none());
        assert!(graph.witness(4).is_none());
    }
}
