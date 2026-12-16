//! Development-only paired utility in a two-entry archive. Fitting never
//! receives a teacher identity, a split label or a sampling seed.
use super::{
    audit, build, cut, group, majority, sources, teacher, vote, Checked, Mode, Observations, Panel,
    Score, Trial, Vote, ALL, FULL, ORIGINAL,
};
#[path = "credit/journal.rs"]
mod journal;
use journal::{Journal, Protocol};

type Choice = Option<usize>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decision {
    ids: u128,
    vote: Vote,
    local: bool,
}

fn predict(full: &Panel, bank: &Panel, active: u16, choice: Choice, obs: Observations) -> Decision {
    let local = choice
        .filter(|&p| p < 9 && active >> p & 1 != 0)
        .map_or(0, |p| obs.fit(&bank.columns, bank.ids & group(p)));
    if local != 0 {
        Decision {
            ids: local,
            vote: vote(&bank.columns, local),
            local: true,
        }
    } else {
        let checked = choice
            .filter(|&p| p < 9 && active >> p & 1 != 0)
            .map_or(0, |p| bank.ids & group(p));
        let ids = obs.fit(&full.columns, FULL & !checked);
        Decision {
            ids,
            vote: vote(&full.columns, ids),
            local: false,
        }
    }
}

struct Experiment<'a> {
    keys: [usize; 2],
    full: &'a Panel,
    bank: Panel,
    syntax: Panel,
}

impl Experiment<'_> {
    fn decide(&self, mask: u16, choice: Choice, obs: Observations) -> Checked<Decision> {
        let decision = predict(self.full, &self.bank, mask, choice, obs);
        if decision != predict(self.full, &self.syntax, mask, choice, obs) {
            return Err("transient mismatch");
        }
        Ok(decision)
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct Credit {
    points: [i32; 2],
    counts: [u8; 2],
}

fn unique<T: Ord + Default>(keys: [usize; 2], values: [T; 2]) -> Choice {
    if values[0] == values[1] {
        return None;
    }
    let best = usize::from(values[1] > values[0]);
    (values[best] > T::default()).then_some(keys[best])
}

fn utility(v: Vote, seen: u32, target: u32) -> i32 {
    let held = v.known & !seen;
    let wrong = (held & (v.yes ^ target)).count_ones();
    held.count_ones() as i32 - 5 * wrong as i32
}

impl Credit {
    // Feedback is applied only after the baseline and both alternatives
    // have committed their predictions for this episode.
    fn update(&mut self, exp: &Experiment, obs: Observations, truth: u32) -> Checked<()> {
        let baseline = exp.decide(0, None, obs)?;
        let [a, b] = exp.keys;
        let options = [
            exp.decide(ALL, Some(a), obs)?,
            exp.decide(ALL, Some(b), obs)?,
        ];
        let verified = Observations {
            seen: u32::MAX,
            yes: truth,
        }
        .fit(&exp.full.columns, FULL);
        if verified.count_ones() != 1 || truth & obs.seen != obs.yes {
            return Err("invalid feedback");
        }
        for (i, key) in exp.keys.into_iter().enumerate() {
            self.counts[i] += u8::from(verified & group(key) != 0);
            let gain =
                utility(options[i].vote, obs.seen, truth) - utility(baseline.vote, obs.seen, truth);
            self.points[i] = self.points[i].checked_add(gain).ok_or("credit overflow")?;
        }
        Ok(())
    }
}

#[path = "credit/census.rs"]
mod census;
pub(crate) use census::run;
