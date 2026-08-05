//! HIPAA Safe Harbor — an architecture spine for a de-identification filter,
//! honest about where its guarantee ends.
//!
//! **This is a scaffold for human review, not a shipping de-identifier.** It
//! encodes the *shape* of the problem and the *place* of each component, and it
//! makes the honest thesis a machine-checked theorem. It does not detect PHI in
//! free text — see [`ontology`] for why that ceiling is not pr4xis's to raise.
//!
//! # The claim, stated plainly
//!
//! No tool de-identifies free text with a 100% guarantee, and pr4xis does not
//! change that. What pr4xis *can* do that a black-box engine cannot: make the
//! residual risk **legible, bounded, and proof-carrying**. It owns the
//! deterministic part of the problem outright and it says exactly where the
//! irreducible part begins.
//!
//! # The spine
//!
//! ```text
//!   text ─▶ [ layered detection ] ─▶ [ type classification ] ─▶ [ gap detection ]
//!                (ensemble)              (functor: span→18)        (adjunction unit/counit)
//!                                                                          │
//!                                                             unmapped span│
//!                                                                          ▼
//!                                          [ fail-closed decision ] ◀── abstain
//!                                          grounded id ─▶ redact
//!                                          abstain/unmapped ─▶ block
//!                                                    │
//!                                       category R   ▼
//!                                    [ contextual risk quantification ]  (statistical; Expert Determination)
//!                                                    │
//!                                                    ▼
//!                                          [ redaction ] ─▶ [ audit proof + residual-risk map ]
//! ```
//!
//! - **Layered detection** is *not* pr4xis. It is an ensemble (format grammars,
//!   gazetteers, an NER model) whose union maximises recall. pr4xis's own
//!   linguistic stack (Lambek parsing, morphology, POS) is one strong layer,
//!   especially for the format-bound categories, but it is a layer, not the whole.
//! - **Type classification** is the functor: each detected span maps to one of
//!   the 18 categories, law-checked so the mapping preserves structure.
//! - **Gap detection** is the adjunction: the round-trip unit/counit surfaces
//!   spans that map to *no* category. That gap is the fail-closed trigger — the
//!   engine's native "I could not ground this" signal, repurposed.
//! - **Fail-closed decision** ([`policy`]) inverts Honest abstention: uncertain
//!   maps to block, never to pass.
//! - **Contextual risk quantification** is where category R lives. It is
//!   statistical, population-relative, and outside any finite ontology. Here the
//!   honest posture is Expert Determination: quantify the residual, do not claim
//!   to have removed it.
//!
//! # What is real here vs. what is design
//!
//! - Real, compiling, tested: the [`ontology`] (18 categories + the tractability
//!   / residual-risk classification + the axioms witnessing the trichotomy) and
//!   the [`policy`] (the fail-closed decision surface).
//! - Design, described in `README.md` and the doc above: the detector ensemble,
//!   the surface-text→category functor, the adjunction, the statistical category-R
//!   component, and the Claude Code `PreToolUse` hook that consumes the decision.
//!
//! The functor and adjunction are described rather than implemented because they
//! require a concrete surface-text source ontology to map *from*; scaffolding
//! that faithfully is the next step, and it is called out in `README.md`.

pub mod ontology;
pub mod policy;
