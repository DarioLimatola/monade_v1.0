//! Exact, append-only evidence in a separate semantic memory. Within a memory
//! generation a one-based row number identifies a source assertion; append and
//! canonical serialization preserve these identifiers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Limit on serialized evidence input.
pub const MAX_BYTES: usize = 4 << 20;
const MAX_ROWS: usize = 32768;
const HEADER: &str = "MONADE-EVIDENCE\t1";

/// Whether a source recorded, inferred, or merely suggested a claim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Basis {
    /// Report from a source.
    Observed,
    /// Inference attributed to the named source.
    Inferred,
    /// Conjecture, excluded from verified answers.
    Hypothesis,
}

/// An attributed assertion. The three roles are ordered and the context
/// qualifies the names; equal spellings in separate contexts may have separate senses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// Declared originating source ID. Copies must carry the same origin.
    pub source: String,
    /// Source's epistemic status.
    pub basis: Basis,
    /// Ordinal confidence, from 1 to 255.
    pub confidence: u8,
    /// Sense context or namespace.
    pub context: String,
    /// Directed relation label.
    pub relation: String,
    /// Left argument.
    pub subject: String,
    /// Right argument.
    pub object: String,
    /// True for an assertion, false for explicit negation.
    pub positive: bool,
    /// First instant of validity.
    pub start: i64,
    /// Last instant of validity.
    pub end: i64,
}

pub(crate) fn symbol(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 240
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

impl Evidence {
    fn parse(line: &str) -> Result<Self, String> {
        let mut fields = line.split('\t');
        let mut field = || fields.next().ok_or("missing field");
        let source = field()?;
        let basis = match field()? {
            "observed" => Basis::Observed,
            "inferred" => Basis::Inferred,
            "hypothesis" => Basis::Hypothesis,
            _ => return Err("unrecognized basis".into()),
        };
        let confidence = field()?.parse::<u8>().map_err(|_| "invalid confidence")?;
        let context = field()?;
        let relation = field()?;
        let subject = field()?;
        let object = field()?;
        let positive = match field()? {
            "+" => true,
            "-" => false,
            _ => return Err("invalid polarity".into()),
        };
        let start = field()?.parse().map_err(|_| "invalid start")?;
        let end = field()?.parse().map_err(|_| "invalid end")?;
        if fields.next().is_some()
            || ![source, context, relation, subject, object]
                .into_iter()
                .all(symbol)
            || confidence == 0
            || start > end
        {
            return Err("invalid assertion fields or interval".into());
        }
        Ok(Self {
            source: source.into(),
            basis,
            confidence,
            context: context.into(),
            relation: relation.into(),
            subject: subject.into(),
            object: object.into(),
            positive,
            start,
            end,
        })
    }
}

/// A bounded, transactional semantic memory. Integer row references are local
/// to this memory. No statistical signature is used as an identity.
#[derive(Debug, Default)]
pub struct Memory {
    rows: Vec<Evidence>,
    bytes: usize,
}

impl Memory {
    /// Load a complete versioned memory.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > MAX_BYTES {
            return Err("evidence byte budget exceeded".into());
        }
        let (header, body) = text.split_once('\n').unwrap_or((text, ""));
        if header.trim_end_matches('\r') != HEADER {
            return Err("expected MONADE-EVIDENCE version 1".into());
        }
        let mut memory = Self::default();
        memory.append(body)?;
        Ok(memory)
    }

    /// Append TSV assertion lines as a single transaction. Parse and validate
    /// every row before assigning any new evidence identifiers.
    pub fn append(&mut self, body: &str) -> Result<(), String> {
        if body.len() > MAX_BYTES {
            return Err("evidence byte budget exceeded".into());
        }
        let mut staged = Vec::new();
        let mut bytes = self.bytes;
        for line in body.lines() {
            if self.rows.len() + staged.len() >= MAX_ROWS {
                return Err("evidence row budget exceeded".into());
            }
            bytes += line.len() + 1;
            if bytes > MAX_BYTES - HEADER.len() - 1 {
                return Err("evidence byte budget exceeded".into());
            }
            staged.push(
                Evidence::parse(line)
                    .map_err(|e| format!("row {}: {e}", self.rows.len() + staged.len() + 1))?,
            );
        }
        self.rows.extend(staged);
        self.bytes = bytes;
        Ok(())
    }

    /// Resolve a one-based evidence identifier.
    pub fn get(&self, id: usize) -> Option<&Evidence> {
        self.rows.get(id.checked_sub(1)?)
    }

    /// Enumerate immutable source records with their identifiers.
    pub fn records(&self) -> impl Iterator<Item = (usize, &Evidence)> {
        self.rows.iter().enumerate().map(|(i, row)| (i + 1, row))
    }

    /// Canonical text snapshot preserving insertion order.
    pub fn snapshot(&self) -> String {
        let mut out = format!("{HEADER}\n");
        for r in &self.rows {
            let basis = match r.basis {
                Basis::Observed => "observed",
                Basis::Inferred => "inferred",
                Basis::Hypothesis => "hypothesis",
            };
            let sign = if r.positive { "+" } else { "-" };
            writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.source,
                basis,
                r.confidence,
                r.context,
                r.relation,
                r.subject,
                r.object,
                sign,
                r.start,
                r.end
            )
            .expect("String writer");
        }
        out
    }

    /// Learn a cross-context relation alignment from shared ordered entity
    /// pairs. Training contexts must use anchored entity identifiers. Return
    /// the unique best-supported label, abstaining on ties and zero overlap.
    pub fn aligned_relation(
        &self,
        source: &str,
        target: &str,
        relation: &str,
        time: i64,
    ) -> Option<&str> {
        let active = |r: &&Evidence| r.start <= time && time <= r.end && r.basis == Basis::Observed;
        let mut signs = BTreeMap::new();
        for r in self
            .rows
            .iter()
            .filter(active)
            .filter(|r| (r.context == source && r.relation == relation) || r.context == target)
        {
            let key = (
                r.context.as_str(),
                r.relation.as_str(),
                r.subject.as_str(),
                r.object.as_str(),
            );
            *signs.entry(key).or_insert(0u8) |= if r.positive { 1 } else { 2 };
        }
        let anchors: BTreeSet<_> = signs
            .iter()
            .filter(|((ctx, rel, _, _), s)| *ctx == source && *rel == relation && **s == 1)
            .map(|((_, _, a, b), _)| (*a, *b))
            .collect();
        let mut scores = BTreeMap::new();
        for ((ctx, rel, a, b), signs) in signs {
            if ctx == target && signs == 1 && anchors.contains(&(a, b)) {
                *scores.entry(rel).or_insert(0usize) += 1;
            }
        }
        let best = scores.values().copied().max()?;
        let mut winners = scores.into_iter().filter(|(_, count)| *count == best);
        let first = winners.next()?.0;
        winners.next().is_none().then_some(first)
    }
}
