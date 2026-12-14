//! Experimental synchronous composition of legacy Tensor8 units. Each edge carries one
//! Boolean lane with an explicit known bit. Within-tick edges follow a DAG, while feedback
//! edges always read the previous completed tick. This module has no compression state.

use crate::atom::{Logic, Tensor8};

pub mod adaptive;

/// Stable identifier within a network, independent of the order of its definition.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct UnitId(pub u32);

/// Source of one Boolean input lane (lane numbers range from 0 to 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Unconnected slot, initially and permanently unknown.
    Empty,
    /// External input for this tick.
    Input(u8),
    /// Output during this tick.
    Current(UnitId, u8),
    /// Output at the end of the preceding tick.
    Previous(UnitId, u8),
}

/// Eight independently connected input lanes and their legacy gate definitions.
#[derive(Clone, Debug)]
pub struct Unit {
    /// Stable caller-defined identity.
    pub id: UnitId,
    /// Eight existing atom gates.
    pub gates: Tensor8,
    /// Sparse typed wiring.
    pub inputs: [Source; 8],
}

/// Values in unknown lanes are ignored and cleared on construction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lanes {
    bits: u8,
    known: u8,
}

impl Lanes {
    /// Mask unknown lanes from the supplied byte.
    pub const fn new(bits: u8, known: u8) -> Self {
        Self {
            bits: bits & known,
            known,
        }
    }

    /// Return the canonical values and the known mask.
    pub const fn parts(self) -> (u8, u8) {
        (self.bits, self.known)
    }

    fn gate(self, tensor: Tensor8) -> Self {
        // Conservative dependency mask: missing operands yield unknown, including
        // short-circuit inputs. NOT only reads its selected neighbour.
        let mut known = 0;
        for (i, atom) in tensor.0.iter().enumerate() {
            if self.known & (1 << atom.quantity()) != 0
                && (atom.logic() == Logic::Not || self.known & (1 << i) != 0)
            {
                known |= 1 << i;
            }
        }
        Self::new(tensor.step(self.bits), known)
    }
}

/// Context for an isolated sequence. Reusing the network in a new world requires a reset.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Context {
    /// World identity.
    pub world: u64,
    /// Episode identity within the world.
    pub episode: u64,
}

#[derive(Clone, Copy, Debug)]
enum Wire {
    Empty,
    Input(u8),
    Current(usize, u8),
    Previous(usize, u8),
}

#[derive(Debug)]
struct Node {
    gates: Tensor8,
    wires: [Wire; 8],
}

/// A bounded Boolean network with reusable synchronous buffers.
#[derive(Debug)]
pub struct Network {
    ids: Vec<UnitId>,
    nodes: Vec<Node>,
    order: Vec<usize>,
    previous: Vec<Lanes>,
    next: Vec<Lanes>,
    context: Context,
    tick: u64,
    topology: [u8; 32],
}

impl Network {
    /// Hard safety limit for this experimental reference evaluator.
    pub const LIMIT: usize = 256;

    /// Validate and compile a network. Maximum work per tick is eight wires and
    /// eight gates per unit. Independent nodes are ordered by stable ID.
    pub fn new(units: &[Unit], budget: usize, context: Context) -> Result<Self, &'static str> {
        if units.is_empty() || units.len() > budget.min(Self::LIMIT) {
            return Err("unit budget");
        }
        let mut units: Vec<_> = units.iter().collect();
        units.sort_unstable_by_key(|u| u.id);
        let ids: Vec<_> = units.iter().map(|u| u.id).collect();
        if ids.windows(2).any(|w| w[0] == w[1]) {
            return Err("duplicate unit ID");
        }
        let mut hash = blake3::Hasher::new();
        hash.update(b"monade.tick.topology.v1");
        let mut nodes = Vec::with_capacity(ids.len());
        for u in units {
            hash.update(&u.id.0.to_le_bytes());
            hash.update(&u.gates.bytes());
            let mut wires = [Wire::Empty; 8];
            for (dst, src) in wires.iter_mut().zip(u.inputs) {
                let (tag, id, lane) = match src {
                    Source::Empty => (0, UnitId(0), 0),
                    Source::Input(l) => (1, UnitId(0), l),
                    Source::Current(id, l) => (2, id, l),
                    Source::Previous(id, l) => (3, id, l),
                };
                if lane >= 8 {
                    return Err("invalid lane");
                }
                hash.update(&[tag, lane]);
                hash.update(&id.0.to_le_bytes());
                *dst = match src {
                    Source::Empty => Wire::Empty,
                    Source::Input(l) => Wire::Input(l),
                    Source::Current(id, l) => {
                        Wire::Current(ids.binary_search(&id).map_err(|_| "unknown unit")?, l)
                    }
                    Source::Previous(id, l) => {
                        Wire::Previous(ids.binary_search(&id).map_err(|_| "unknown unit")?, l)
                    }
                };
            }
            nodes.push(Node {
                gates: u.gates,
                wires,
            });
        }
        let mut emitted = vec![false; ids.len()];
        let mut order = Vec::with_capacity(ids.len());
        while order.len() < ids.len() {
            let i = (0..ids.len())
                .find(|&i| {
                    !emitted[i]
                        && nodes[i].wires.iter().all(|w| match w {
                            Wire::Current(j, _) => emitted[*j],
                            _ => true,
                        })
                })
                .ok_or("within-tick cycle")?;
            emitted[i] = true;
            order.push(i);
        }
        Ok(Self {
            previous: vec![Lanes::default(); ids.len()],
            next: vec![Lanes::default(); ids.len()],
            nodes,
            ids,
            order,
            context,
            tick: 0,
            topology: *hash.finalize().as_bytes(),
        })
    }

    /// Advance exactly one tick. The fuel unit is one Tensor8 evaluation, including its inputs.
    pub fn advance(
        &mut self,
        context: Context,
        input: Lanes,
        fuel: usize,
    ) -> Result<u64, &'static str> {
        if context != self.context {
            return Err("context mismatch");
        }
        if fuel < self.nodes.len() {
            return Err("insufficient tick fuel");
        }
        let tick = self.tick.checked_add(1).ok_or("tick overflow")?;
        for &i in &self.order {
            let node = &self.nodes[i];
            let mut bits = 0;
            let mut known = 0;
            for (dst, w) in node.wires.iter().enumerate() {
                let (lanes, src) = match *w {
                    Wire::Empty => continue,
                    Wire::Input(l) => (input, l),
                    Wire::Current(j, l) => (self.next[j], l),
                    Wire::Previous(j, l) => (self.previous[j], l),
                };
                bits |= ((lanes.bits >> src) & 1) << dst;
                known |= ((lanes.known >> src) & 1) << dst;
            }
            self.next[i] = Lanes::new(bits, known).gate(node.gates);
        }
        std::mem::swap(&mut self.next, &mut self.previous);
        self.tick = tick;
        Ok(tick)
    }

    /// Read output from the last completed tick. Initial outputs are unknown.
    pub fn output(&self, id: UnitId) -> Option<Lanes> {
        self.ids.binary_search(&id).ok().map(|i| self.previous[i])
    }

    /// Begin an isolated episode with all delayed inputs unknown.
    pub fn reset(&mut self, context: Context) {
        self.context = context;
        self.tick = 0;
        self.previous.fill(Lanes::default());
        self.next.fill(Lanes::default());
    }

    /// Snapshot of recurrent state in stable unit order for this topology and context.
    /// The topology itself must be supplied by the caller when resuming.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut out = self.snapshot_header();
        out.extend(self.tick.to_le_bytes());
        for v in &self.previous {
            out.extend([v.bits, v.known]);
        }
        out.extend(*blake3::hash(&out).as_bytes());
        out
    }

    /// Restore a complete snapshot atomically after checking size, digest, topology and context.
    pub fn restore(&mut self, data: &[u8]) -> Result<(), &'static str> {
        let (tick, payload) = self.validate_snapshot(data)?;
        self.install(tick, payload);
        Ok(())
    }

    fn validate_snapshot<'a>(&self, data: &'a [u8]) -> Result<(u64, &'a [u8]), &'static str> {
        let header = self.snapshot_header();
        if data.len() != header.len() + 8 + 2 * self.nodes.len() + 32 || !data.starts_with(&header)
        {
            return Err("incompatible tick snapshot");
        }
        let (body, digest) = data.split_at(data.len() - 32);
        if blake3::hash(body).as_bytes() != digest {
            return Err("tick snapshot digest mismatch");
        }
        let (tick, payload) = body[header.len()..].split_at(8);
        let tick = u64::from_le_bytes(tick.try_into().map_err(|_| "tick width")?);
        if payload
            .chunks_exact(2)
            .any(|v| v[0] & !v[1] != 0 || (tick == 0 && v[1] != 0))
        {
            return Err("invalid recurrent lanes");
        }
        Ok((tick, payload))
    }

    fn install(&mut self, tick: u64, payload: &[u8]) {
        self.tick = tick;
        for (v, pair) in self.previous.iter_mut().zip(payload.chunks_exact(2)) {
            *v = Lanes::new(pair[0], pair[1]);
        }
    }

    fn snapshot_header(&self) -> Vec<u8> {
        let mut header = b"MTICK\x01".to_vec();
        header.extend(self.topology);
        header.extend(self.context.world.to_le_bytes());
        header.extend(self.context.episode.to_le_bytes());
        header
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atom::{input_gates, Atom};
    const C: Context = Context {
        world: 1,
        episode: 5,
    };
    fn unit(id: u32, inputs: [Source; 8]) -> Unit {
        Unit {
            id: UnitId(id),
            gates: input_gates(),
            inputs,
        }
    }
    fn identity(id: u32) -> Unit {
        unit(id, std::array::from_fn(|i| Source::Input(i as u8)))
    }
    #[test]
    fn all_bytes_agree_with_legacy_on_known_inputs() {
        let mut spec = identity(0);
        for op in [Logic::And, Logic::Or, Logic::Xor, Logic::Not] {
            for q in 0..8 {
                spec.gates = Tensor8([Atom::new(op, q).unwrap(); 8]);
                let mut n = Network::new(std::slice::from_ref(&spec), 1, C).unwrap();
                for b in 0..=255 {
                    n.advance(C, Lanes::new(b, 255), 1).unwrap();
                    assert_eq!(
                        n.output(UnitId(0)),
                        Some(Lanes::new(spec.gates.step(b), 255))
                    );
                }
            }
        }
    }
    #[test]
    fn delayed_cue_survives_snapshot_and_order_permutation() {
        let source = identity(20);
        let delayed = unit(
            10,
            std::array::from_fn(|i| Source::Previous(UnitId(20), i as u8)),
        );
        let dest = unit(
            5,
            std::array::from_fn(|i| Source::Current(UnitId(10), i as u8)),
        );
        let mut n = Network::new(&[dest.clone(), source.clone(), delayed.clone()], 3, C).unwrap();
        let mut resumed = Network::new(&[delayed, dest, source], 3, C).unwrap();
        let mut expected = Lanes::default();
        for b in 0..=255 {
            let input = Lanes::new(b, !b.rotate_left(2));
            resumed.restore(&n.snapshot()).unwrap();
            for net in [&mut n, &mut resumed] {
                net.advance(C, input, 3).unwrap();
                assert_eq!(net.output(UnitId(5)), Some(expected));
            }
            assert_eq!(n.snapshot(), resumed.snapshot());
            expected = input;
        }
    }
    #[test]
    fn known_operands_follow_gate_dependencies() {
        let probes = Lanes::new(1, 1);
        let not = Tensor8([Atom::new(Logic::Not, 0).unwrap(); 8]);
        assert_eq!(probes.gate(not).parts(), (0, 255));
        assert_eq!(Lanes::default().gate(not).parts(), (0, 0));
        for op in [Logic::And, Logic::Or, Logic::Xor] {
            let gates = Tensor8([Atom::new(op, 0).unwrap(); 8]);
            assert_eq!(probes.gate(gates).known, 1);
        }
    }

    #[test]
    fn two_node_feedback_is_synchronous() {
        // Lane 0 takes the input. Lane 1 reads its peer's previous lane 0.
        let make = |id, peer| {
            let mut wiring = [Source::Empty; 8];
            wiring[0] = Source::Input(id as u8);
            wiring[1] = Source::Previous(UnitId(peer), 0);
            unit(id, wiring)
        };
        let mut network = Network::new(&[make(1, 0), make(0, 1)], 2, C).unwrap();
        network.advance(C, Lanes::new(2, 3), 2).unwrap();
        assert_eq!(network.output(UnitId(0)).unwrap().parts(), (0, 1));
        assert_eq!(network.output(UnitId(1)).unwrap().parts(), (1, 1));
        network.advance(C, Lanes::new(1, 3), 2).unwrap();
        assert_eq!(network.output(UnitId(0)).unwrap().parts(), (3, 3));
        assert_eq!(network.output(UnitId(1)).unwrap().parts(), (0, 3));
    }

    #[test]
    fn invalid_topologies_refused() {
        let id = UnitId(0);
        for src in [
            Source::Current(id, 0),
            Source::Current(UnitId(1), 0),
            Source::Previous(id, 8),
        ] {
            assert!(Network::new(&[unit(0, [src; 8])], 1, C).is_err());
        }
        assert!(Network::new(&[identity(0), identity(0)], 2, C).is_err());
        assert!(Network::new(&[identity(0)], 0, C).is_err());
        assert!(Network::new(&[unit(0, [Source::Previous(id, 0); 8])], 1, C).is_ok());
    }
    #[test]
    fn reset_world_fuel_and_corruption_are_atomic() {
        let mut n = Network::new(&[identity(0)], 1, C).unwrap();
        let other = Context { world: 2, ..C };
        n.advance(C, Lanes::new(1, 1), 1).unwrap();
        let saved = n.snapshot();
        assert!(n.advance(other, Lanes::default(), 1).is_err());
        assert!(n.advance(C, Lanes::default(), 0).is_err());
        let mut bad = saved.clone();
        bad[63] ^= 1;
        assert!(n.restore(&bad).is_err());
        assert_eq!(n.snapshot(), saved);
        n.reset(other);
        assert!(n.restore(&saved).is_err());
        assert_eq!(n.output(UnitId(0)), Some(Lanes::default()));
    }
}
