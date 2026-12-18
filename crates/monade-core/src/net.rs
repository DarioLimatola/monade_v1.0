//! A small network of whole numbers beside the contexts (experimental, off by default).
//!
//! The contexts of [`crate::mixer`] remember; this network generalises: words used alike get
//! alike vectors. It gives the mixer one more opinion on every binary decision of a known unit.
//!
//! - **What it reads:** the last [`WINDOW`] words and the last unit. Each is a vector of
//!   [`DIM`] numbers, turned by its place (a permutation, nothing to learn).
//! - **What it says:** one score for each decision on the path of the tag, an inner product
//!   with the vector of that decision: a few tens of products instead of one for every unit.
//! - **How it learns:** the error of every decision corrects the vector of the decision and
//!   goes down to the vectors of the words that were read.
//!
//! - **Attention** ([`Reads::Attention`]): the sum above gives every word the same voice. Here
//!   the last word and the last unit ask, with a vector of their own; every word of the window
//!   answers with a key; [`HEADS`] heads of 8 numbers each share out their voice by how well
//!   key and question agree, and bring the chosen words' values as [`DIM`] more numbers. The
//!   error goes down to values, keys and questions too.
//!
//! Beside it, up to [`THOUGHTS`] [`Thoughts`]: informative words kept in mind after they leave
//! the window. They speak to the mixer directly: how much of their force lies on each side of a
//! decision (an informative word tends to return). As inputs of the network they gave nothing.
//!
//! - **The tree of addresses** ([`Reads::Tree`]): every word of the text read so far is filed in
//!   a [`Finder`], under itself and under the first digits of its address: [`DIGITS`] octal
//!   digits read from its own learned vector (three signs a digit), so that words the network
//!   reads alike share a longer prefix, 1 way out of 8 at every step. After every word the
//!   tree brings back up to [`FOUND`] of the words that followed the same word, then the words
//!   filed nearest to it, earlier in the text. They speak to the mixer as the thoughts do,
//!   stronger the nearer they were found. [`Reads::TreeControl`] is the control: the same tree
//!   on addresses drawn from the id, which mean nothing.
//!
//! Integers only. Small steps are rounded by chance, from a counter: the same text always
//! makes the same network, so encoder and decoder stay equal. Saved with the mind (arena `net`) when it is on.

/// The numbers of a vector.
pub const DIM: usize = 64;
/// The words of the window the network reads.
pub const WINDOW: usize = 8;
/// The thoughts kept in mind.
pub const THOUGHTS: usize = 32;
/// The words brought back by the tree of addresses ([`Reads::Tree`]).
pub const FOUND: usize = 8;
/// The octal digits of an address (3 bits each).
pub const DIGITS: u32 = 8;
/// The levels the tree looks under, the nearest first: the word itself ([`EXACT`]), then the
/// first digits of its address.
const LEVELS: [u32; 3] = [EXACT, 4, 2];
/// The level of the word itself.
const EXACT: u32 = 0;
/// The steps back along one level, at most.
const STEPS: usize = 32;
/// The words of a text the tree files, at most (then it starts again).
const FILED: usize = 1 << 20;

/// Vectors of words and vectors of decisions (each a power of two; ids and paths share them).
const ROWS: usize = 1 << 17;
/// The copies that learn at the same time in bulk teaching ([`Net::teach`]).
pub(crate) const COPIES: usize = 8;
/// The lessons of a round of bulk teaching: then the copies are joined.
pub(crate) const ROUND: usize = COPIES << 15;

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
    /// It reads the last words, and the thoughts speak beside it.
    Thoughts,
    /// As [`Reads::Thoughts`], and the network chooses among the words (attention).
    Attention,
    /// As [`Reads::Attention`], and the words found by the tree of addresses speak beside the
    /// thoughts.
    Tree,
    /// The control of [`Reads::Tree`]: addresses drawn from the id, not learned.
    TreeControl,
}

impl Reads {
    /// Whether the thoughts speak beside the network.
    pub fn thinks(self) -> bool {
        matches!(
            self,
            Reads::Thoughts | Reads::Attention | Reads::Tree | Reads::TreeControl
        )
    }
    /// Whether the network has the attention.
    pub const fn attends(self) -> bool {
        matches!(self, Reads::Attention | Reads::Tree | Reads::TreeControl)
    }
    /// Whether the tree of addresses brings words back.
    pub fn finds(self) -> bool {
        matches!(self, Reads::Tree | Reads::TreeControl)
    }
}

const STATE_SHIFT: u32 = 3;
const STATE_MAX: i32 = 255;
const SCORE_SHIFT: u32 = 12;
/// The learning steps, as shifts (measured with `quick`, 1 MB).
const RATE_DECISIONS: u32 = 13;
const RATE_WORDS: u32 = 11;
/// An error smaller than this (Q12) teaches nothing: the decision was foreseen.
const ERROR_MIN: i32 = 16;

/// The heads of the attention, each on 8 numbers of the vectors.
pub const HEADS: usize = 8;
/// The whole voice of a head (Q12).
const VOICE: u64 = 1 << 12;
/// From the products of key and question to the exponent of a voice (Q8).
const KEY_SHIFT: u32 = 8;
/// Keys and questions stay within this, so that their products fit.
const KEY_MAX: i32 = 4095;
/// From values times voice (Q12) to the numbers of the state.
const VALUE_SHIFT: u32 = 13;
/// The learning steps of keys and questions, and of the places (slower by this shift).
const RATE_KEYS: u32 = 12;
const PLACE_SLOWER: u32 = 3;

/// `exp(-i / 256)`, Q16.
static EXP: [u32; 2560] = {
    let mut t = [0u32; 2560];
    let mut x = 1u64 << 32;
    let mut i = 0;
    while i < t.len() {
        t[i] = (x >> 16) as u32;
        // exp(-1 / 256), Q32.
        x = (x * 4_278_222_805) >> 32;
        i += 1;
    }
    t
};

/// Up to [`THOUGHTS`] units kept in mind, each with a force from 1 to 255.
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

/// The turn of the last unit, if it was not a word.
const TAIL: u8 = 62;

/// One input: a unit and how far its vector is turned, or a thought and its force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Input {
    pub(crate) id: u32,
    turn: u8,
    /// Above 0 only for a thought: it speaks to the mixer, not through the network.
    pub(crate) force: u8,
}

impl Input {
    /// The word `back` places before the next one.
    pub(crate) fn word(id: u32, back: usize) -> Input {
        let turn = 1 + 7 * back as u8;
        Input { id, turn, force: 0 }
    }
    /// How far back the word is (None: not a word of the window).
    fn back(self) -> Option<usize> {
        let word = self.force == 0 && !self.is_tail();
        word.then(|| usize::from(self.turn / 7) % WINDOW)
    }
    fn is_tail(self) -> bool {
        self.force == 0 && self.turn == TAIL
    }
    /// The unit just read, if it was not a word.
    pub(crate) fn tail(id: u32) -> Input {
        Input {
            id,
            turn: TAIL,
            force: 0,
        }
    }
    pub(crate) fn thought(id: u32, force: u8) -> Input {
        Input { id, turn: 0, force }
    }
    /// As the key of a chain of contexts, and back.
    pub(crate) fn key(self) -> u64 {
        u64::from(self.id) | u64::from(self.turn) << 32 | u64::from(self.force) << 40
    }
    pub(crate) fn from_key(key: u64) -> Input {
        Input {
            id: key as u32,
            turn: (key >> 32) as u8,
            force: (key >> 40) as u8,
        }
    }
    /// The row of its vector.
    fn row(self) -> usize {
        (self.id.wrapping_mul(0x9E37_79B1) >> (32 - ROWS.trailing_zeros())) as usize
    }
}

/// The last words and the last unit while a text is read to teach the network.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Recent {
    /// The last words, the last one first ([`FREE`]: none yet).
    words: [u32; WINDOW],
    /// The last unit if it was not a word, else what the window of the mind says then
    /// ([`FREE`]: nothing).
    tail: u32,
}

impl Recent {
    pub(crate) fn new(tail: u32) -> Recent {
        Recent {
            words: [FREE; WINDOW],
            tail,
        }
    }
    pub(crate) fn word(&mut self, id: u32, tail: u32) {
        self.words.rotate_right(1);
        self.words[0] = id;
        self.tail = tail;
    }
    pub(crate) fn other(&mut self, id: u32) {
        self.tail = id;
    }
    /// The inputs of the network, as many as the number says.
    pub(crate) fn inputs(&self) -> ([Input; WINDOW + 1], usize) {
        let mut x = [Input::tail(self.tail); WINDOW + 1];
        let mut n = 0;
        for (back, &id) in self.words.iter().enumerate().filter(|w| *w.1 != FREE) {
            x[n] = Input::word(id, back);
            n += 1;
        }
        if self.tail != FREE {
            x[n] = Input::tail(self.tail);
            n += 1;
        }
        (x, n)
    }
}

/// What the network makes of its inputs, before any decision: the sum of the words, then what
/// the attention chose (not used without it). The first number is a constant: what a decision
/// is worth whatever was read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct State {
    h: [i16; 2 * DIM],
    /// The voice every head gave to every word.
    voice: [[u16; HEADS]; WINDOW],
}

/// Chance for the roundings, read from a moving place.
static NOISE: [u16; 4096 + 2 * DIM] = {
    let mut t = [0u16; 4096 + 2 * DIM];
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

/// Vectors by row.
pub(crate) trait Rows {
    fn row(&self, r: usize) -> &[i16];
    fn row_mut(&mut self, r: usize) -> &mut [i16];
}

/// All the rows, one after the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Grid {
    data: Vec<i16>,
    /// The numbers of a row.
    n: usize,
}

impl Rows for Grid {
    fn row(&self, r: usize) -> &[i16] {
        &self.data[r * self.n..][..self.n]
    }
    fn row_mut(&mut self, r: usize) -> &mut [i16] {
        &mut self.data[r * self.n..][..self.n]
    }
}

/// A copy of a [`Grid`] that holds only the rows it changed.
pub(crate) struct Layer<'a> {
    base: &'a Grid,
    /// Where a row is in `new` ([`FREE`]: not changed).
    place: Vec<u32>,
    new: Changed,
}

/// Changed rows: which, and their numbers.
#[derive(Default)]
struct Changed {
    rows: Vec<u32>,
    data: Vec<i16>,
}

impl<'a> Layer<'a> {
    fn over(base: &'a Grid) -> Layer<'a> {
        Layer {
            base,
            place: vec![FREE; base.data.len() / base.n],
            new: Changed::default(),
        }
    }
}

impl Rows for Layer<'_> {
    fn row(&self, r: usize) -> &[i16] {
        match self.place[r] {
            FREE => self.base.row(r),
            k => &self.new.data[k as usize * self.base.n..][..self.base.n],
        }
    }
    fn row_mut(&mut self, r: usize) -> &mut [i16] {
        if self.place[r] == FREE {
            self.place[r] = self.new.rows.len() as u32;
            self.new.rows.push(r as u32);
            self.new.data.extend_from_slice(self.base.row(r));
        }
        &mut self.new.data[self.place[r] as usize * self.base.n..][..self.base.n]
    }
}

impl Grid {
    /// Every row changed by some copies moves by the mean of the moves of those copies.
    fn join(&mut self, copies: &[&Changed]) {
        let n = self.n;
        let mut place = vec![FREE; self.data.len() / n];
        let (mut rows, mut moves) = (Vec::new(), Vec::<i32>::new());
        for c in copies {
            for (&r, new) in c.rows.iter().zip(c.data.chunks_exact(n)) {
                let k = &mut place[r as usize];
                if *k == FREE {
                    *k = rows.len() as u32;
                    rows.push((r, 0));
                    moves.resize(rows.len() * n, 0);
                }
                rows[*k as usize].1 += 1;
                let sum = &mut moves[*k as usize * n..][..n];
                for ((s, &new), &old) in sum.iter_mut().zip(new).zip(self.row(r as usize)) {
                    *s += i32::from(new) - i32::from(old);
                }
            }
        }
        for ((r, by), sum) in rows.into_iter().zip(moves.chunks_exact(n)) {
            for (x, s) in self.row_mut(r as usize).iter_mut().zip(sum) {
                // A mean of numbers in their limits is in them too.
                *x = (i32::from(*x) + (2 * s + by).div_euclid(2 * by)) as i16;
            }
        }
    }
}

/// The learned numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Net<T = Grid> {
    words: T,
    /// [`DIM`] numbers for each decision, twice as many with the attention.
    decisions: T,
    attention: Option<Attention<T>>,
    chance: u64,
}

/// What the attention learned: a key, a question and a value for each word, and a key for each
/// place of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Attention<T> {
    keys: T,
    questions: T,
    values: T,
    places: T,
}

impl<T: Rows> Attention<T> {
    /// The question of a unit to predict: that of the last word and that of the last unit.
    fn question(&self, inputs: &[Input]) -> [i32; DIM] {
        let mut q = [0i32; DIM];
        for i in askers(inputs) {
            add(&mut q, self.questions.row(i.row()));
        }
        q
    }

    /// Adds what the heads choose to `h`, and says how they chose.
    fn read(&self, inputs: &[Input], h: &mut [i16]) -> [[u16; HEADS]; WINDOW] {
        let q = self.question(inputs);
        let mut score = [[i32::MIN; HEADS]; WINDOW];
        for (i, back) in words(inputs) {
            let k = self.keys.row(i.row());
            let p = self.places.row(back);
            for (e, s) in score[back].iter_mut().enumerate() {
                let sum: i32 = (e * 8..e * 8 + 8)
                    .map(|d| (i32::from(k[d]) + i32::from(p[d])) * q[d])
                    .sum();
                *s = sum >> KEY_SHIFT;
            }
        }
        let mut voice = [[0u16; HEADS]; WINDOW];
        for e in 0..HEADS {
            let top = score.iter().map(|s| s[e]).max().unwrap_or(0);
            let part = |back: usize| match score[back][e] {
                i32::MIN => 0,
                s => u64::from(EXP[((top - s) as usize).min(EXP.len() - 1)]),
            };
            let all: u64 = (0..WINDOW).map(part).sum();
            for (back, v) in voice.iter_mut().enumerate() {
                v[e] = (part(back) * VOICE / all.max(1)) as u16;
            }
        }
        let mut x = [0i32; DIM];
        for (i, back) in words(inputs) {
            let v = self.values.row(i.row());
            for (d, x) in x.iter_mut().enumerate() {
                *x += i32::from(v[d]) * i32::from(voice[back][d / 8]);
            }
        }
        for (h, x) in h.iter_mut().zip(x) {
            *h = (x >> VALUE_SHIFT).clamp(-STATE_MAX, STATE_MAX) as i16;
        }
        voice
    }

    /// The error `down` on what the heads brought goes to the values by their voice, and to
    /// keys and questions by how much better than the rest each word would have served.
    fn learn(
        &mut self,
        inputs: &[Input],
        down: &[i32],
        voice: &[[u16; HEADS]; WINDOW],
        noise: &mut impl FnMut() -> &'static [u16],
    ) {
        let q = self.question(inputs);
        let mut gain = [[0i64; HEADS]; WINDOW];
        for (i, back) in words(inputs) {
            let v = self.values.row(i.row());
            for d in 0..DIM {
                gain[back][d / 8] += i64::from(down[d]) * i64::from(v[d]);
            }
        }
        for e in 0..HEADS {
            let mean: i64 = (0..WINDOW)
                .map(|b| gain[b][e] * i64::from(voice[b][e]))
                .sum::<i64>()
                >> 12;
            for (g, v) in gain.iter_mut().zip(voice) {
                g[e] = ((g[e] - mean) * i64::from(v[e])) >> 20;
            }
        }
        let push = |x: i64, shift: u32| (x >> shift).clamp(-PUSH_MAX, PUSH_MAX) as i32;
        let mut back_to_q = [0i64; DIM];
        for (i, back) in words(inputs) {
            let k = self.keys.row_mut(i.row());
            let p = self.places.row_mut(back);
            let v = self.values.row_mut(i.row());
            let (a, b, c) = (noise(), noise(), noise());
            for d in 0..DIM {
                let g = gain[back][d / 8];
                back_to_q[d] += g * (i64::from(k[d]) + i64::from(p[d]));
                let to_key = push(g * i64::from(q[d]), RATE_KEYS);
                k[d] = key_step(k[d], to_key, a[d]);
                p[d] = key_step(p[d], to_key >> PLACE_SLOWER, b[d]);
                let to_value = i64::from(down[d]) * i64::from(voice[back][d / 8]);
                v[d] = step(v[d], push(to_value, VALUE_SHIFT + 1), RATE_WORDS, c[d]);
            }
        }
        for i in askers(inputs) {
            let n = noise();
            let own = self.questions.row_mut(i.row());
            for d in 0..DIM {
                own[d] = key_step(own[d], push(back_to_q[d], RATE_KEYS), n[d]);
            }
        }
    }
}

/// The last word and the last unit: they ask.
fn askers(inputs: &[Input]) -> impl Iterator<Item = &Input> {
    inputs.iter().filter(|i| i.back() == Some(0) || i.is_tail())
}

/// The words of the window among the inputs, and how far back each is.
fn words(inputs: &[Input]) -> impl Iterator<Item = (&Input, usize)> {
    inputs.iter().filter_map(|i| i.back().map(|b| (i, b)))
}

/// The largest push of one step.
const PUSH_MAX: i64 = 1 << 28;

fn key_step(w: i16, push: i32, chance: u16) -> i16 {
    i32::from(step(w, push, RATE_KEYS, chance)).clamp(-KEY_MAX, KEY_MAX) as i16
}

impl Net {
    pub(crate) fn new(attention: bool) -> Net {
        let mut chance = 0x4D6F_6E61_6465_0001u64;
        let mut some = |rows: usize, shift: u32| -> Grid {
            let data = (0..rows * DIM)
                .map(|_| ((next(&mut chance) >> 55) as i16 - 256) >> shift)
                .collect();
            Grid { data, n: DIM }
        };
        let words = some(ROWS, 0);
        let attention = attention.then(|| Attention {
            keys: some(ROWS, 0),
            questions: some(ROWS, 0),
            values: some(ROWS, 4),
            places: some(WINDOW, 0),
        });
        Net {
            words,
            decisions: Grid {
                data: vec![0; ROWS * Net::width(attention.is_some())],
                n: Net::width(attention.is_some()),
            },
            attention,
            chance,
        }
    }

    /// The numbers of the state a decision looks at.
    const fn width(attention: bool) -> usize {
        if attention {
            2 * DIM
        } else {
            DIM
        }
    }

    /// The row of the decision after the `bits` bits `prefix` of a tag.
    pub(crate) fn decision(bits: usize, prefix: u64) -> u32 {
        let path = prefix ^ (bits as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        (path.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - ROWS.trailing_zeros())) as u32
    }

    /// Bytes of [`Net::write`].
    pub(crate) const fn bytes(attention: bool) -> usize {
        let vectors = ROWS * (DIM + Net::width(attention));
        let more = if attention {
            (3 * ROWS + WINDOW) * DIM
        } else {
            0
        };
        8 + 2 * (vectors + more)
    }

    /// The learned numbers as bytes, little-endian: the chance, the words, the decisions, then
    /// with the attention keys, questions, values and places.
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.chance.to_le_bytes());
        let more = self
            .attention
            .iter()
            .flat_map(|a| [&a.keys, &a.questions, &a.values, &a.places]);
        for v in [&self.words, &self.decisions].into_iter().chain(more) {
            for x in &v.data {
                out.extend_from_slice(&x.to_le_bytes());
            }
        }
    }

    /// The network of [`Net::write`] (None: wrong length, a chance that would stand still, or
    /// a key out of its limits).
    pub(crate) fn read(b: &[u8], attention: bool) -> Option<Net> {
        if b.len() != Net::bytes(attention) {
            return None;
        }
        let (chance, rest) = b.split_first_chunk::<8>()?;
        let chance = u64::from_le_bytes(*chance);
        let mut all = rest
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]));
        let mut next = |rows: usize, n: usize| Grid {
            data: all.by_ref().take(rows * n).collect(),
            n,
        };
        let words = next(ROWS, DIM);
        let decisions = next(ROWS, Net::width(attention));
        let attention = attention.then(|| Attention {
            keys: next(ROWS, DIM),
            questions: next(ROWS, DIM),
            values: next(ROWS, DIM),
            places: next(WINDOW, DIM),
        });
        let within = |v: &Grid| v.data.iter().all(|&x| i32::from(x).abs() <= KEY_MAX);
        let good = attention
            .as_ref()
            .is_none_or(|a| within(&a.keys) && within(&a.questions) && within(&a.places));
        (chance != 0 && good).then_some(Net {
            words,
            decisions,
            attention,
            chance,
        })
    }

    /// Teaches `lessons` by [`COPIES`] copies of the network at the same time, each a part of them
    /// in order, then joins the copies: every row moves by the mean of the copies that moved
    /// it. The number of copies is fixed, so the machine does not change what is learned.
    /// `teach` gives a lesson to a copy.
    pub(crate) fn teach<L: Sync>(
        &mut self,
        lessons: &[L],
        teach: impl Fn(&mut Net<Layer<'_>>, &L) + Sync,
    ) {
        let part = lessons.len().div_ceil(COPIES).max(1);
        let (base, teach) = (&*self, &teach);
        let copies: Vec<[Changed; 6]> = std::thread::scope(|s| {
            let runs: Vec<_> = lessons
                .chunks(part)
                .zip(1u64..)
                .map(|(part, k)| {
                    s.spawn(move || {
                        let mut copy = base.copy(k);
                        part.iter().for_each(|l| teach(&mut copy, l));
                        copy.changed()
                    })
                })
                .collect();
            let done = runs.into_iter().map(|r| match r.join() {
                Ok(c) => c,
                Err(e) => std::panic::resume_unwind(e),
            });
            done.collect()
        });
        next(&mut self.chance);
        let of = |k: usize| copies.iter().map(|c| &c[k]).collect::<Vec<_>>();
        self.words.join(&of(0));
        self.decisions.join(&of(1));
        if let Some(a) = &mut self.attention {
            a.keys.join(&of(2));
            a.questions.join(&of(3));
            a.values.join(&of(4));
            a.places.join(&of(5));
        }
    }

    /// The copy number `k`, with a chance of its own.
    fn copy(&self, k: u64) -> Net<Layer<'_>> {
        Net {
            words: Layer::over(&self.words),
            decisions: Layer::over(&self.decisions),
            attention: self.attention.as_ref().map(|a| Attention {
                keys: Layer::over(&a.keys),
                questions: Layer::over(&a.questions),
                values: Layer::over(&a.values),
                places: Layer::over(&a.places),
            }),
            chance: (self.chance ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1,
        }
    }
}

impl Net<Layer<'_>> {
    fn changed(self) -> [Changed; 6] {
        let mut c = [const { None }; 4];
        if let Some(a) = self.attention {
            c = [a.keys, a.questions, a.values, a.places].map(|l| Some(l.new));
        }
        let [a, b, d, e] = c.map(Option::unwrap_or_default);
        [self.words.new, self.decisions.new, a, b, d, e]
    }
}

impl<T: Rows> Net<T> {
    pub(crate) fn state(&self, inputs: &[Input]) -> State {
        let mut x = [0i32; DIM];
        for i in inputs.iter().filter(|i| i.force == 0) {
            let v = self.words.row(i.row());
            let (head, tail) = v.split_at(usize::from(i.turn) % DIM);
            let (a, b) = x.split_at_mut(tail.len());
            add(a, tail);
            add(b, head);
        }
        let mut s = State {
            h: [0; 2 * DIM],
            voice: [[0; HEADS]; WINDOW],
        };
        for (h, x) in s.h.iter_mut().zip(x) {
            *h = (x >> STATE_SHIFT).clamp(-STATE_MAX, STATE_MAX) as i16;
        }
        s.h[0] = STATE_MAX as i16;
        if let Some(a) = &self.attention {
            s.voice = a.read(inputs, &mut s.h[DIM..]);
        }
        s
    }

    /// The score of a one at a decision (Q8, `-2047 … 2047`).
    pub(crate) fn score(&self, row: u32, h: &State) -> i32 {
        let w = self.decisions.row(row as usize);
        let s: i32 =
            h.h.iter()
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
        let mut down = [0i32; 2 * DIM];
        let mut learned = false;
        for (row, err) in steps {
            if err.abs() < ERROR_MIN {
                continue;
            }
            learned = true;
            let err = err as i16;
            let noise = noise(&mut self.chance);
            let w = self.decisions.row_mut(row as usize);
            for (((w, &h), down), &c) in w.iter_mut().zip(&h.h).zip(&mut down).zip(noise) {
                *down += (i32::from(err) * i32::from(*w)) >> 4;
                *w = step(*w, i32::from(err) * i32::from(h), RATE_DECISIONS, c);
            }
        }
        if !learned {
            return;
        }
        for (d, &h) in down.iter_mut().zip(&h.h) {
            // A number held at its limit is not pushed further out.
            if i32::from(h).abs() == STATE_MAX && (*d > 0) == (h > 0) {
                *d = 0;
            }
        }
        let (down, chosen) = down.split_at(DIM);
        if let Some(a) = &mut self.attention {
            let chance = &mut self.chance;
            a.learn(inputs, chosen, &h.voice, &mut || noise(chance));
        }
        for i in inputs.iter().filter(|i| i.force == 0) {
            let noise = noise(&mut self.chance);
            let v = self.words.row_mut(i.row());
            let (head, tail) = v.split_at_mut(usize::from(i.turn) % DIM);
            let (a, b) = down.split_at(tail.len());
            let (na, nb) = noise[..DIM].split_at(tail.len());
            for (v, d, n) in [(tail, a, na), (head, b, nb)] {
                for ((v, &d), &c) in v.iter_mut().zip(d).zip(n) {
                    *v = step(*v, d >> 4, RATE_WORDS, c);
                }
            }
        }
    }
}

impl<T: Rows> Net<T> {
    /// The address of a word in the tree ([`DIGITS`] octal digits, the first in the lowest
    /// bits): digit `l` is the signs of the numbers `3l`, `3l + 1`, `3l + 2` of its learned
    /// vector. Words the network has learned to read alike share a longer prefix.
    pub(crate) fn address(&self, id: u32) -> u32 {
        let v = self.words.row(Input::word(id, 0).row());
        let signs = v.iter().take(3 * DIGITS as usize).enumerate();
        signs.fold(0, |a, (d, &x)| a | u32::from(x > 0) << d)
    }
}

/// The address of the control ([`Reads::TreeControl`]): drawn from the id.
pub(crate) fn drawn_address(id: u32) -> u32 {
    (u64::from(id).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as u32
}

/// The force of the word found in place `k` ([`Finder::find`]), as that of a thought.
pub(crate) fn found_force(k: usize) -> u8 {
    128 >> k.div_ceil(2)
}

/// The tree of addresses over the words of a text read so far: every word filed under itself
/// and under the prefixes of its address ([`LEVELS`]), each the head of a chain back through
/// the words filed under it. Integers only; what it finds depends on the text and the
/// addresses.
///
/// ```
/// use monade_core::net::{Finder, FOUND};
/// let mut f = Finder::default();
/// // "cat" (10) was followed by "sat" (20); "dog" (11, filed near "cat") comes, then "cat".
/// for (id, address) in [(10, 0o7), (20, 0o2), (30, 0o5), (11, 0o7), (40, 0o3)] {
///     f.file(id, address);
/// }
/// f.file(10, 0o7);
/// // After "cat": what followed "cat" (the word itself first), then what followed "dog".
/// assert_eq!(f.find()[..3], [20, 40, u32::MAX]);
/// assert_eq!(f.find().len(), FOUND);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finder {
    words: Vec<u32>,
    /// For every word filed, the word filed before it at the same place, at every level.
    before: Vec<[u32; LEVELS.len()]>,
    /// The last word filed at a place (the key: level and word or prefix).
    heads: std::collections::HashMap<u64, u32>,
}

impl Finder {
    /// Files the word just read, with its address.
    pub fn file(&mut self, id: u32, address: u32) {
        if self.words.len() >= FILED {
            *self = Finder::default();
        }
        let at = self.words.len() as u32;
        let mut before = [FREE; LEVELS.len()];
        for (l, (&digits, b)) in LEVELS.iter().zip(&mut before).enumerate() {
            let key = match digits {
                EXACT => u64::from(id) | 1 << 40,
                _ => u64::from(address & ((1 << (3 * digits)) - 1)) | (l as u64) << 32,
            };
            *b = self.heads.insert(key, at).unwrap_or(FREE);
        }
        self.words.push(id);
        self.before.push(before);
    }

    /// The words that followed the words filed nearest to the last one: the nearest level
    /// first, the most recent first, each once ([`FREE`]: none).
    pub fn find(&self) -> [u32; FOUND] {
        let mut out = [FREE; FOUND];
        let Some(last) = self.before.last() else {
            return out;
        };
        let mut n = 0;
        for (l, &start) in last.iter().enumerate() {
            let mut at = start;
            for _ in 0..STEPS {
                if at == FREE || n == FOUND {
                    break;
                }
                let next = self.words[at as usize + 1];
                if !out[..n].contains(&next) {
                    out[n] = next;
                    n += 1;
                }
                at = self.before[at as usize][l];
            }
        }
        out
    }
}

fn noise(chance: &mut u64) -> &'static [u16] {
    &NOISE[(next(chance) >> 52) as usize..][..2 * DIM]
}

fn add(x: &mut [i32], v: &[i16]) {
    for (x, &v) in x.iter_mut().zip(v) {
        *x += i32::from(v);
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

    /// The tree: the word itself first, then the words near it, each once and at most
    /// [`STEPS`] back on a level; the addresses are the signs of the learned vectors.
    #[test]
    fn the_tree_finds_what_followed() {
        let mut f = Finder::default();
        for i in 0..100u32 {
            f.file(5, 0o1234_5670);
            f.file(1000 + i, i);
        }
        f.file(5, 0o1234_5670);
        let found = f.find();
        assert_eq!(found[..2], [1099, 1098]);
        assert!(found.iter().all(|&x| x != FREE && x > 1000));
        let mut f = Finder::default();
        f.file(1, 0o17);
        f.file(2, 0o3);
        f.file(3, 0o4417); // same first 2 digits as word 1, not 4
        assert_eq!(f.find()[..2], [2, FREE]);
        let n = Net::new(false);
        let a = n.address(77);
        assert!(a < 1 << (3 * DIGITS) && a == n.address(77));
        assert_ne!(drawn_address(1), drawn_address(2));
        assert!((0..FOUND).all(|k| found_force(k) > 0));
    }

    #[test]
    fn thoughts_follow_their_rules() {
        let mut t = Thoughts::default();
        let all = THOUGHTS as u32;
        (0..all).for_each(|i| t.push(i, 100));
        assert_eq!(t.iter().count(), THOUGHTS);
        t.push(900, 20); // not more informative than the weakest
        assert!(t.iter().all(|(id, _)| id != 900));
        t.push(901, 250); // it is: the weakest goes
        assert!(t.iter().any(|(id, _)| id == 901));
        assert!(t.iter().all(|(id, _)| id != 0));
        let before = t.iter().find(|x| x.0 == all - 1).unwrap().1;
        t.push(all - 1, 60); // it returns: stronger
        assert!(t.iter().find(|x| x.0 == all - 1).unwrap().1 > before);
        (0..400).for_each(|_| t.push(FREE, 0));
        assert_eq!(t.iter().count(), 0);
    }

    #[test]
    fn an_input_is_its_key() {
        for i in [Input::word(9, 7), Input::tail(3), Input::thought(8, 40)] {
            assert_eq!(Input::from_key(i.key()), i);
            assert!(i.row() < ROWS && usize::from(i.turn) < DIM);
        }
    }

    /// The error goes down: two words that were only ever followed alike end up alike, so what
    /// is then learned after one is expected after the other.
    #[test]
    fn what_is_learned_for_one_word_serves_a_like_one() {
        let mut n = Net::new(false);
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

    /// Two words of the window hold an answer each, at places that change; the last sign asks for
    /// the one or the other. A sum cannot choose by the question (three times in four is its
    /// best); the attention can.
    #[test]
    fn the_attention_answers_the_question_asked() {
        let wrong = |attention: bool| {
            let mut n = Net::new(attention);
            let mut chance = 7u64;
            let mut draw = move |bits: u32| (next(&mut chance) >> (64 - bits)) as u32;
            let mut wrong = 0;
            for t in 0..40_000 {
                let (at, asked) = (draw(3), draw(1));
                let answers = [draw(1), draw(1)];
                let x: Vec<Input> = (0..WINDOW as u32)
                    .map(|b| {
                        let id = match (b + 8 - at) % 8 {
                            0 => 1 + answers[0],
                            3 => 3 + answers[1],
                            _ => 100 + draw(5),
                        };
                        Input::word(id, b as usize)
                    })
                    .chain([Input::tail(50 + asked)])
                    .collect();
                let y = answers[asked as usize] as i32;
                let h = n.state(&x);
                let p = crate::mixer::squash(n.score(5, &h));
                n.learn(&x, &h, std::iter::once((5, (y << 12) - p)));
                wrong += u32::from(t >= 36_000 && (p > 2048) != (y == 1));
            }
            wrong
        };
        let (with, without) = (wrong(true), wrong(false));
        assert!(without > 800 && with < 200, "{with}, {without} of 4000");
    }

    #[test]
    fn saved_and_read_back() {
        for attention in [false, true] {
            let n = Net::new(attention);
            let mut b = Vec::new();
            n.write(&mut b);
            assert_eq!(b.len(), Net::bytes(attention));
            assert!(Net::read(&b, attention) == Some(n));
            assert!(Net::read(&b, !attention).is_none());
            b[..8].fill(0);
            assert!(Net::read(&b, attention).is_none());
        }
    }

    /// Copies joined: a row nobody touched stays, one touched by some moves by their mean.
    #[test]
    fn copies_join_by_the_mean_of_those_that_moved() {
        let mut g = Grid {
            data: vec![10; 8],
            n: 2,
        };
        let copy = |row: u32, data: [i16; 2]| Changed {
            rows: vec![row],
            data: data.to_vec(),
        };
        let (a, b, c) = (copy(1, [14, 10]), copy(1, [12, 7]), copy(3, [0, 11]));
        g.join(&[&a, &b, &c]);
        assert_eq!(g.data, [10, 10, 13, 9, 10, 10, 0, 11]);
    }

    /// Eight copies at once learn what one alone does, the same way every time.
    #[test]
    fn copies_learn_together() {
        let lessons: Vec<(u32, i32)> = (0..40_000u32)
            .map(|i| (i * 7 % 97 % 4, (i * 7 % 97 % 2) as i32))
            .collect();
        let taught = || {
            let mut n = Net::new(true);
            for round in lessons.chunks(8_000) {
                n.teach(round, |n, &(w, y)| {
                    let x = [Input::word(w, 0), Input::tail(9)];
                    let h = n.state(&x);
                    let err = (y << 12) - crate::mixer::squash(n.score(5, &h));
                    n.learn(&x, &h, std::iter::once((5, err)));
                });
            }
            n
        };
        let n = taught();
        assert!(n == taught());
        for w in 0..4 {
            let says = n.score(5, &n.state(&[Input::word(w, 0), Input::tail(9)]));
            assert!(
                (says > 0) == (w % 2 == 1) && says.abs() > 500,
                "{w}: {says}"
            );
        }
    }
}
