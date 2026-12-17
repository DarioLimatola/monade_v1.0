//! PR9-ACTIVE. Offline queries on the five-role Tensor8 fork.
//! Run with cargo run --locked --release --example active_eval.
//! Use --context or --context-resume for changing inputs and prefix replay.
//! Use --context-cost Full|One|Two for a digest of every pre-label vote.
//! Use --context-design for fixed subsets and the full substitution control.
//! Use --audit for all replay cuts, --shift for a wrong context assignment,
//! or --cost Fixed|Low|Challenge|Blocked for one timed policy digest.
//! Use --archive-health for the four-role P9 graph audit.
//! Use --curve, --curve-save NEW_DIR or --curve-resume IMAGE DIGEST for the longitudinal pilot.
//! Use --reuse for the matched two-prefix cache comparison.
//! Use --index or --index-cost for changing Tensor8 panels.
//! Use --index-marginal for paired archive and transient syntax controls.
//! Use --order for exact witness counts and --order-cost for warm timings.
//! Use --robust for hidden layouts and unreliable source observations.
//! Use --academia for the integrated finite transfer and adaptation study.
#[path = "active_eval/academia.rs"]
mod academia;
#[path = "active_eval/archive.rs"]
mod archive;
#[path = "active_eval/context.rs"]
mod context;
#[path = "active_eval/fork.rs"]
mod fork;
#[cfg(test)]
#[path = "active_eval/tests.rs"]
mod tests;
use fork::{oracle, Table};

const ALL: u128 = (1 << 81) - 1;
const BUDGET: usize = 14;
type Checked<T> = Result<T, &'static str>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Fixed,
    Low,
    Challenge,
    Blocked,
}
const POLICIES: [Policy; 4] = [
    Policy::Fixed,
    Policy::Low,
    Policy::Challenge,
    Policy::Blocked,
];

struct Plan<'a> {
    table: &'a Table,
    policy: Policy,
    fixed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct State {
    ids: [u128; 2],
    seen: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Choice {
    row: usize,
    scans: u16,
    // Both contexts already have a unique output table on all rows.
    padding: bool,
}

fn balance(ids: u128, yes: u128) -> u32 {
    (ids & yes).count_ones().min((ids & !yes).count_ones())
}

impl State {
    const NEW: Self = Self {
        ids: [ALL; 2],
        seen: 0,
    };

    fn joint(self) -> u128 {
        self.ids[0] & self.ids[1]
    }

    fn update(&mut self, table: &Table, row: usize, value: bool) -> Checked<()> {
        let &yes = table.yes.get(row).ok_or("row out of range")?;
        if self.seen >> row & 1 != 0 {
            return Err("repeated question");
        }
        let side = row / 16;
        let next = self.ids[side] & if value { yes } else { !yes };
        if next == 0 {
            return Err("inconsistent marginal");
        }
        self.ids[side] = next;
        self.seen |= 1 << row;
        Ok(())
    }
}

impl<'a> Plan<'a> {
    fn new(table: &'a Table, policy: Policy) -> Checked<Self> {
        let mut fixed = 0;
        if policy == Policy::Fixed {
            fixed = table.fixed()?;
            if fixed.count_ones() as usize != BUDGET {
                return Err("fixed budget");
            }
        }
        Ok(Self {
            table,
            policy,
            fixed,
        })
    }

    fn choose(&self, s: State) -> Checked<Choice> {
        if s.seen.count_ones() as usize >= BUDGET {
            return Err("question budget");
        }
        let joint = s.joint();
        let mut choice = Choice {
            row: (!s.seen).trailing_zeros() as usize,
            scans: 0,
            padding: false,
        };
        match self.policy {
            Policy::Fixed => {
                choice.row = (self.fixed & !s.seen).trailing_zeros() as usize;
                if choice.row >= 32 {
                    return Err("fixed rows exhausted");
                }
                return Ok(choice);
            }
            Policy::Low | Policy::Challenge
                if joint == 0 || (joint.is_power_of_two() && self.policy == Policy::Low) =>
            {
                return Ok(choice)
            }
            _ => {}
        }
        let mut best = 0;
        for (r, &yes) in self.table.yes.iter().enumerate() {
            if self.policy == Policy::Blocked && r == 16 && best > 0 {
                break;
            }
            if s.seen >> r & 1 != 0 {
                continue;
            }
            choice.scans += 1;
            let side = r / 16;
            let score = if self.policy == Policy::Blocked {
                balance(s.ids[side], yes)
            } else if joint.is_power_of_two() {
                // All pairs consistent so far form the Cartesian product.
                // The diagonal survivor never contributes a dissenting vote.
                let dissent = if joint & yes == 0 { yes } else { !yes };
                (s.ids[side] & dissent).count_ones() * s.ids[1 - side].count_ones()
            } else {
                balance(joint, yes)
            };
            if score > best {
                best = score;
                choice.row = r
            }
        }
        if self.policy == Policy::Blocked && best == 0 {
            choice.padding = true;
            choice.row = (!s.seen & 0xffff0000).trailing_zeros() as usize;
        }
        Ok(choice)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct Record {
    row: u8,
    value: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Episode {
    history: [Record; BUDGET],
    state: State,
    scans: u16,
    switches: u8,
    required: u8,
}

impl Plan<'_> {
    // Restore into a temporary state. Only after recomputing a question
    // may the labelled prefix or the live respondent supply a bit.
    fn play(
        &self,
        prefix: &[Record],
        cursor: usize,
        mut reply: impl FnMut(usize) -> bool,
    ) -> Checked<Episode> {
        if cursor != prefix.len() || cursor > BUDGET {
            return Err("bad cursor");
        }
        let mut ep = Episode {
            history: [Record::default(); BUDGET],
            state: State::NEW,
            scans: 0,
            switches: 0,
            required: 0,
        };
        for n in 0..BUDGET {
            let choice = self.choose(ep.state)?;
            let r = choice.row;
            let value = if let Some(record) = prefix.get(n) {
                if usize::from(record.row) != r {
                    return Err("replay order");
                }
                record.value
            } else {
                reply(r)
            };
            ep.state.update(self.table, r, value)?;
            if n > 0 && ep.history[n - 1].row / 16 != r as u8 / 16 {
                ep.switches += 1
            }
            ep.history[n] = Record {
                row: r as u8,
                value,
            };
            ep.scans += choice.scans;
            ep.required += u8::from(!choice.padding);
        }
        Ok(ep)
    }
}

#[path = "active_eval/census.rs"]
mod census;

fn main() -> Checked<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--robust" => return academia::robust::run(),
        [flag] if flag == "--academia" => return academia::run(None, None),
        [flag, dir] if flag == "--academia-save" => return academia::run(Some(dir.as_ref()), None),
        [flag, file, digest] if flag == "--academia-resume" => {
            return academia::run(None, Some((file.as_ref(), digest)))
        }
        _ => {}
    }
    if let [flag] = args.as_slice() {
        if flag == "--curve" {
            return archive::relevance::curve::run(None);
        }
        if flag == "--reuse" {
            return archive::relevance::reuse::run();
        }
        if flag == "--index-marginal" {
            return archive::relevance::credit::order::switching::marginal::run();
        }
        if flag == "--index" || flag == "--index-cost" {
            return archive::relevance::credit::order::switching::run(flag == "--index-cost");
        }
    }
    if matches!(args.as_slice(), [flag] if flag=="--order-cost") {
        return archive::relevance::credit::order::run(true);
    }
    if matches!(args.as_slice(), [flag] if flag=="--order") {
        return archive::relevance::credit::order::run(false);
    }
    if matches!(args.as_slice(), [flag] if flag=="--credit") {
        return archive::relevance::credit::run();
    }
    if matches!(args.as_slice(), [flag] if flag=="--relevance-active") {
        return archive::relevance::active::run();
    }
    if matches!(args.as_slice(), [flag] if flag=="--relevance") {
        return archive::relevance::run();
    }
    if matches!(args.as_slice(), [flag] if flag=="--archive-shadow") {
        return archive::shadow();
    }
    if matches!(args.as_slice(), [flag] if flag=="--archive") {
        return archive::census();
    }
    if matches!(args.as_slice(), [flag] if flag == "--archive-health") {
        return archive::health();
    }
    if let [flag, dir] = args.as_slice() {
        if flag == "--curve-save" {
            return archive::relevance::curve::run(Some(dir.as_ref()));
        }
        if flag == "--archive-demo" {
            return archive::store::demo(dir.as_ref());
        }
    }
    if let [flag, dir, digest] = args.as_slice() {
        if flag == "--curve-resume" {
            return archive::relevance::curve::resume(dir.as_ref(), digest);
        }
        if flag == "--archive-resume" {
            return archive::store::resume(dir.as_ref(), digest);
        }
    }
    let table = Table::build()?;
    table.validate()?;
    match args.as_slice() {
        [] => census::census(&table, false, false),
        [flag,mode] if flag == "--context-cost" => context::measure(mode),
        [flag] if flag == "--context" => context::run(),
        [flag] if flag == "--context-resume" => context::resume(),
        [flag] if flag == "--context-design" => census::design(&table),
        [flag] if flag == "--audit" => census::census(&table, false, true),
        [flag] if flag == "--shift" => census::census(&table, true, false),
        [flag, name] if flag == "--cost" => census::cost(&table, name),
        _ => Err("usage: active_eval [--robust | --academia | --academia-save NEW_DIR | --academia-resume FILE DIGEST | --curve | --curve-save NEW_DIR | --curve-resume IMAGE DIGEST | --reuse | --index | --index-cost | --index-marginal | --order | --order-cost | --credit | --relevance | --relevance-active | --archive | --archive-shadow | --archive-health | --archive-demo NEW_DIR | --archive-resume DIR DIGEST | --context-cost Full|One|Two | --context | --context-resume | --context-design | --audit | --shift | --cost Fixed|Low|Challenge|Blocked]"),
    }
}
