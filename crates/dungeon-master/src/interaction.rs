//! Instance-local changes and dependencies. The host chooses which actions can
//! change a given instance and which consequences depend on the route taken.
use serde::{Deserialize, Serialize};

/// The successful cause stays attached to the affected instance. Attempts
/// belong to the actor's retry policy and cannot overwrite a completed change.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gate<A> {
    #[default]
    Pending,
    Resolved(A),
}
impl<A> Gate<A> {
    pub fn resolved(&self) -> bool {
        matches!(self, Self::Resolved(_))
    }
    pub fn resolve(&mut self, action: A) -> bool {
        if self.resolved() {
            return false;
        }
        *self = Self::Resolved(action);
        true
    }
}

/// Custody belongs to the instance, so transfers never copy the object.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Custody<Owner> {
    #[default]
    InPlace,
    Held(Owner),
}
impl<O: Eq> Custody<O> {
    pub fn transfer(&mut self, from: Self, to: Self) -> bool {
        if *self != from || from == to {
            return false;
        }
        *self = to;
        true
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Progress {
    pub met: usize,
    pub required: usize,
    pub dependent: bool,
}
impl Progress {
    /// Evaluate a conjunction with an optional set of alternatives. A result
    /// depends on a particular cause only if every satisfied route uses it.
    pub fn evaluate<T>(
        all: &[T],
        any: &[T],
        holds: impl Fn(&T) -> bool,
        depends: impl Fn(&T) -> bool,
    ) -> Self {
        let alternative = any.iter().any(&holds);
        Self {
            met: all.iter().filter(|t| holds(t)).count() + usize::from(alternative),
            required: all.len() + usize::from(!any.is_empty()),
            dependent: all.iter().any(&depends)
                || any.iter().any(&depends) && !any.iter().any(|c| holds(c) && !depends(c)),
        }
    }
    pub fn complete(self) -> bool {
        self.required > 0 && self.required == self.met
    }
}
