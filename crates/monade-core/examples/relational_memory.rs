//! SM-01. Exact relational recall experiment; all input assertions are supplied.
//! Run with `cargo run -p monade-core --example relational_memory`.
//! The evidence TSV is a laboratory fixture, independent of production checkpoints.

use monade_core::relation::{
    document::{Evidence, Memory},
    Argument, Attribution, Basis, Claim, Graph, Status, World,
};
use std::collections::{BTreeMap, BTreeSet};

/// Learn a cross-context relation alignment from shared ordered entity
/// pairs. Training contexts must use anchored entity identifiers. Return
/// the unique best-supported label, abstaining on ties and zero overlap.
fn aligned_relation<'a>(
    memory: &'a Memory,
    source: &str,
    target: &str,
    relation: &str,
    time: i64,
) -> Option<&'a str> {
    let active = |r: &&Evidence| r.start <= time && time <= r.end && r.basis == Basis::Observed;
    let mut signs = BTreeMap::new();
    for r in memory
        .records()
        .map(|(_, r)| r)
        .filter(active)
        .filter(|r| (r.context == source && r.relation == relation) || r.context == target)
    {
        let key = (
            r.context.as_str(),
            r.relation.as_str(),
            r.subject.as_str(),
            r.object.as_str(),
        );
        *signs.entry(key).or_insert(0u8) |= if r.positive { 1 } else { 2 };
    }
    let anchors: BTreeSet<_> = signs
        .iter()
        .filter(|((ctx, rel, _, _), s)| *ctx == source && *rel == relation && **s == 1)
        .map(|((_, _, a, b), _)| (*a, *b))
        .collect();
    let mut scores = BTreeMap::new();
    for ((ctx, rel, a, b), signs) in signs {
        if ctx == target && signs == 1 && anchors.contains(&(a, b)) {
            *scores.entry(rel).or_insert(0usize) += 1;
        }
    }
    let best = scores.values().copied().max()?;
    let mut winners = scores.into_iter().filter(|(_, count)| *count == best);
    let first = winners.next()?.0;
    winners.next().is_none().then_some(first)
}
const FIXTURE: &str = "MONADE-EVIDENCE\t1\n\
camera\tobserved\t200\troom\tleft\ta\tb\t+\t2\t6\n\
report\tobserved\t75\troom\tleft\ta\tb\t-\t4\t8\n\
camera\tobserved\t200\tother\tgauche\ta\tb\t+\t2\t6\n";

fn main() -> Result<(), String> {
    let source = Memory::parse(FIXTURE)?;
    let mut graph = Graph::default();
    graph.import(&source, World::External)?;
    let fact = Claim::binary(World::External, "room", "left", "a", "b");
    let about = Claim {
        world: World::External,
        context: "room".into(),
        predicate: "mentions".into(),
        roles: vec![
            Argument::Entity("observer".into()),
            Argument::Relation(graph.id(&fact).unwrap()),
        ],
    };
    graph.append([(
        about,
        Attribution {
            source: "log".into(),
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
        aligned_relation(&replay, "room", "other", "left", 2)
    );
    let hypothetical = Claim::binary(World::Imagined(1), "room", "left", "a", "b");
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
        let c = Claim::binary(World::External, "room", "left", "a", "b");
        assert_eq!(g.query(&c, 4).status(), Status::Conflicting);
        assert_eq!(g.query(&c, 2).status(), Status::Supported);
        assert_eq!(g.query(&c, 8).status(), Status::Contradicted);
        assert_eq!(g.query(&c, 1).status(), Status::Unknown);
        for other in [
            Claim::binary(World::External, "room", "left", "b", "a"),
            Claim::binary(World::External, "other", "left", "a", "b"),
            Claim::binary(World::Imagined(1), "room", "left", "a", "b"),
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
        let fact = Claim::binary(World::External, "room", "left", "a", "b");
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
    fn speculative_reports_do_not_establish_direct_observation() {
        let source = Memory::parse(&FIXTURE.replace("observed", "hypothesis")).unwrap();
        let mut graph = Graph::default();
        graph.import(&source, World::External).unwrap();
        assert_eq!(
            graph
                .query(&Claim::binary(World::External, "room", "left", "a", "b"), 2)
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
        let align = |m: &Memory| aligned_relation(m, "room", "other", "left", 2).map(str::to_owned);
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
}
