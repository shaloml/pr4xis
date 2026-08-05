//! Fail-closed decision policy — the inversion that turns pr4xis's *Honest*
//! guarantee into a filter.
//!
//! In a reasoning engine, abstention is safe: what cannot be grounded is left
//! ungrounded rather than confabulated. For a leak-prevention filter that
//! default is exactly wrong — "not grounded" would mean "passed through". So the
//! filter *inverts the sign of abstention*: abstain maps to **block**, not to
//! pass. The only content that flows is content positively grounded as a
//! non-identifier, or an identifier that has been redacted.
//!
//! This module is the whole decision surface, and it is deliberately tiny: the
//! hard part is upstream (detection and gap-detection); the decision itself must
//! be trivial, total, and provably fail-closed.

/// What the upstream detection + gap-detection produced for a span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetectionOutcome {
    /// Positively grounded as one of the 18 identifier categories.
    GroundedIdentifier,
    /// Positively grounded as *not* any identifier (proof it is safe).
    GroundedNonIdentifier,
    /// The detector saw a candidate but could not ground it (Honest abstain).
    Abstained,
    /// The adjunction gap-detection found a span that maps to no category.
    Unmapped,
}

/// What the filter does with a span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterAction {
    /// Remove or mask the span; a confirmed identifier.
    Redact,
    /// Refuse the payload; uncertainty resolved against disclosure.
    Block,
    /// Allow the span through; only for spans proven safe.
    Pass,
}

/// The fail-closed decision. Total, deterministic, and the single place the
/// policy lives.
pub fn decide(outcome: DetectionOutcome) -> FilterAction {
    match outcome {
        DetectionOutcome::GroundedIdentifier => FilterAction::Redact,
        DetectionOutcome::GroundedNonIdentifier => FilterAction::Pass,
        // Honest abstention, inverted: uncertain -> block.
        DetectionOutcome::Abstained => FilterAction::Block,
        // Gap-detection surfaced an unmapped span -> block.
        DetectionOutcome::Unmapped => FilterAction::Block,
    }
}

/// The fail-closed invariant: the *only* outcome that yields `Pass` is a span
/// positively grounded as a non-identifier. Everything else is redacted or
/// blocked. This is what "fail closed" means, stated as a checkable property.
pub fn is_fail_closed(outcome: DetectionOutcome) -> bool {
    match decide(outcome) {
        FilterAction::Pass => outcome == DetectionOutcome::GroundedNonIdentifier,
        FilterAction::Redact | FilterAction::Block => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_OUTCOMES: [DetectionOutcome; 4] = [
        DetectionOutcome::GroundedIdentifier,
        DetectionOutcome::GroundedNonIdentifier,
        DetectionOutcome::Abstained,
        DetectionOutcome::Unmapped,
    ];

    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn abstain_and_unmapped_block() {
        // The inversion: uncertainty never passes.
        assert_eq!(decide(DetectionOutcome::Abstained), FilterAction::Block);
        assert_eq!(decide(DetectionOutcome::Unmapped), FilterAction::Block);
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn grounded_identifier_is_redacted() {
        assert_eq!(
            decide(DetectionOutcome::GroundedIdentifier),
            FilterAction::Redact
        );
    }

    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn only_proven_safe_passes() {
        // Pass is reachable from exactly one outcome.
        let passing: Vec<_> = ALL_OUTCOMES
            .iter()
            .filter(|o| decide(**o) == FilterAction::Pass)
            .collect();
        assert_eq!(passing, vec![&DetectionOutcome::GroundedNonIdentifier]);
    }

    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn every_outcome_is_fail_closed() {
        for o in ALL_OUTCOMES {
            assert!(is_fail_closed(o), "{o:?} violates the fail-closed invariant");
        }
    }
}
