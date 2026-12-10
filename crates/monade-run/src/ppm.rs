//! The Skeptic's baseline: a plain PPM over the same units and the same contexts as
//! the mind, without its structure — counts instead of scores, no limit of 8 links,
//! no penalty, no sleep, no scars. If the mind does not beat it, scores and sleep
//! add nothing (council 21).

use monade_core::mind::{context_key, units, Spelling, MAX_ORDER};
use monade_core::mix::{cost_q16, fixed_map, FixedMap};

/// The baseline model.
pub struct Ppm {
    index: FixedMap<String, u32>,
    counts: Vec<u64>,
    total: u64,
    marks: Vec<u32>,
    generation: u32,
    contexts: FixedMap<u64, Vec<(u32, u32)>>,
    spelling: Spelling,
    history: Vec<u32>,
}

impl Default for Ppm {
    fn default() -> Self {
        Ppm::new()
    }
}

impl Ppm {
    /// A new, empty model.
    pub fn new() -> Ppm {
        Ppm {
            index: fixed_map(),
            counts: Vec::new(),
            total: 0,
            marks: Vec::new(),
            generation: 0,
            contexts: fixed_map(),
            spelling: Spelling::new(),
            history: Vec::new(),
        }
    }

    /// Reads a text (prequential); returns the code length in Q16 bits.
    pub fn read(&mut self, text: &str) -> u64 {
        let mut cost = 0;
        for u in units(text) {
            cost += self.step(u);
        }
        cost
    }

    fn step(&mut self, unit: &str) -> u64 {
        let id = self.index.get(unit).copied();
        let top = self.history.len().min(MAX_ORDER);
        let mut storage = [0; MAX_ORDER];
        let keys = &mut storage[..top];
        for (slot, order) in keys.iter_mut().zip((1..=top).rev()) {
            *slot = context_key(&self.history, order);
        }
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.marks.fill(0);
            self.generation = 1;
        }
        let mut cost = 0;
        let mut excluded_count = 0;
        let mut excluded_total = 0;
        let mut found = false;
        for key in keys.iter() {
            let Some(ctx) = self.contexts.get(key) else {
                continue;
            };
            let (mut t, mut d, mut c) = (0u64, 0u64, None);
            for &(lid, n) in ctx {
                if self.marks[lid as usize] == self.generation {
                    continue;
                }
                t += u64::from(n);
                d += 1;
                if Some(lid) == id {
                    c = Some(u64::from(n));
                }
            }
            if d == 0 {
                continue;
            }
            if let Some(c) = c {
                cost += cost_q16(c, t + d);
                found = true;
                break;
            }
            cost += cost_q16(d, t + d);
            for &(lid, _) in ctx {
                let mark = &mut self.marks[lid as usize];
                if *mark != self.generation {
                    *mark = self.generation;
                    excluded_count += 1;
                    excluded_total += self.counts[lid as usize];
                }
            }
        }
        if !found {
            let t = self.total - excluded_total;
            let d = self.counts.len() as u64 - excluded_count;
            match id {
                Some(i) => cost += cost_q16(self.counts[i as usize], t + d),
                None => {
                    if d > 0 {
                        cost += cost_q16(d, t + d);
                    }
                    cost += self.spelling.spell_cost(unit);
                }
            }
        }
        let id = id.unwrap_or_else(|| {
            let i = self.counts.len() as u32;
            self.counts.push(0);
            self.marks.push(0);
            self.index.insert(unit.to_string(), i);
            i
        });
        self.counts[id as usize] += 1;
        self.total += 1;
        for &key in keys.iter() {
            let ctx = self.contexts.entry(key).or_default();
            match ctx.binary_search_by_key(&id, |&(lid, _)| lid) {
                Ok(k) => ctx[k].1 = ctx[k].1.saturating_add(1),
                Err(k) => ctx.insert(k, (id, 1)),
            }
        }
        self.history.push(id);
        if self.history.len() > MAX_ORDER {
            self.history.remove(0);
        }
        cost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Scalar oracle: union context IDs with a set and compute order zero directly
    // from the surviving vocabulary. Keep a separate adaptive spelling state.
    fn scalar_cost(p: &Ppm, unit: &str, spelling: &mut Spelling) -> u64 {
        let id = p.index.get(unit);
        let mut excluded = std::collections::BTreeSet::new();
        let mut cost = 0;
        for order in (1..=p.history.len()).rev() {
            let Some(context) = p.contexts.get(&context_key(&p.history, order)) else {
                continue;
            };
            let remaining: Vec<_> = context
                .iter()
                .filter(|(i, _)| !excluded.contains(i))
                .collect();
            let distinct = remaining.len() as u64;
            if distinct == 0 {
                continue;
            }
            let denominator = distinct + remaining.iter().map(|(_, n)| u64::from(*n)).sum::<u64>();
            if let Some((_, n)) = remaining.iter().find(|(i, _)| Some(i) == id) {
                return cost + cost_q16(u64::from(*n), denominator);
            }
            cost += cost_q16(distinct, denominator);
            excluded.extend(remaining.into_iter().map(|(i, _)| *i));
        }
        let remaining: Vec<_> = p
            .counts
            .iter()
            .enumerate()
            .filter(|(i, _)| !excluded.contains(&(*i as u32)))
            .collect();
        let distinct = remaining.len() as u64;
        let denominator = distinct + remaining.iter().map(|(_, n)| **n).sum::<u64>();
        if let Some(&i) = id {
            cost + cost_q16(p.counts[i as usize], denominator)
        } else {
            if distinct > 0 {
                cost += cost_q16(distinct, denominator);
            }
            cost + spelling.spell_cost(unit)
        }
    }

    #[test]
    fn generation_marks_match_set_union_across_wrap() {
        let mut p = Ppm::new();
        let mut spelling = Spelling::new();
        let mut state = 17u32;
        for step in 0..2000 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            // Common overlapping contexts interleave with a growing vocabulary.
            let symbol = if step % 4 == 0 {
                state >> 24
            } else {
                (state >> 16) % 4
            };
            let unit = symbol.to_string();
            if step == 1000 {
                p.generation = u32::MAX;
            }
            let expected = scalar_cost(&p, &unit, &mut spelling);
            assert_eq!(p.step(&unit), expected, "step {step}");
        }
    }

    #[test]
    fn repetition_is_cheaper() {
        let mut p = Ppm::new();
        let t = "la donzelletta vien dalla campagna in sul calar del sole ";
        let a = p.read(t);
        let b = p.read(t);
        assert!(b * 4 < a);
    }
}
