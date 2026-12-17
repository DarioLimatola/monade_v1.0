//! A small network of whole numbers beside the contexts (experimental, off by default).
//!
//! The contexts of [`crate::mixer`] remember; this network generalises: words used alike get
//! alike vectors. It gives the mixer one more opinion on every binary decision of a known unit.
//!
//! - **What it reads:** the last [`WINDOW`] words, the last unit, and up to eight
//!   [`Thoughts`]: informative words kept in mind after they leave the window. Every input is
//!   a vector of [`DIM`] numbers, turned by its place (a permutation, nothing to learn).
//! - **What it says:** one score for each decision on the path of the tag, an inner product
//!   with the vector of that decision: a few tens of products instead of one for every unit.
//!   The thoughts also speak for themselves: how much of their force lies on each side of the
//!   decision goes straight to the mixer (an informative word tends to return).
//! - **How it learns:** the error of every decision corrects the vector of the decision and
//!   goes down to the vectors of the words and of the thoughts that were read.
//!
//! Integers only. Small steps are rounded by chance, from a counter: the same text always
//! makes the same network, so encoder and decoder stay equal. Not saved with the mind yet.

/// The numbers of a vector.
pub const DIM: usize = 64;
/// The words of the window the network reads.
pub const WINDOW: usize = 8;
/// The thoughts kept in mind.
pub const THOUGHTS: usize = 8;

/// Vectors of words and vectors of decisions (each a power of two; ids and paths share them).
const ROWS: usize = 1 << 17;
/// A place of [`Thoughts`] with nothing in it.
const FREE: u32 = u32::MAX;
/// The network beside the contexts ([`crate::mind::Mind::set_net`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reads {
    /// No network.
    #[default]
    Off,
    /// The control: it reads nothing, and learns only how often each decision goes which way.
    Nothing,
    /// It reads the last words.
    Words,
    /// It reads the last words and the thoughts.
    Thoughts,
}

/// The full weight of an input.
const FULL: u8 = 16;
const STATE_SHIFT: u32 = 7;
const STATE_MAX: i32 = 255;
const SCORE_SHIFT: u32 = 12;
/// The learning steps, as shifts (measured with `quick`, 1 MB).
const RATE_DECISIONS: u32 = 13;
const RATE_WORDS: u32 = 15;

/// Up to eight units kept in mind, each with a force from 1 to 255.
///
/// A unit enters if it is informative enough, grows when it returns, fades at every word and
/// gives its place to a more informative one.
///
/// ```
/// use monade_core::net::Thoughts;
/// let mut t = Thoughts::default();
/// t.push(7, 200);
/// (0..5).for_each(|_| t.push(1, 0)); // common words: the thought fades, and stays
/// assert!(t.iter().any(|(id, force)| id == 7 && force < 200));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thoughts {
    id: [u32; THOUGHTS],
    force: [u8; THOUGHTS],
}

impl Default for Thoughts {
    fn default() -> Self {
        Thoughts {
            id: [FREE; THOUGHTS],
            force: [0; THOUGHTS],
        }
    }
}

impl Thoughts {
    /// One more word was read: `info` says how informative it is (0: not at all).
    pub fn push(&mut self, id: u32, info: u8) {
        for (i, f) in self.id.iter_mut().zip(&mut self.force) {
            *f -= f.div_ceil(32);
            if *f == 0 {
                *i = FREE;
            }
        }
        if id == FREE || info == 0 {
            return;
        }
        if let Some(k) = self.id.iter().position(|&i| i == id) {
            self.force[k] = self.force[k].saturating_add(info);
            return;
        }
        // The weakest place; a free one has force 0.
        let k = (0..THOUGHTS).min_by_key(|&k| self.force[k]).unwrap_or(0);
        if self.id[k] == FREE || u32::from(self.force[k]) < (u32::from(info) * 5) >> 3 {
            self.id[k] = id;
            self.force[k] = info;
        }
    }

    /// The units in mind and their forces.
    pub fn iter(&self) -> impl Iterator<Item = (u32, u8)> + '_ {
        let all = self.id.iter().copied().zip(self.force.iter().copied());
        all.filter(|&(id, _)| id != FREE)
    }
}

/// One input: a unit, how far its vector is turned, its weight (`0 … 16`) and, for a thought,
/// its force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Input {
    pub(crate) id: u32,
    turn: u8,
    weight: u8,
    pub(crate) force: u8,
}

impl Input {
    /// The word `back` places before the next one.
    pub(crate) fn word(id: u32, back: usize) -> Input {
        Input::new(id, 1 + 7 * back as u8, FULL, 0)
    }
    /// The unit just read, if it was not a word.
    pub(crate) fn tail(id: u32) -> Input {
        Input::new(id, 62, FULL, 0)
    }
    /// A thought, with its share of the force of all.
    pub(crate) fn thought(id: u32, force: u8, all: u32) -> Input {
        let share = (2 * u32::from(FULL) * u32::from(force) / all.max(1)).min(u32::from(FULL));
        Input::new(id, 0, share as u8, force)
    }
    fn new(id: u32, turn: u8, weight: u8, force: u8) -> Input {
        Input {
            id,
            turn,
            weight,
            force,
        }
    }
    /// As the key of a chain of contexts, and back.
    pub(crate) fn key(self) -> u64 {
        let [a, b, c, d] = self.id.to_le_bytes();
        u64::from_le_bytes([a, b, c, d, self.turn, self.weight, self.force, 0])
    }
    pub(crate) fn from_key(key: u64) -> Input {
        let [a, b, c, d, turn, weight, force, _] = key.to_le_bytes();
        Input::new(u32::from_le_bytes([a, b, c, d]), turn, weight, force)
    }
    /// The place of its vector.
    fn start(self) -> usize {
        (self.id.wrapping_mul(0x9E37_79B1) >> (32 - ROWS.trailing_zeros())) as usize * DIM
    }
}

/// What the network makes of its inputs, before any decision. The first number is a constant:
/// what a decision is worth whatever was read.
pub(crate) type State = [i16; DIM];

/// Chance for the roundings, read from a moving place.
static NOISE: [u16; 4096 + DIM] = {
    let mut t = [0u16; 4096 + DIM];
    let mut x = 0x4D6F_6E61_6465_0001u64;
    let mut i = 0;
    while i < t.len() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        t[i] = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 48) as u16;
        i += 1;
    }
    t
};

/// The learned numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Net {
    words: Vec<i16>,
    decisions: Vec<i16>,
    chance: u64,
}

impl Net {
    pub(crate) fn new() -> Net {
        let mut chance = 0x4D6F_6E61_6465_0001u64;
        let words = (0..ROWS * DIM)
            .map(|_| (next(&mut chance) >> 55) as i16 - 256)
            .collect();
        Net {
            words,
            decisions: vec![0; ROWS * DIM],
            chance,
        }
    }

    pub(crate) fn state(&self, inputs: &[Input]) -> State {
        let mut x = [0i32; DIM];
        for i in inputs {
            let v = &self.words[i.start()..][..DIM];
            let (head, tail) = v.split_at(usize::from(i.turn) % DIM);
            let w = i16::from(i.weight);
            let (a, b) = x.split_at_mut(tail.len());
            add(a, tail, w);
            add(b, head, w);
        }
        let mut h = x.map(|x| (x >> STATE_SHIFT).clamp(-STATE_MAX, STATE_MAX) as i16);
        h[0] = STATE_MAX as i16;
        h
    }

    /// The row of the decision after the `bits` bits `prefix` of a tag.
    pub(crate) fn decision(bits: usize, prefix: u64) -> u32 {
        let path = prefix ^ (bits as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        (path.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - ROWS.trailing_zeros())) as u32
    }

    /// The score of a one at a decision (Q8, `-2047 … 2047`).
    pub(crate) fn score(&self, row: u32, h: &State) -> i32 {
        let w = &self.decisions[row as usize * DIM..][..DIM];
        let s: i32 = h
            .iter()
            .zip(w)
            .map(|(&h, &w)| i32::from(h) * i32::from(w))
            .sum();
        (s >> SCORE_SHIFT).clamp(-2047, 2047)
    }

    /// Learns the decisions of one unit: their rows and errors (the bit minus its
    /// probability, Q12).
    pub(crate) fn learn(
        &mut self,
        inputs: &[Input],
        h: &State,
        steps: impl Iterator<Item = (u32, i32)>,
    ) {
        let mut down = [0i32; DIM];
        for (row, err) in steps {
            let err = err as i16;
            let noise = self.noise();
            let w = &mut self.decisions[row as usize * DIM..][..DIM];
            for (((w, &h), down), &c) in w.iter_mut().zip(h).zip(&mut down).zip(noise) {
                *down += (i32::from(err) * i32::from(*w)) >> 4;
                *w = step(*w, i32::from(err) * i32::from(h), RATE_DECISIONS, c);
            }
        }
        for (d, &h) in down.iter_mut().zip(h) {
            // A number held at its limit is not pushed further out.
            if i32::from(h).abs() == STATE_MAX && (*d > 0) == (h > 0) {
                *d = 0;
            }
        }
        for i in inputs {
            let weight = i32::from(i.weight);
            let noise = self.noise();
            let v = &mut self.words[i.start()..][..DIM];
            let (head, tail) = v.split_at_mut(usize::from(i.turn) % DIM);
            let (a, b) = down.split_at(tail.len());
            let (na, nb) = noise.split_at(tail.len());
            for (v, d, n) in [(tail, a, na), (head, b, nb)] {
                for ((v, &d), &c) in v.iter_mut().zip(d).zip(n) {
                    *v = step(*v, (d >> 4) * weight, RATE_WORDS, c);
                }
            }
        }
    }

    fn noise(&mut self) -> &'static [u16] {
        &NOISE[(next(&mut self.chance) >> 52) as usize..][..DIM]
    }
}

fn add(x: &mut [i32], v: &[i16], w: i16) {
    for (x, &v) in x.iter_mut().zip(v) {
        *x += i32::from(v) * i32::from(w);
    }
}

/// `w + push / 2^rate`, rounded by chance: a push too small for a step moves the number
/// sometimes, instead of never.
fn step(w: i16, push: i32, rate: u32, chance: u16) -> i16 {
    let d = (push + (i32::from(chance) & ((1 << rate) - 1))) >> rate;
    (i32::from(w) + d).clamp(-32767, 32767) as i16
}

fn next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thoughts_follow_their_rules() {
        let mut t = Thoughts::default();
        (0..8).for_each(|i| t.push(i, 100));
        assert_eq!(t.iter().count(), 8);
        t.push(90, 20); // not more informative than the weakest
        assert!(t.iter().all(|(id, _)| id != 90));
        t.push(91, 250); // it is: the weakest goes
        assert!(t.iter().any(|(id, _)| id == 91));
        assert!(t.iter().all(|(id, _)| id != 0));
        let before = t.iter().find(|x| x.0 == 7).unwrap().1;
        t.push(7, 60); // it returns: stronger
        assert!(t.iter().find(|x| x.0 == 7).unwrap().1 > before);
        (0..400).for_each(|_| t.push(FREE, 0));
        assert_eq!(t.iter().count(), 0);
    }

    #[test]
    fn an_input_is_its_key() {
        for i in [
            Input::word(9, 7),
            Input::tail(3),
            Input::thought(8, 40, 100),
        ] {
            assert_eq!(Input::from_key(i.key()), i);
            assert!(i.start() < ROWS * DIM && usize::from(i.turn) < DIM);
        }
    }

    /// The error goes down: two words that were only ever followed alike end up alike, so what
    /// is then learned after one is expected after the other.
    #[test]
    fn what_is_learned_for_one_word_serves_a_like_one() {
        let mut n = Net::new();
        let teach = |n: &mut Net, w: u32, row: u32, y: i32| {
            let x = [Input::word(w, 0)];
            let h = n.state(&x);
            let err = (y << 12) - crate::mixer::squash(n.score(row, &h));
            n.learn(&x, &h, std::iter::once((row, err)));
        };
        for i in 0..3000u32 {
            // Words 1 and 2 share ten habits, 3 and 4 have the opposite ones.
            let row = 10 + i % 10;
            let y = (i / 10 % 2) as i32;
            let _ = y;
            for (w, y) in [(1, 1), (2, 1), (3, 0), (4, 0)] {
                teach(&mut n, w, row, y);
            }
        }
        for _ in 0..60 {
            teach(&mut n, 1, 99, 1);
            teach(&mut n, 3, 99, 0);
        }
        let says = |w| n.score(99, &n.state(&[Input::word(w, 0)]));
        assert!(says(2) > 100 && says(4) < -100, "{} {}", says(2), says(4));
    }
}
