//! Private P9 experiment. Nothing here changes the codec or the checkpoint ABI.
use super::Checked;
use monade_core::mix::mix64;
#[path = "archive/graph.rs"]
mod graph;
#[path = "archive/relevance.rs"]
pub(super) mod relevance;
#[path = "archive/store.rs"]
pub(super) mod store;
#[path = "archive/transfer.rs"]
mod transfer;
use graph::{audit, truth, Columns, Mode, ALL, MOVED, ORIGINAL};
pub(super) use transfer::{census, shadow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trace {
    seed: u64,
    replies: u16,
}

fn order(seed: u64) -> [usize; 16] {
    let mut rows = std::array::from_fn(|i| i);
    rows.sort_unstable_by_key(|&i| (mix64(seed ^ i as u64), i));
    rows
}

impl Trace {
    fn record(seed: u64, column: u16) -> Self {
        let replies = order(seed)
            .into_iter()
            .enumerate()
            .fold(0, |v, (i, r)| v | ((column >> r & 1) << i));
        Self { seed, replies }
    }
    fn column(self) -> u16 {
        order(self.seed)
            .into_iter()
            .enumerate()
            .fold(0, |v, (i, r)| v | ((self.replies >> i & 1) << r))
    }
}

type Evidence = [Trace; 2];

fn sources(p: usize, omitted: usize) -> Evidence {
    // Teacher fixture only. Seeds do not encode task or wrapper identity.
    std::array::from_fn(|i| {
        Trace::record(
            11 + 18 * i as u64,
            truth(3 * p + i + usize::from(i >= omitted)),
        )
    })
}

fn discover(table: &Columns, e: Evidence) -> Checked<usize> {
    if e[0].seed >= e[1].seed {
        return Err("noncanonical source order");
    }
    let fit = |t: Trace| {
        let col = t.column();
        let mut ids = table.iter().enumerate().filter(|(_, v)| **v == col);
        let id = ids.next().ok_or("unfitted source")?.0;
        if ids.next().is_some() {
            return Err("ambiguous source");
        }
        Ok(id)
    };
    let (a, b) = (fit(e[0])?, fit(e[1])?);
    if a == b || a / 3 != b / 3 {
        return Err("no repeated distinct prefix");
    }
    Ok(a / 3)
}

pub(super) fn health() -> Checked<()> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    println!("layout,mode,units,rows,tensor8_calls");
    for layout in [ORIGINAL, MOVED] {
        let mut active = 0;
        for p in 0..9 {
            for omitted in 0..3 {
                active |= 1 << discover(&table, sources(p, omitted))?;
            }
        }
        if active != ALL {
            return Err("incomplete discovery");
        }
        // All nine at once is a sharing ceiling, outside the two-slot budget.
        for mode in [
            Mode::Expanded,
            Mode::Syntax,
            Mode::Archive(1),
            Mode::Archive(3),
            Mode::Archive(active),
        ] {
            let graph = audit(ALL, mode, layout)?;
            if graph.columns != table {
                return Err("binding mismatch");
            }
            println!(
                "{:x}{:x}{:x}{:x},{mode:?},{},81,{}",
                layout[0],
                layout[1],
                layout[2],
                layout[3],
                graph.units,
                graph.units * 81
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_masked_and_remapped() {
        health().unwrap();
        assert!(audit(ALL, Mode::Syntax, [1, 1, 2, 3]).is_err());
        assert!(audit(ALL, Mode::Expanded, [1, 8, 2, 3]).is_err());
        for (mode, n) in [
            (Mode::Expanded, 81),
            (Mode::Syntax, 39),
            (Mode::Archive(3), 73),
        ] {
            let a = audit(ALL, mode, MOVED).unwrap();
            assert_eq!(a.units, n);
            assert_eq!(a.columns, std::array::from_fn(truth));
        }
    }
    #[test]
    fn no_replay_or_conflicting_sources() {
        let mut t = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
        let [a, b] = sources(0, 2);
        for bad in [
            [a, a],
            [b, a],
            [a, Trace::record(29, a.column())],
            [a, sources(1, 2)[1]],
            [a, Trace::record(29, 0)],
        ] {
            assert!(discover(&t, bad).is_err());
        }
        t[26] = a.column();
        assert!(discover(&t, [a, b]).is_err());
    }
}
