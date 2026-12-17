use super::*;
use std::mem::size_of;

#[derive(Default, Debug)]
struct Votes {
    answered: u32,
    ones: u32,
}
impl Votes {
    fn add(&mut self, r: usize, ids: u128, yes: u128) {
        if ids != 0 && (ids & yes == 0 || ids & !yes == 0) {
            self.answered |= 1 << r;
            if ids & yes != 0 {
                self.ones |= 1 << r
            }
        }
    }
}

fn votes(t: &Table, s: State) -> (Votes, Votes) {
    let (mut joint, mut local) = (Votes::default(), Votes::default());
    for (r, &yes) in t.yes.iter().enumerate() {
        if s.seen >> r & 1 != 0 {
            continue;
        }
        joint.add(r, s.joint(), yes);
        // Both marginals are nonempty. Every local ID has a partner.
        local.add(r, s.ids[r / 16], yes);
    }
    (joint, local)
}

fn speaker(a: usize, b: usize, axis: usize) -> impl Fn(usize) -> bool {
    move |r| oracle(if r & axis == 0 { a } else { b }, r)
}

pub(super) fn census(t: &Table, shift: bool, audit: bool) -> Checked<()> {
    let mut cuts = 0;
    let mut invalid = [0; 4];
    eprintln!(
        "table={} state={} plan={} history={} episode={} bytes",
        size_of::<Table>(),
        size_of::<State>(),
        size_of::<Plan>(),
        size_of::<[Record; BUDGET]>(),
        size_of::<Episode>()
    );
    if !audit {
        println!("left,right,arm,path,labels,seen,first,second,scans,switches,nonpadding,joint,joint_ones,local,local_ones,truth");
    }
    for (index, policy) in POLICIES.into_iter().enumerate() {
        let plan = Plan::new(t, policy)?;
        for a in 0..81 {
            for b in 0..81 {
                let reply = speaker(a, b, if shift { 8 } else { 16 });
                let ep = match plan.play(&[], 0, &reply) {
                    Err("inconsistent marginal") if shift => {
                        invalid[index] += 1;
                        continue;
                    }
                    other => other?,
                };
                if audit {
                    for cut in 0..=BUDGET {
                        let resumed = plan.play(&ep.history[..cut], cut, &reply)?;
                        if ep != resumed {
                            return Err("replay mismatch");
                        }
                        cuts += 1;
                    }
                }
                let s = ep.state;
                let [left, right] = s.ids;
                let (joint, local) = votes(t, s);
                let mut truth = 0u32;
                for r in 0..32 {
                    if s.seen >> r & 1 == 0 && reply(r) {
                        truth |= 1 << r
                    }
                }
                if a == b && s.joint() != 1 << a {
                    return Err("lost stable identity");
                }
                if !shift {
                    if left & (1 << a) == 0
                        || right & (1 << b) == 0
                        || local.ones != truth & local.answered
                    {
                        return Err("wrong local fit");
                    }
                    if s.joint() != 0
                        && (joint.answered & local.answered != local.answered
                            || joint.ones & local.answered != local.ones)
                    {
                        return Err("joint and pair votes disagree");
                    }
                    if policy == Policy::Blocked
                        && (ep.switches != 1 || ep.required > 13 || local.answered != !s.seen)
                    {
                        return Err("incomplete blocked split");
                    }
                    if matches!(policy, Policy::Challenge | Policy::Blocked)
                        && s.joint() != 0
                        && (!s.joint().is_power_of_two()
                            || local.answered != !s.seen
                            || joint.ones != truth)
                    {
                        return Err("ambiguous accepted function");
                    }
                }
                if !audit {
                    let mut path = 0u128;
                    let mut labels = 0u32;
                    for item in ep.history {
                        path = path << 5 | u128::from(item.row);
                        labels |= u32::from(item.value) << item.row;
                    }
                    println!("{a},{b},{policy:?},{path:018x},{labels:08x},{:08x},{left:021x},{right:021x},{},{},{},{:08x},{:08x},{:08x},{:08x},{truth:08x}",s.seen,ep.scans,ep.switches,ep.required,joint.answered,joint.ones,local.answered,local.ones);
                }
            }
        }
    }
    eprintln!("cuts={cuts} invalid {POLICIES:?}={invalid:?}");
    Ok(())
}

pub(super) fn cost(t: &Table, name: &str) -> Checked<()> {
    let policy = POLICIES
        .into_iter()
        .find(|p| format!("{p:?}") == name)
        .ok_or("unknown policy")?;
    let plan = Plan::new(t, policy)?;
    let mut digest = blake3::Hasher::new();
    for a in 0..81 {
        for b in 0..81 {
            let ep = plan.play(&[], 0, speaker(a, b, 16))?;
            for item in ep.history {
                digest.update(&[item.row, u8::from(item.value)]);
            }
            for ids in ep.state.ids {
                digest.update(&ids.to_le_bytes());
            }
            let (joint, local) = votes(t, ep.state);
            for mask in [joint.answered, joint.ones, local.answered, local.ones] {
                digest.update(&mask.to_le_bytes());
            }
        }
    }
    println!("{}", digest.finalize());
    Ok(())
}

// Fixed schedules from PR9-CONTEXT. Unlike an adaptive episode this
// diagnostic can observe the entire table or leave several joint IDs.
fn fixed_case(t: &Table, mask: u32, reply: impl Fn(usize) -> bool) -> Checked<(u128, u32, u32)> {
    let mut s = State::NEW;
    for r in 0..32 {
        if mask >> r & 1 != 0 {
            s.update(t, r, reply(r))?;
        }
    }
    let (joint, _) = votes(t, s);
    let mut hits = 0;
    for r in 0..32 {
        if joint.answered >> r & 1 != 0 {
            hits += u32::from((joint.ones >> r & 1 != 0) == reply(r));
        }
    }
    Ok((s.joint(), hits, joint.answered.count_ones()))
}

pub(super) fn design(t: &Table) -> Checked<()> {
    let design = t.fixed()?;
    let low = |m: u32| (1u32 << m.count_ones()) - 1;
    let first = low(design & 65535) | (low(design >> 16) << 16);
    println!("left,right,arm,mask,labels,ids,singleton,hits,answers");
    for a in 0..81 {
        for b in 0..81 {
            for (arm, mask) in [("First", first), ("Design", design), ("All", u32::MAX)] {
                let (ids, hits, answers) = fixed_case(t, mask, speaker(a, b, 16))?;
                if a == b
                    && (ids & (1 << a) == 0
                        || hits != answers
                        || (arm != "First" && !ids.is_power_of_two()))
                {
                    return Err("clean identification failure");
                }
                let single = if ids.is_power_of_two() {
                    ids.trailing_zeros() as i32
                } else {
                    -1
                };
                println!(
                    "{a},{b},{arm},{mask:08x},{},{ids:021x},{single},{hits},{answers}",
                    mask.count_ones()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_design_distinguishes_functions_but_not_speakers() {
        let t = Table::build().unwrap();
        let mask = t.fixed().unwrap();
        let (mut silent, mut third) = (0, 0);
        for a in 0..81 {
            assert_eq!(
                fixed_case(&t, mask, speaker(a, a, 16)),
                Ok((1 << a, 18, 18))
            );
            for b in 0..81 {
                let (ids, hits, answers) = fixed_case(&t, u32::MAX, speaker(a, b, 16)).unwrap();
                assert_eq!((hits, answers), (0, 0));
                if a != b && ids != 0 {
                    assert!(ids.is_power_of_two());
                    silent += 1;
                    third += usize::from(ids & ((1 << a) | (1 << b)) == 0);
                }
            }
        }
        assert_eq!((silent, third), (96, 6));
    }

    #[test]
    fn wrong_context_assignment_can_fool_both_votes() {
        let t = Table::build().unwrap();
        let reply = speaker(0, 3, 8);
        let ep = Plan::new(&t, Policy::Challenge)
            .unwrap()
            .play(&[], 0, &reply)
            .unwrap();
        assert_eq!(ep.state.joint(), 1);
        assert!(reply(27));
        assert_eq!(ep.state.seen & (1 << 27), 0);
        let (joint, local) = votes(&t, ep.state);
        for v in [joint, local] {
            assert_ne!(v.answered & (1 << 27), 0);
            assert_eq!(v.ones & (1 << 27), 0);
        }
    }

    #[test]
    fn blocked_splits_recover_the_function_across_every_pair() {
        let t = Table::build().unwrap();
        let plan = Plan::new(&t, Policy::Blocked).unwrap();
        let mut lengths = [0; BUDGET + 1];
        let mut rejected = 0;
        for a in 0..81 {
            for b in 0..81 {
                let reply = speaker(a, b, 16);
                let ep = plan.play(&[], 0, &reply).unwrap();
                let (joint, local) = votes(&t, ep.state);
                lengths[usize::from(ep.required)] += 1;
                assert_eq!(ep.switches, 1);
                assert_eq!(local.answered, !ep.state.seen);
                for r in 0..32 {
                    if ep.state.seen >> r & 1 == 0 {
                        assert_eq!(local.ones >> r & 1 != 0, reply(r));
                    }
                }
                if ep.state.joint() == 0 {
                    assert_eq!(joint.answered, 0);
                    rejected += 1;
                } else {
                    assert_eq!(joint.ones, local.ones);
                    assert_eq!(joint.answered, local.answered);
                }
            }
        }
        assert_eq!(rejected, 6384);
        assert_eq!(&lengths[10..], &[147, 2350, 3040, 1024, 0]);
    }
}
