//! An identity to know something by after it was handed to a job: which open wallet, which state
//! of its inputs, which running job.

use std::sync::Arc;

/// Equal to its own clones and to nothing else. It is no number, so no two of them can meet, not
/// even those of two wallets opened one after the other: a job that keeps a clone keeps the
/// identity from being given again.
#[derive(Clone, Debug)]
pub struct Identity(Arc<()>);

impl Identity {
    /// A new one, equal to none before it.
    #[must_use]
    pub fn new() -> Self {
        Identity(Arc::new(()))
    }
}

impl Default for Identity {
    fn default() -> Self {
        Identity::new()
    }
}

impl PartialEq for Identity {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Identity {}

#[cfg(test)]
mod tests {
    use super::Identity;

    #[test]
    fn an_identity_equals_its_clones_only() {
        let a = Identity::new();
        assert_eq!(a, a.clone());
        assert_ne!(a, Identity::new());
        assert_ne!(Identity::default(), Identity::default());
    }
}
