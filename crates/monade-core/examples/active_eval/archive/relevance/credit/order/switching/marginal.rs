//! Separate local graph sharing from lookup strategy. No local shortlist
//! can replace the missing 63 IDs, even with a unique fit.
use super::*;
use crate::archive::relevance::{
    audit, indices, majority, sources, teacher, Mode, Trial, FULL, ORIGINAL,
};

#[derive(Default)]
struct Totals {
    visits: usize,
    image_bytes: usize,
    archive_calls: usize,
    syntax_calls: usize,
    unchanged: [usize; 3],
    cases: usize,
    incomplete: usize,
    dominated: usize,
}

fn compare(full: &Panel, archive: &Panel, syntax: &Panel, totals: &mut Totals) -> Checked<()> {
    let ids = archive.ids;
    if ids.count_ones() != 18
        || syntax.ids != ids
        || archive.columns != syntax.columns
        || indices(ids).any(|i| full.columns[i] != archive.columns[i])
    {
        return Err("unmatched marginal support or binding");
    }
    let arms = [
        Engine::new(archive, false)?,
        Engine::new(archive, true)?,
        Engine::new(syntax, false)?,
        Engine::new(syntax, true)?,
    ];
    let oracle = Engine::new(full, false)?;
    for seed in 4096..4224 {
        let seen = cut(seed);
        for y in (0..81).map(teacher).chain((0..9).map(majority)) {
            let obs = observe(seen, y);
            let expected = oracle.answer(Query { support: FULL, obs })?;
            let local = Query { support: ids, obs };
            let reference = arms[0].answer(local)?;
            let outside = obs.fit(&full.columns, FULL & !ids);
            if reference.0 | outside != expected.0 {
                return Err("incomplete marginal fallback");
            }
            // Outside scan and final vote are identical across the four
            // policies, shared in this audit and charged to each policy.
            for arm in &arms[1..] {
                if arm.answer(local)? != reference {
                    return Err("marginal local result mismatch");
                }
            }
            if vote(&full.columns, reference.0 | outside) != expected.1 {
                return Err("marginal vote mismatch");
            }
            totals.cases += 1;
            totals.incomplete += usize::from(reference.0 != expected.0);
        }
    }
    Ok(())
}

fn bank(table: &crate::archive::Columns, a: usize, b: usize, totals: &mut Totals) -> Checked<()> {
    let mut trial = Trial::pair(table, sources(a, 2), sources(b, 2))?;
    let mask = (1 << a) | (1 << b);
    let mut first: Option<([u8; 9], [u32; 81])> = None;
    for layout in [A, B, A] {
        if first.is_some() {
            trial.cycle(table, |dormant| {
                if dormant != 0 {
                    return Err("still active in sleep");
                }
                Ok(())
            })?;
        }
        if trial.mask() != mask {
            return Err("changed evidence on wake");
        }
        let full = layout.build()?;
        let archive = bound(trial.mask(), false, layout == B)?;
        let syntax = bound(mask, true, layout == B)?;
        if let Some((prefix, columns)) = &first {
            if layout == B {
                let kept = [a, b]
                    .into_iter()
                    .filter(|&p| archive.prefix_bits[p] == prefix[p])
                    .count();
                totals.unchanged[kept] += 1;
            } else if archive.columns != *columns || archive.prefix_bits != *prefix {
                return Err("A failed to return");
            }
        } else {
            first = Some((archive.prefix_bits, archive.columns));
        }
        compare(&full, &archive, &syntax, totals)?;
        totals.visits += 1;
        totals.image_bytes += trial.bytes();
        totals.archive_calls += 243 * archive.units;
        totals.syntax_calls += 243 * syntax.units;
        totals.dominated += usize::from(archive.units >= syntax.units && trial.bytes() > 0);
    }
    Ok(())
}

pub(crate) fn run() -> Checked<()> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let mut totals = Totals::default();
    for a in 0..9 {
        for b in a + 1..9 {
            bank(&table, a, b, &mut totals)?;
        }
    }
    let [none, one, both] = totals.unchanged;
    println!("visits,cases,incomplete_local,archive_calls,syntax_calls,image_byte_sum,dominated,keep0,keep1,keep2");
    println!(
        "{},{},{},{},{},{},{},{none},{one},{both}",
        totals.visits,
        totals.cases,
        totals.incomplete,
        totals.archive_calls,
        totals.syntax_calls,
        totals.image_bytes,
        totals.dominated
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sharing_and_binding_are_different_controls() {
        let table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
        let mut totals = Totals::default();
        for (a, b) in [(0, 1), (0, 4), (1, 2)] {
            bank(&table, a, b, &mut totals).unwrap();
        }
        assert_eq!(totals.unchanged, [1, 1, 1]);
        assert_eq!(totals.visits, 9);
        assert_eq!(totals.dominated, 9);
        assert_eq!(totals.cases, 9 * 128 * 90);
        assert_eq!(totals.archive_calls - totals.syntax_calls, 6 * 243);
        assert!(totals.incomplete > 0);
    }
}
