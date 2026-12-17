//! Reconstructed changing-context experiment. Only the logical candidate
//! mask is carried across contexts. A vote precedes every label callback.
use super::{
    fork::{Fold, Fork},
    oracle, Checked, ALL,
};

const LEN: usize = 48;
const ORDERS: [[u8; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Query {
    b: u8,
    index: u8,
}
impl Query {
    fn row(self) -> usize {
        usize::from(self.index) + 16 * usize::from(self.b == 1)
    }
    fn reply(self, id: usize) -> Option<bool> {
        (self.b != 2).then(|| oracle(id, self.row()))
    }
}
#[derive(Clone, Copy, Debug)]
enum Order {
    Blocked,
    Striped,
}
fn schedule(order: Order, perm: [u8; 3]) -> [Query; LEN] {
    std::array::from_fn(|i| {
        let (j, k) = match order {
            Order::Blocked => (i / 16, i % 16),
            Order::Striped => (i % 3, i / 3),
        };
        Query {
            b: perm[j],
            index: k as u8,
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Full,
    One,
    Two,
    Separate,
    Frozen,
}
use Policy::*;
const JOINT: [Policy; 3] = [Full, One, Two];

#[derive(Default)]
struct Cost {
    builds: usize,
    built: usize,
    invalidated: usize,
    replaced: usize,
    ticks: usize,
    tensors: usize,
    peak: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Decision {
    before: u128,
    known: u128,
    positive: u128,
    answer: Option<bool>,
    after: u128,
}
impl Decision {
    fn record(self, q: Query, hash: &mut blake3::Hasher) {
        hash.update(&[q.b, q.index, self.answer.map_or(2, u8::from)]);
        for m in [self.before, self.known, self.positive, self.after] {
            hash.update(&m.to_le_bytes());
        }
    }
}

struct Session {
    ids: u128,
    slots: [Option<Fork>; 2],
    policy: Policy,
    fold: Fold,
}
impl Session {
    fn new(ids: u128, policy: Policy, fold: Fold) -> Self {
        Self {
            ids,
            slots: [None, None],
            policy,
            fold,
        }
    }

    fn resident(&self) -> usize {
        self.slots.iter().flatten().map(|g| g.size).sum()
    }

    fn event(
        &mut self,
        q: Query,
        reply: impl FnOnce() -> Option<bool>,
        cost: &mut Cost,
    ) -> Checked<Decision> {
        if q.index >= 16 || q.b > 2 {
            return Err("invalid query");
        }
        let compact = matches!(self.policy, One | Two) && q.b == 0;
        let slot = usize::from(self.policy == Two && compact);
        let before = self.ids;
        let cell = &mut self.slots[slot];
        if cell
            .as_ref()
            .is_none_or(|g| g.folded != compact || g.ids != before)
        {
            let next = Fork::build(before, compact.then_some(self.fold))?;
            cost.builds += 1;
            cost.built += next.size;
            cost.replaced += usize::from(cell.replace(next).is_some());
        }
        let g = cell.as_mut().ok_or("missing graph")?;
        let (known, positive) = g.step(q.row() as u8, if q.b == 2 { 15 } else { 31 })?;
        cost.ticks += 1;
        cost.tensors += g.size;
        cost.peak = cost.peak.max(self.resident());
        if known != if q.b == 2 { 0 } else { before } || positive & !known != 0 {
            return Err("invalid vote mask");
        }
        let answer = if known != before || (positive != 0 && positive != known) {
            None
        } else {
            Some(positive != 0)
        };
        let label = reply();
        if label.is_some() != (q.b != 2) {
            return Err("invalid feedback availability");
        }
        if let Some(y) = label {
            let keep = if y { positive } else { known & !positive };
            if keep == 0 {
                return Err("inconsistent observation");
            }
            if self.policy != Frozen && keep != before {
                self.ids = keep;
                for g in &mut self.slots {
                    cost.invalidated += usize::from(g.take().is_some());
                }
            }
        }
        Ok(Decision {
            before,
            known,
            positive,
            answer,
            after: self.ids,
        })
    }
}

#[derive(Default)]
struct Report {
    cost: Cost,
    hits: usize,
    positive: usize,
    missing: usize,
    shrinks: usize,
    first: usize,
    hash: blake3::Hasher,
}
fn episode(task: usize, inputs: &[Query; LEN], policy: Policy, fold: Fold) -> Checked<Report> {
    let count = if policy == Separate { 3 } else { 1 };
    let mut minds: Vec<_> = (0..count)
        .map(|_| Session::new(ALL, policy, fold))
        .collect();
    let mut report = Report::default();
    for (i, &q) in inputs.iter().enumerate() {
        let which = if policy == Separate {
            usize::from(q.b)
        } else {
            0
        };
        let other: usize = minds
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != which)
            .map(|(_, m)| m.resident())
            .sum();
        let mut observed = None;
        let peak = report.cost.peak;
        report.cost.peak = 0;
        let d = minds[which].event(
            q,
            || {
                observed = q.reply(task);
                observed
            },
            &mut report.cost,
        )?;
        report.cost.peak = peak.max(other + report.cost.peak);
        if d.after & (1 << task) == 0 || (d.answer.is_some() && d.answer != observed) {
            return Err("incorrect clean prediction");
        }
        report.hits += usize::from(d.answer.is_some());
        report.positive += usize::from(d.answer == Some(true));
        report.missing += usize::from(q.b == 2);
        report.shrinks += usize::from(d.before != d.after);
        if report.first == 0 && minds.iter().all(|m| m.ids.is_power_of_two()) {
            report.first = i + 1;
        }
        d.record(q, &mut report.hash);
    }
    if JOINT.contains(&policy) && minds[0].ids != 1 << task {
        return Err("unresolved identity");
    }
    Ok(report)
}

pub(super) fn run() -> Checked<()> {
    let fold = Fold::checked()?;
    println!("task,order,permutation,policy,hits,positive,missing,shrinks,first_joint,builds,built_units,peak_units,invalidated,replaced,ticks,tensors,digest");
    for task in 0..81 {
        for order in [Order::Blocked, Order::Striped] {
            for (n, perm) in ORDERS.into_iter().enumerate() {
                let inputs = schedule(order, perm);
                let mut reference = None;
                for policy in JOINT.into_iter().chain([Frozen, Separate]) {
                    let r = episode(task, &inputs, policy, fold)?;
                    let digest = r.hash.finalize();
                    if JOINT.contains(&policy) && *reference.get_or_insert(digest) != digest {
                        return Err("trace mismatch");
                    }
                    let c = r.cost;
                    println!("{task},{order:?},{n},{policy:?},{},{},{},{},{},{},{},{},{},{},{},{},{digest}",r.hits,r.positive,r.missing,r.shrinks,r.first,c.builds,c.built,c.peak,c.invalidated,c.replaced,c.ticks,c.tensors);
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
struct Observation {
    q: Query,
    label: Option<bool>,
}

fn recover(
    history: &[Observation],
    inputs: &[Query; LEN],
    cut: usize,
    fold: Fold,
    cost: &mut Cost,
) -> Checked<u128> {
    if cut > LEN || history.len() != cut {
        return Err("incorrect replay length");
    }
    let mut state = Session::new(ALL, Full, fold);
    for (record, &q) in history.iter().zip(inputs) {
        if record.q != q {
            return Err("reordered history");
        }
        state.event(q, || record.label, cost)?;
    }
    Ok(state.ids)
}

fn check(task: usize, order: Order, n: usize, fold: Fold) -> Checked<()> {
    let inputs = schedule(order, ORDERS[n]);
    let mut live = Session::new(ALL, Full, fold);
    let mut history = Vec::with_capacity(LEN);
    let mut reference = Vec::with_capacity(LEN);
    let mut baseline = Cost::default();
    for &q in &inputs {
        let d = live.event(
            q,
            || {
                let label = q.reply(task);
                history.push(Observation { q, label });
                label
            },
            &mut baseline,
        )?;
        reference.push(d);
    }
    let mut replay = Cost::default();
    let mut cold: [Cost; 3] = std::array::from_fn(|_| Cost::default());
    for cut in 0..=LEN {
        let ids = recover(&history[..cut], &inputs, cut, fold, &mut replay)?;
        if ids
            != if cut == 0 {
                ALL
            } else {
                reference[cut - 1].after
            }
        {
            return Err("wrong restored survivors");
        }
        for (policy, cost) in JOINT.into_iter().zip(&mut cold) {
            let mut session = Session::new(ids, policy, fold);
            for (record, expected) in history[cut..].iter().zip(&reference[cut..]) {
                if session.event(record.q, || record.label, cost)? != *expected {
                    return Err("resumed prediction mismatch");
                }
            }
            if session.ids != 1 << task {
                return Err("wrong final identity");
            }
        }
    }
    for (phase, c) in ["Reference", "Recover", "Full", "One", "Two"]
        .into_iter()
        .zip([&baseline, &replay, &cold[0], &cold[1], &cold[2]])
    {
        println!(
            "{task},{order:?},{n},{phase},{},{},{},{},{},{},{}",
            c.builds, c.ticks, c.tensors, c.built, c.peak, c.invalidated, c.replaced
        );
    }
    Ok(())
}

pub(super) fn resume() -> Checked<()> {
    let fold = Fold::checked()?;
    println!("task,order,permutation,phase,builds,ticks,tensors,built_units,peak_units,invalidated,replaced");
    for task in 0..81 {
        for order in [Order::Blocked, Order::Striped] {
            for n in 0..ORDERS.len() {
                check(task, order, n, fold)?;
            }
        }
    }
    Ok(())
}

// Include setup in timing. Each policy must see precisely the same
// original logical votes, even if its physical graph is smaller.
pub(super) fn measure(name: &str) -> Checked<()> {
    let policy = match name {
        "Full" => Full,
        "One" => One,
        "Two" => Two,
        _ => return Err("unknown plan policy"),
    };
    let fold = Fold::checked()?;
    let mut trace = blake3::Hasher::new();
    for task in 0..81 {
        for order in [Order::Blocked, Order::Striped] {
            for perm in ORDERS {
                let report = episode(task, &schedule(order, perm), policy, fold)?;
                trace.update(report.hash.finalize().as_bytes());
            }
        }
    }
    println!("{}", trace.finalize());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folding_is_local_even_when_logical_votes_coincide() {
        let fold = Fold::checked().unwrap();
        let mut compact = Fork::build(ALL, Some(fold)).unwrap();
        assert_eq!(compact.size, 55);
        assert!(compact.step(16, 31).is_err());
        assert!(compact.step(0, 15).is_err());
        assert!(Fork::build(0, None).is_err());
        assert!(Fork::build(ALL + 1, None).is_err());
        let mut live = Session::new(ALL, Two, fold);
        let d = live
            .event(Query { b: 2, index: 0 }, || None, &mut Cost::default())
            .unwrap();
        assert_eq!((d.answer, d.known, d.after), (None, 0, ALL));
    }

    #[test]
    fn replay_validates_chronology_but_cannot_authenticate_a_consistent_change() {
        let fold = Fold::checked().unwrap();
        let inputs = schedule(Order::Blocked, [0, 2, 1]);
        let valid = inputs.map(|q| Observation {
            q,
            label: q.reply(27),
        });
        let read = |obs: &[Observation], n| recover(obs, &inputs, n, fold, &mut Cost::default());
        assert_eq!(read(&valid[..47], 47), Ok((1 << 27) | (1 << 54)));
        assert_eq!(read(&valid, 48), Ok(1 << 27));
        assert!(read(&valid, 47).is_err());
        let mut bad = valid;
        bad[47].label = inputs[47].reply(54);
        assert_eq!(read(&bad, 48), Ok(1 << 54));
        for (i, label) in [
            (0, None),
            (0, Some(true)),
            (16, Some(false)),
            (16, Some(true)),
        ] {
            bad = valid;
            bad[i].label = label;
            assert!(read(&bad, 48).is_err());
        }
        bad = valid;
        bad.swap(0, 1);
        assert!(read(&bad, 48).is_err());
    }
}
