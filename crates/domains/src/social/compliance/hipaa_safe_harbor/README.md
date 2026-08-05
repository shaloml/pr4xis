# HIPAA Safe Harbor

An architecture spine for a de-identification filter, honest about where its
guarantee ends. This is a scaffold for human review, not a shipping
de-identifier.

## The one-sentence claim

No tool de-identifies free text with a 100% guarantee, pr4xis included, but
pr4xis can do something the black-box engines cannot: own the deterministic part
of the problem outright, and make the residual risk on the rest legible,
bounded, and proof-carrying.

## Why "100% safe" is not on the table

Safe Harbor (45 CFR 164.514(b)(2)) requires removing 18 categories of
identifier from free text. The hard part is never applying the rule. It is
**recognising** the identifier in the text, which is an open-world recognition
problem. The regulator even wrote the openness into the law: category R is "any
other unique identifying number, characteristic, or code." A category defined as
"anything else that identifies" cannot be closed by any finite ontology.

So the honest posture is not "we reach 100%". It is "here is exactly the part we
close with a proof, and here is exactly where the irreducible residual begins".

## The trichotomy (encoded and machine-checked in `ontology.rs`)

The 18 categories are not one kind of problem. They split three ways, and the
split is what determines what pr4xis can promise.

| Class | Categories | Detection | Residual risk |
|---|---|---|---|
| Format-bound | dates, phone, fax, email, SSN, MRN, beneficiary #, account #, cert/license #, vehicle #, device #, URL, IP | deterministic grammar, with a proof | none within format scope |
| Open-class | names, geographic subdivisions | layered detection plus fail-closed fallback | bounded, not eliminated |
| Perceptual | biometric prints, full-face photos | not present in text, block the payload | bounded |
| Statistical / contextual | category R (the catch-all) | population-relative uniqueness | irreducible by a finite ontology |

The axioms `FormatBoundIdentifiersAreDeterministic`, `OpenClassIsHeuristicBounded`,
and `CatchAllIsStatisticalIrreducible` witness each row. They are checked at test
time like every other pr4xis axiom.

The distinction that matters: format-bound is a **wall of size**, which
ontologies and layers push back. Category R is a **wall of kind**, which they do
not, because uniqueness is a statistical property of a population, not a
deductive property of a sentence.

## The spine, stage by stage

```
  text
    |
    v
  [ layered detection ]        ensemble: format grammars + gazetteers + NER
    |                          union of detectors, recall-maximising
    v                          NOT pr4xis alone; pr4xis is one strong layer
  [ type classification ]      functor: each span maps to one of the 18 categories
    |                          law-checked so the mapping preserves structure
    v
  [ gap detection ]            adjunction unit/counit: surfaces spans that map
    |                          to NO category  ->  the fail-closed trigger
    v
  [ fail-closed decision ]     grounded identifier   -> redact
    |                          abstained / unmapped   -> block
    v                          (Honest abstention inverted: uncertain never passes)
  [ contextual risk quant. ]   category R only: statistical estimate of
    |                          population uniqueness. Expert Determination
    v                          territory. Quantify the residual, do not claim zero.
  [ redaction ]
    |
    v
  [ audit proof + residual-risk map ]
```

### Where pr4xis is genuinely strong

- **Format-bound categories.** A deterministic grammar recognises everything
  matching the format and proves it. Determinism and a proof path are exactly
  what a statistical engine cannot give here.
- **Gap detection as the fail-closed signal.** pr4xis's native mechanism is the
  adjunction whose unit/counit gap names "what did not map". For a filter, an
  unmapped span is precisely the thing to block. The mechanism and the need line
  up without forcing.
- **Abstention inverted.** The Honest guarantee ("leave ungrounded rather than
  confabulate") becomes useful the moment abstain maps to block instead of pass.
  See `policy.rs`.
- **The residual-risk map.** Every decision carries its proof, and the output
  states which spans were closed deterministically and which fell back to
  heuristic or statistical judgment. A black-box engine returns "redacted" and
  hides where it is weak. This one points at its own residual.

### Where pr4xis is not the answer

- **The detector for open-class categories.** Recognising a novel name or a rare
  place name is open-world. pr4xis is a layer here, not the ceiling. The overall
  recall of the system is bounded by the detector ensemble, not by pr4xis.
- **Category R.** Statistical, population-relative, irreducible by a finite
  ontology. The correct home for it is the Expert Determination method, where the
  residual risk is measured, not proven away.

## What is code vs. what is design

Real, compiling, tested in this directory:

- `ontology.rs` — the 18 categories, the tractability and residual-risk
  qualities, and the three axioms that witness the trichotomy.
- `policy.rs` — the fail-closed decision surface (grounded to redact, abstain and
  unmapped to block, only proven-safe passes) with its invariant test.

Described here as the next steps, not yet implemented:

1. **A surface-text source ontology.** The functor needs a category to map
   *from*: tokens or spans carrying morphosyntactic and format features. pr4xis's
   linguistics stack (`cognitive/linguistics`) supplies most of the raw material.
2. **The `SurfaceText -> HipaaSafeHarbor` functor** with `assert_functor_laws`,
   plus its reverse and the `Adjunction` impl, so gap detection becomes real
   rather than described.
3. **The detector ensemble adapters.** Thin wrappers that turn each layer's
   output into `DetectionOutcome` values for `policy::decide`.
4. **The category-R statistical component.** A population model that estimates
   uniqueness for quasi-identifier combinations and emits a quantified residual.
5. **The Claude Code hook.** A `PreToolUse` hook that runs the pipeline over
   outgoing content and blocks the tool call on any `FilterAction::Block` or on
   any un-redactable `FilterAction::Redact`. The hook can block 100% of what the
   pipeline flags. It cannot flag 100% of what exists. That gap is the honest
   subject of this whole scaffold.

## References

- US HHS (2013), HIPAA Privacy Rule, 45 CFR 164.514(b)(2), Safe Harbor standard.
- US HHS (2012), Guidance Regarding Methods for De-identification of Protected
  Health Information, Safe Harbor vs Expert Determination.
- Sweeney (2002), "k-anonymity: a model for protecting privacy", IJUFKS
  10(5):557-570.
- El Emam and Malin (2015), "Concepts and Methods for De-identifying Clinical
  Trial Data".
