//! Quantity and custody operations on a host's own item instances.
//! The host decides which instances can be combined and assigns new identities.
pub trait Stack: Clone {
    fn count(&self) -> u8;
    fn set_count(&mut self, count: u8);
    fn compatible(&self, other: &Self) -> bool;
}

/// Move whole units into compatible stacks in order. Returns the remainder,
/// keeping its identity. Invalid counts leave all inputs unchanged.
pub fn merge<S: Stack>(
    stacks: &mut [S],
    mut incoming: S,
    limit: u8,
) -> Result<Option<S>, InvalidCount> {
    if !(1..=limit).contains(&incoming.count())
        || stacks
            .iter()
            .any(|s| s.compatible(&incoming) && !(1..=limit).contains(&s.count()))
    {
        return Err(InvalidCount);
    }
    let mut remaining = incoming.count();
    for stack in stacks.iter_mut().filter(|s| s.compatible(&incoming)) {
        let n = remaining.min(limit - stack.count());
        stack.set_count(stack.count() + n);
        remaining -= n;
        if remaining == 0 {
            return Ok(None);
        }
    }
    incoming.set_count(remaining);
    Ok(Some(incoming))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidCount;

/// Remove units from one eligible stack. Only a split creates a new identity.
/// An unavailable instance or invalid quantity has no effect.
pub fn take<S: Stack>(
    stacks: &mut Vec<S>,
    eligible: impl FnMut(&S) -> bool,
    count: u8,
    assign_identity: impl FnOnce(&mut S),
) -> Option<S> {
    let index = stacks.iter().position(eligible)?;
    let stack = &mut stacks[index];
    if count == 0 || count > stack.count() {
        return None;
    }
    if count == stack.count() {
        return Some(stacks.remove(index));
    }
    stack.set_count(stack.count() - count);
    let mut taken = stack.clone();
    taken.set_count(count);
    assign_identity(&mut taken);
    Some(taken)
}

/// Assign a free or occupied slot, displacing any equipment it conflicts with.
/// Check the host's requirements before changing the loadout.
pub fn equip<T, Slot: Copy>(
    items: &mut [T],
    index: usize,
    slot: Slot,
    allowed: impl FnOnce(&T, &[T]) -> bool,
    conflicts: impl Fn(&T) -> bool,
    worn: impl Fn(&mut T) -> &mut Option<Slot>,
) -> bool {
    if !items.get(index).is_some_and(|item| allowed(item, items)) {
        return false;
    }
    for (i, item) in items.iter_mut().enumerate() {
        if i == index {
            *worn(item) = Some(slot);
        } else if conflicts(item) {
            *worn(item) = None;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Lot(u8, u8, bool);
    impl Stack for Lot {
        fn count(&self) -> u8 {
            self.1
        }
        fn set_count(&mut self, count: u8) {
            self.1 = count
        }
        fn compatible(&self, other: &Self) -> bool {
            self.2 == other.2
        }
    }

    proptest! {
        #[test]
        fn transfer_conserves_units(count in 1u8..=255, n in 0u8..=255, available in 1u8..=255) {
            let mut stock = vec![Lot(1,count,true),Lot(2,available,false)];
            let before = stock.clone();
            let Some(removed) = take(&mut stock,|s|s.0==1,n,|s|s.0=3) else {
                prop_assert!(n==0 || n>count);
                prop_assert_eq!(stock, before);
                return Ok(());
            };
            prop_assert_eq!(removed.0, if n==count {1}else{3});
            prop_assert_eq!(removed.count(),n);
            if let Some(s)=merge(&mut stock,removed,255).unwrap() {
                stock.push(s);
            }
            stock.sort_by_key(|s|s.0);
            prop_assert_eq!(stock,before);
        }
    }
}
