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
        let choices = std::iter::once(Primitive::Reverse)
            .chain((0..8).map(Primitive::Rotate))
            .chain((0..=255).map(Primitive::Xor))
            .chain((0..=255).map(Primitive::Add));
        let fits = |p: Primitive, set: &[Example]| {
            set.iter()
                .all(|e| p.execute(Value::Byte(e.input)) == Ok(Value::Byte(e.target)))
        };
        let Some(p) = choices.into_iter().find(|&p| fits(p, train)) else {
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
