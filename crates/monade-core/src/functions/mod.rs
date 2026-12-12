//! Experimental pure, typed functions. This registry is separate from predictive Logos.
//! The wire format and content hash are domain-separated from the D34 instruction encoding.

mod storage;

use std::collections::BTreeMap;

/// Stable identifier for a function's semantics and referenced functions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct FunctionId([u8; 32]);

impl FunctionId {
    /// Digest for persistence or display.
    pub fn bytes(self) -> [u8; 32] {
        self.0
    }
    /// Reconstructs an identifier. Execution still requires a verified registry entry.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// The two value types supported in the first bounded interpreter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Eight distinguishable bits.
    Byte,
    /// A proposition with a known truth value.
    Bool,
}

/// Input or result of a pure function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    /// Eight-bit operand.
    Byte(u8),
    /// Boolean operand.
    Bool(bool),
}

impl Value {
    fn kind(self) -> Kind {
        match self {
            Self::Byte(_) => Kind::Byte,
            Self::Bool(_) => Kind::Bool,
        }
    }
}

/// Supplied primitive operations; each yields a pure total function on its input type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    /// Bitwise XOR with a constant mask.
    Xor(u8),
    /// Addition modulo 256.
    Add(u8),
    /// Rotate left by 0 to 7 places.
    Rotate(u8),
    /// Reverse the bits of a byte.
    Reverse,
    /// Convert a byte to a Boolean by testing its low bit.
    LowBit,
    /// Negate a Boolean.
    Not,
}

impl Primitive {
    fn signature(self) -> Result<(Kind, Kind), &'static str> {
        match self {
            Self::Rotate(8..) => Err("rotation outside 0..8"),
            Self::LowBit => Ok((Kind::Byte, Kind::Bool)),
            Self::Not => Ok((Kind::Bool, Kind::Bool)),
            _ => Ok((Kind::Byte, Kind::Byte)),
        }
    }

    fn execute(self, input: Value) -> Result<Value, &'static str> {
        match (self, input) {
            (Self::Xor(n), Value::Byte(x)) => Ok(Value::Byte(x ^ n)),
            (Self::Add(n), Value::Byte(x)) => Ok(Value::Byte(x.wrapping_add(n))),
            (Self::Rotate(n), Value::Byte(x)) => Ok(Value::Byte(x.rotate_left(n.into()))),
            (Self::Reverse, Value::Byte(x)) => Ok(Value::Byte(x.reverse_bits())),
            (Self::LowBit, Value::Byte(x)) => Ok(Value::Bool(x & 1 == 1)),
            (Self::Not, Value::Bool(x)) => Ok(Value::Bool(!x)),
            _ => Err("incompatible input type"),
        }
    }
}

#[derive(Clone, Copy)]
enum Program {
    Primitive(Primitive),
    Compose(FunctionId, FunctionId),
}

/// Source, complexity and empirical support for one entry. Counts describe acceptance data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metadata {
    /// Identifier supplied by the experiment for the source of the function.
    pub source: u64,
    /// Distinct training inputs exactly reproduced.
    pub training: u16,
    /// Distinct validation inputs exactly reproduced.
    pub validation: u16,
    /// Worst-case visits to program nodes for a single call.
    pub cost: u16,
    /// Maximum call stack depth.
    pub depth: u8,
    /// Input type.
    pub input: Kind,
    /// Result type.
    pub output: Kind,
}

#[derive(Clone)]
struct Entry {
    program: Program,
    meta: Metadata,
}

/// Bounded append-only registry. New functions may reference only existing entries.
#[derive(Default, Clone)]
pub struct Library {
    entries: BTreeMap<FunctionId, Entry>,
    order: Vec<FunctionId>,
}

/// One input and its expected output for byte-transform discovery.
#[derive(Clone, Copy, Debug)]
pub struct Example {
    /// Input byte.
    pub input: u8,
    /// Observed output byte.
    pub target: u8,
}

fn validate_split(train: &[Example], validation: &[Example]) -> Result<(), &'static str> {
    if train.len() < 4
        || validation.len() < 4
        || train.len() > 256
        || validation.len() > 256 - train.len()
    {
        return Err("need at least four distinct inputs per split within the byte domain");
    }
    let mut used = [false; 256];
    for e in train.iter().chain(validation) {
        if std::mem::replace(&mut used[usize::from(e.input)], true) {
            return Err("repeated example input");
        }
    }
    Ok(())
}

/// Number of byte-to-byte hypotheses considered by discovery.
pub(crate) const BYTE_CHOICES: usize = 1 + 8 + 256 + 256;

fn byte_choices() -> impl Iterator<Item = Primitive> {
    std::iter::once(Primitive::Reverse)
        .chain((0..8).map(Primitive::Rotate))
        .chain((0..=255).map(Primitive::Xor))
        .chain((0..=255).map(Primitive::Add))
}

fn fits(p: Primitive, set: &[Example]) -> bool {
    set.iter()
        .all(|e| p.execute(Value::Byte(e.input)) == Ok(Value::Byte(e.target)))
}

/// For each offered input, count unordered pairs of fitting programs that
/// predict different outputs. Only fitting labels are visible here.
pub(crate) fn disagreements(train: &[Example], pool: &[u8]) -> Vec<u32> {
    let fits: Vec<_> = byte_choices().filter(|&p| fits(p, train)).collect();
    pool.iter()
        .map(|&x| {
            let mut counts = [0u32; 256];
            let mut pairs = 0;
            for (i, &p) in fits.iter().enumerate() {
                let Ok(Value::Byte(y)) = p.execute(Value::Byte(x)) else {
                    unreachable!("only byte transforms in discovery");
                };
                let n = &mut counts[usize::from(y)];
                pairs += i as u32 - *n;
                *n += 1;
            }
            pairs
        })
        .collect()
}

impl Library {
    /// Maximum number of entries per registry.
    pub const CAPACITY: usize = 256;
    /// Maximum cost in program-node visits per operation.
    pub const MAX_COST: u16 = 64;
    /// Maximum nested call depth, including the primitive.
    pub const MAX_DEPTH: u8 = 8;

    fn register(
        &mut self,
        program: Program,
        source: u64,
        training: u16,
        validation: u16,
    ) -> Result<FunctionId, &'static str> {
        let (input, output, cost, depth) = match program {
            Program::Primitive(p) => {
                let (i, o) = p.signature()?;
                (i, o, 1, 1)
            }
            Program::Compose(a, b) => {
                let first = self.metadata(a).ok_or("missing first function")?;
                let second = self.metadata(b).ok_or("missing second function")?;
                if first.output != second.input {
                    return Err("incompatible composition");
                }
                (
                    first.input,
                    second.output,
                    1 + first.cost + second.cost,
                    1 + first.depth.max(second.depth),
                )
            }
        };
        if cost > Self::MAX_COST || depth > Self::MAX_DEPTH {
            return Err("program budget exceeded");
        }
        let id = program.id();
        if self.entries.contains_key(&id) {
            return Ok(id);
        }
        if self.order.len() >= Self::CAPACITY {
            return Err("registry full");
        }
        let meta = Metadata {
            source,
            training,
            validation,
            cost,
            depth,
            input,
            output,
        };
        self.entries.insert(id, Entry { program, meta });
        self.order.push(id);
        Ok(id)
    }

    /// Register a supplied operation with no empirical support.
    pub fn primitive(&mut self, p: Primitive, source: u64) -> Result<FunctionId, &'static str> {
        self.register(Program::Primitive(p), source, 0, 0)
    }

    /// Returns metadata for a verified identifier.
    pub fn metadata(&self, id: FunctionId) -> Option<Metadata> {
        self.entries.get(&id).map(|e| e.meta)
    }

    /// Apply first, then second. Verifies both immutable dependencies and total cost.
    pub fn compose(
        &mut self,
        first: FunctionId,
        second: FunctionId,
        source: u64,
    ) -> Result<FunctionId, &'static str> {
        self.register(Program::Compose(first, second), source, 0, 0)
    }

    /// Execute a verified function with deterministic evaluation order.
    pub fn apply(&self, id: FunctionId, input: Value) -> Result<Value, &'static str> {
        let entry = self.entries.get(&id).ok_or("unknown function")?;
        if input.kind() != entry.meta.input {
            return Err("incompatible input type");
        }
        match entry.program {
            Program::Primitive(p) => p.execute(input),
            Program::Compose(a, b) => self.apply(b, self.apply(a, input)?),
        }
    }

    /// Enumerate a fixed hypothesis class, fit one simplest exact primitive on training
    /// observations, then validate that single candidate once. Each input must occur once
    /// across the two sets. The caller supplies independent examples and a separate final test.
    pub fn discover(
        &mut self,
        train: &[Example],
        validation: &[Example],
        source: u64,
    ) -> Result<Option<FunctionId>, &'static str> {
        validate_split(train, validation)?;
        let Some(p) = byte_choices().find(|&p| fits(p, train)) else {
            return Ok(None);
        };
        if !fits(p, validation) {
            return Ok(None);
        }
        self.register(
            Program::Primitive(p),
            source,
            train.len() as u16,
            validation.len() as u16,
        )
        .map(Some)
    }
    /// Search over ordered pairs of existing functions using training targets only.
    /// Skip tasks that an existing single function already fits. Among exact fits choose
    /// the cheapest program, breaking ties by content IDs. Validate the selected pair once.
    /// Pair enumeration is deterministic and bounded by `max_pairs` (at most 4,096).
    pub fn discover_composition(
        &mut self,
        train: &[Example],
        validation: &[Example],
        source: u64,
        max_pairs: usize,
    ) -> Result<Option<FunctionId>, &'static str> {
        validate_split(train, validation)?;
        if !(1..=4096).contains(&max_pairs) {
            return Err("pair budget outside 1..=4096");
        }
        if self.entries.iter().any(|(id, e)| {
            e.meta.input == Kind::Byte
                && e.meta.output == Kind::Byte
                && train
                    .iter()
                    .all(|x| self.apply(*id, Value::Byte(x.input)) == Ok(Value::Byte(x.target)))
        }) {
            return Ok(None);
        }
        let fits = |a, b, data: &[Example]| {
            data.iter().all(|x| {
                self.apply(a, Value::Byte(x.input))
                    .and_then(|y| self.apply(b, y))
                    == Ok(Value::Byte(x.target))
            })
        };
        let mut best = None;
        let mut tried = 0;
        'search: for (&a, first) in &self.entries {
            if first.meta.input != Kind::Byte {
                continue;
            }
            for (&b, second) in &self.entries {
                let depth = 1 + first.meta.depth.max(second.meta.depth);
                let cost = 1 + first.meta.cost + second.meta.cost;
                if first.meta.output != second.meta.input
                    || second.meta.output != Kind::Byte
                    || depth > Self::MAX_DEPTH
                    || cost > Self::MAX_COST
                {
                    continue;
                }
                if tried == max_pairs {
                    break 'search;
                }
                tried += 1;
                let candidate = (cost, a, b);
                if best.is_none_or(|prior| candidate < prior) && fits(a, b, train) {
                    best = Some(candidate);
                }
            }
        }
        let Some((_, a, b)) = best else {
            return Ok(None);
        };
        if !fits(a, b, validation) {
            return Ok(None);
        }
        self.register(
            Program::Compose(a, b),
            source,
            train.len() as u16,
            validation.len() as u16,
        )
        .map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discover_restore_compose_and_transfer_on_new_inputs() {
        let examples = |first: u8, salt: u8| {
            (0..16)
                .map(|i| {
                    let x = (first + i) * 3;
                    Example {
                        input: x,
                        target: x ^ salt,
                    }
                })
                .collect::<Vec<_>>()
        };
        let mut lib = Library::default();
        let a = lib
            .discover(&examples(0, 29), &examples(16, 29), 100)
            .unwrap()
            .unwrap();
        let b = lib
            .discover(&examples(0, 77), &examples(16, 77), 200)
            .unwrap()
            .unwrap();
        let c = lib.compose(a, b, 300).unwrap();
        let data = lib.encode();
        let loaded = Library::decode(&data).unwrap();
        assert_eq!(loaded.encode(), data);
        assert_eq!(loaded.metadata(a).unwrap().validation, 16);
        for x in 128..=255 {
            assert_eq!(
                loaded.apply(c, Value::Byte(x)),
                Ok(Value::Byte(x ^ 29 ^ 77))
            );
        }
        let mut changed = data;
        changed[15] ^= 1;
        assert!(Library::decode(&changed).is_err());
    }

    #[test]
    fn conflicting_or_overlapping_validation_cannot_register_a_function() {
        let train: Vec<_> = (0..16)
            .map(|i| Example {
                input: i,
                target: i,
            })
            .collect();
        let bad: Vec<_> = (16..32)
            .map(|i| Example {
                input: i,
                target: i + 1,
            })
            .collect();
        let mut lib = Library::default();
        assert!(lib.discover(&train, &train, 1).is_err());
        assert_eq!(lib.discover(&train, &bad, 2), Ok(None));
        assert!(lib.entries.is_empty());
    }

    #[test]
    fn checks_types_dependencies_and_transitive_cost() {
        let mut lib = Library::default();
        let low = lib.primitive(Primitive::LowBit, 1).unwrap();
        let not = lib.primitive(Primitive::Not, 2).unwrap();
        let even = lib.compose(low, not, 3).unwrap();
        assert_eq!(lib.apply(even, Value::Byte(6)), Ok(Value::Bool(true)));
        assert!(lib.apply(low, Value::Bool(true)).is_err());
        assert!(lib.compose(not, low, 3).is_err());
        assert!(lib.compose(FunctionId([0; 32]), low, 3).is_err());
        assert!(lib.primitive(Primitive::Rotate(8), 0).is_err());
        let mut f = not;
        for _ in 0..5 {
            f = lib.compose(f, f, 3).unwrap();
        }
        assert_eq!(lib.metadata(f).unwrap().cost, 63);
        assert!(lib.compose(f, f, 3).is_err());
    }

    #[test]
    fn search_selects_order_by_examples_and_abstains_on_redundant_composition() {
        let mut lib = Library::default();
        lib.primitive(Primitive::Xor(27), 10).unwrap();
        lib.primitive(Primitive::Add(41), 20).unwrap();
        let data: Vec<_> = (0..64u8)
            .map(|x| Example {
                input: x,
                target: (x ^ 27).wrapping_add(41),
            })
            .collect();
        let (train, validation) = data.split_at(32);
        let id = lib
            .discover_composition(train, validation, 30, 4)
            .unwrap()
            .unwrap();
        assert_eq!(lib.metadata(id).unwrap().validation, 32);
        assert!(lib
            .discover_composition(train, validation, 31, 4)
            .unwrap()
            .is_none());
        let reload = Library::decode(&lib.encode()).unwrap();
        for x in 64..=255 {
            assert_eq!(
                reload.apply(id, Value::Byte(x)),
                Ok(Value::Byte((x ^ 27).wrapping_add(41)))
            );
        }
    }

    #[test]
    fn ids_are_stable_across_order_and_provenance() {
        let mut first = Library::default();
        let mut second = Library::default();
        let a = first.primitive(Primitive::Add(6), 3).unwrap();
        second.primitive(Primitive::Xor(11), 5).unwrap();
        let b = second.primitive(Primitive::Add(6), 4).unwrap();
        assert_eq!(a, b);
        assert_ne!(
            first.metadata(a).unwrap().source,
            second.metadata(b).unwrap().source
        );
    }
}
