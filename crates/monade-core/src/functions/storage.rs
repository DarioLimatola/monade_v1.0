//! Versioned, fixed-bound registry codec. File order is topological.
use super::{FunctionId, Library, Primitive, Program};

const HEADER: &[u8; 8] = b"MONFUN\0\x01";

impl Program {
    fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::Primitive(Primitive::Xor(n)) => out.extend([0, n]),
            Self::Primitive(Primitive::Add(n)) => out.extend([1, n]),
            Self::Primitive(Primitive::Rotate(n)) => out.extend([2, n]),
            Self::Primitive(Primitive::Reverse) => out.push(3),
            Self::Primitive(Primitive::LowBit) => out.push(4),
            Self::Primitive(Primitive::Not) => out.push(5),
            Self::Compose(a, b) => {
                out.push(6);
                out.extend(a.bytes());
                out.extend(b.bytes());
            }
        }
    }

    pub(super) fn id(self) -> FunctionId {
        let mut bytes = Vec::with_capacity(65);
        self.write(&mut bytes);
        FunctionId::from_bytes(blake3::derive_key("Monade typed pure function v1", &bytes))
    }
}

fn take<const N: usize>(data: &mut &[u8]) -> Result<[u8; N], &'static str> {
    let (a, b) = data.split_first_chunk::<N>().ok_or("truncated registry")?;
    *data = b;
    Ok(*a)
}

impl Library {
    /// Save a complete registry, with a checksum of the versioned payload.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend(HEADER);
        out.extend((self.order.len() as u16).to_le_bytes());
        for id in &self.order {
            let entry = &self.entries[id];
            entry.program.write(&mut out);
            out.extend(entry.meta.source.to_le_bytes());
            out.extend(entry.meta.training.to_le_bytes());
            out.extend(entry.meta.validation.to_le_bytes());
        }
        let hash = blake3::hash(&out);
        out.extend(hash.as_bytes());
        out
    }

    /// Restore into a fresh registry and recheck all types, bounds, and call dependencies.
    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() > 10 + Self::CAPACITY * 77 + 32 {
            return Err("registry too large");
        }
        let (mut data, check) = bytes.split_last_chunk::<32>().ok_or("missing checksum")?;
        if blake3::hash(data).as_bytes() != check {
            return Err("registry checksum mismatch");
        }
        if &take::<8>(&mut data)? != HEADER {
            return Err("unknown function registry format");
        }
        let count = usize::from(u16::from_le_bytes(take(&mut data)?));
        if count > Self::CAPACITY {
            return Err("registry full");
        }
        let mut library = Self::default();
        for index in 0..count {
            let program = match take::<1>(&mut data)?[0] {
                0 => Program::Primitive(Primitive::Xor(take::<1>(&mut data)?[0])),
                1 => Program::Primitive(Primitive::Add(take::<1>(&mut data)?[0])),
                2 => Program::Primitive(Primitive::Rotate(take::<1>(&mut data)?[0])),
                3 => Program::Primitive(Primitive::Reverse),
                4 => Program::Primitive(Primitive::LowBit),
                5 => Program::Primitive(Primitive::Not),
                6 => Program::Compose(FunctionId(take(&mut data)?), FunctionId(take(&mut data)?)),
                _ => return Err("unknown program"),
            };
            let source = u64::from_le_bytes(take(&mut data)?);
            let training = u16::from_le_bytes(take(&mut data)?);
            let validation = u16::from_le_bytes(take(&mut data)?);
            if (training, validation) != (0, 0)
                && (training < 4
                    || validation < 4
                    || u32::from(training) + u32::from(validation) > 256
                    || !matches!(
                        program,
                        Program::Primitive(
                            Primitive::Xor(_)
                                | Primitive::Rotate(_)
                                | Primitive::Add(_)
                                | Primitive::Reverse
                        )
                    ))
            {
                return Err("invalid discovery metadata");
            }
            library.register(program, source, training, validation)?;
            if library.order.len() != index + 1 {
                return Err("duplicate registry entry");
            }
        }
        if !data.is_empty() {
            return Err("trailing registry bytes");
        }
        Ok(library)
    }
}
