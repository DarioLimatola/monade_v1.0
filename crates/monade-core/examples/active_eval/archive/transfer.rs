//! Exact eight-label cut census. Frozen source contexts give a conditional
//! prior. Neither the archived evidence nor the target ID enters fitting.
use super::store::{Bank, Change};
use super::{audit, sources, truth, Checked, Columns, Mode, ALL, MOVED, ORIGINAL};

const FULL: u32 = (1 << 27) - 1;

struct Frozen {
    support: u32,
    columns: Columns,
}

fn freeze(table: &Columns, p: usize, omitted: usize) -> Checked<Frozen> {
    let bank = Bank::default().changed(table, Change::Admit(sources(p, omitted)))?;
    bank.health(table)?;
    let mask = bank.mask();
    let route = audit(mask, Mode::Archive(mask), MOVED)?;
    let syntax = audit(mask, Mode::Syntax, MOVED)?;
    if mask.count_ones() != 1 || route.columns != syntax.columns || route.units != syntax.units {
        return Err("unmatched prefix control");
    }
    Ok(Frozen {
        support: 7 << (3 * mask.trailing_zeros()),
        columns: route.columns,
    })
}

fn fit(columns: &Columns, mut allowed: u32, seen: u16, observed: u16) -> u32 {
    let mut ids = 0;
    while allowed != 0 {
        let i = allowed.trailing_zeros() as usize;
        allowed &= allowed - 1;
        if columns[i] & seen == observed {
            ids |= 1 << i
        }
    }
    ids
}

fn predict(columns: &Columns, mut ids: u32) -> (u16, u16) {
    if ids == 0 {
        return (0, 0);
    }
    let (mut yes, mut no) = (u16::MAX, u16::MAX);
    while ids != 0 {
        let c = columns[ids.trailing_zeros() as usize];
        yes &= c;
        no &= !c;
        ids &= ids - 1;
    }
    (yes | no, yes)
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct Counts {
    fits: [u32; 3],
    correct: u32,
    wrong: u32,
    abstain: u32,
    unsafe_cases: u32,
}
impl Counts {
    fn score(&mut self, columns: &Columns, ids: u32, seen: u16, target: u16) {
        let (known, yes) = predict(columns, ids);
        let held = known & !seen;
        let errors = (yes ^ target) & held;
        self.fits[ids.count_ones().min(2) as usize] += 1;
        self.wrong += errors.count_ones();
        self.unsafe_cases += u32::from(errors != 0);
        self.correct += (held & !errors).count_ones();
        self.abstain += (!known & !seen).count_ones();
    }
    fn print(self, name: &str) {
        let [empty, single, many] = self.fits;
        println!(
            "{name},{empty},{single},{many},{},{},{},{}",
            self.correct, self.wrong, self.abstain, self.unsafe_cases
        );
    }
}

fn experiment() -> Checked<[Counts; 10]> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let full = audit(ALL, Mode::Syntax, MOVED)?.columns;
    if table != full {
        return Err("unrestricted mismatch");
    }
    let mut contexts = Vec::with_capacity(9);
    for p in 0..9 {
        // Fix AND/OR sources and permit every target, including repeats.
        let fixed = freeze(&table, p, 2)?;
        for omitted in 0..3 {
            let [a, b] = sources(p, omitted);
            if a.column() ^ b.column() != truth(3 * p + omitted) {
                return Err("missing-wrapper control");
            }
            if omitted != 2 {
                let other = freeze(&table, p, omitted)?;
                if other.support != fixed.support || other.columns != fixed.columns {
                    return Err("source pair leaked");
                }
            }
        }
        contexts.push(fixed);
    }

    let mut totals = [Counts::default(); 10];
    let [base, prior, repeated, novel, cyclic, foreign, empty_retry, shift_base, shift_prior, verified] =
        &mut totals;
    for (p, context) in contexts.iter().enumerate() {
        for k in 0..3 {
            let target = truth(3 * p + k);
            // Silent b/c exchange on the six off-family XOR tasks.
            let shifted = (k == 2 && p / 3 != p % 3).then(|| {
                (0..16).fold(0u16, |v, r| {
                    let j = (r & 9) | ((r & 2) << 1) | ((r & 4) >> 1);
                    v | ((target >> j) & 1) << r
                })
            });
            for seen in (0..=u16::MAX).filter(|m| m.count_ones() == 8) {
                let observed = target & seen;
                let ids = fit(&full, FULL, seen, observed);
                let local = fit(&context.columns, context.support, seen, observed);
                base.score(&full, ids, seen, target);
                prior.score(&context.columns, local, seen, target);
                (if k == 2 { &mut *novel } else { &mut *repeated }).score(
                    &context.columns,
                    local,
                    seen,
                    target,
                );
                for (other, c) in contexts.iter().enumerate() {
                    if other == p {
                        continue;
                    }
                    let restricted = fit(&c.columns, c.support, seen, observed);
                    foreign.score(&c.columns, restricted, seen, target);
                    if other == (p + 1) % 9 {
                        cyclic.score(&c.columns, restricted, seen, target);
                        empty_retry.score(
                            &full,
                            if restricted == 0 { ids } else { restricted },
                            seen,
                            target,
                        );
                        // Recheck excluded programs before allowing a decision.
                        let excluded = fit(&full, FULL & !c.support, seen, observed);
                        verified.score(&full, restricted | excluded, seen, target);
                    }
                }
                if let Some(y) = shifted {
                    shift_base.score(&full, fit(&full, FULL, seen, y & seen), seen, y);
                    shift_prior.score(
                        &context.columns,
                        fit(&context.columns, context.support, seen, y & seen),
                        seen,
                        y,
                    );
                }
            }
        }
    }
    Ok(totals)
}

pub(crate) fn census() -> Checked<()> {
    let results = experiment()?;
    println!("route,empty,single,many,correct,wrong,abstain,cuts_with_error");
    for (name, row) in [
        "full",
        "same_prefix",
        "repeat",
        "novel",
        "cyclic",
        "foreign_all",
        "cyclic_empty_retry",
        "swap_full",
        "swap_prefix",
        "cyclic_full_check",
    ]
    .into_iter()
    .zip(results)
    {
        row.print(name);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counterexamples_survive_perfect_fit() {
        let t = audit(ALL, Mode::Expanded, MOVED).unwrap().columns;
        for (p, seen, wrong) in [(0, 0x8787, 8), (2, 0x0f0f, 2)] {
            let target = truth(5);
            let restricted = fit(&t, 7 << (3 * p), seen, target & seen);
            assert_eq!(restricted.count_ones(), 1);
            let (known, vote) = predict(&t, restricted);
            assert_eq!(known, u16::MAX);
            assert_eq!(((vote ^ target) & !seen).count_ones(), wrong);
            assert_eq!(fit(&t, FULL, seen, target & seen) & restricted, restricted);
        }
        assert_eq!(predict(&t, 0), (0, 0));
    }
    #[test]
    fn independent_cut_counts() {
        let [full, prior, repeat, novel, cyclic, foreign, retry, shift, local, checked] =
            experiment().unwrap();
        assert_eq!(full, checked);
        assert_eq!(full.fits, [0, 160959, 186531]);
        assert_eq!(
            (full.correct, full.wrong, full.abstain),
            (2287468, 0, 492452)
        );
        assert_eq!(prior.fits, [0, 322614, 24876]);
        assert_eq!(
            (prior.correct, prior.wrong, prior.abstain),
            (2732976, 0, 46944)
        );
        assert_eq!(repeat.correct + novel.correct, prior.correct);
        assert_eq!((novel.fits[1], novel.correct), (103401, 903240));
        assert_eq!(cyclic.fits, [311338, 35239, 913]);
        assert_eq!((cyclic.wrong, retry.wrong), (81847, 81847));
        assert_eq!((foreign.fits[1], foreign.wrong), (257106, 606877));
        assert_eq!((shift.wrong, local.wrong), (41031, 14075));
    }
}
