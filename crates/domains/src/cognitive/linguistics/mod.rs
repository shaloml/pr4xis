// `composed` grounds loaded `.prx` ontologies into the English lexicon and
// presents the union as one `LexicalReasoner`. It consumes `pr4xis-runtime`'s
// `RuntimeOntology` (a std crate), so it is `std`-gated — consistent with the
// crate's other std-only surfaces. The WASM build enables `std` via `prx`, so
// the browser chat still gets it.
pub mod comparison_relation_lexicon;
#[cfg(feature = "std")]
pub mod composed;
pub mod conceptnet;
pub mod english;
pub mod framenet;
// Recovers a satellite lexicon's missing interlingual index from its GLOSSES,
// against a reference `Lexicon` — the one prerequisite a gloss-anchored
// satellite needs before the ILI-pullback can give it a taxonomy. Names no
// language: script, closed class and sense inventory all come from the
// reference lexicon passed in.
pub mod gloss_anchor;
// Hebrew — the second natural-language value of the shared `Lexicon` type,
// built by the emit-time ILI-pullback against English (see its module doc).
pub mod hebrew;
// A string interner for lexical surfaces (a `no_std`+`alloc` mechanism, hence
// ungated) — used by `composed` to key its union lookup on `Symbol` handles
// instead of duplicating every surface as an owned `String`.
pub mod interner;
pub mod lambek;
pub mod language;
pub mod lemon;
pub mod lexicon;

pub mod morphology;
pub mod nlp_task;
pub mod orthography;
pub mod pipeline;
pub mod pragmatics;
pub mod predicate_lexicon;
pub mod presupposition_trigger_lexicon;
pub mod propbank;
// The `LexicalReasoner` surface — the concept-query trait the chat is typed on.
// Neutral, not `english::`: it exists precisely so implementors other than
// English (`composed`, and any further lexicon) can satisfy it.
pub mod reasoner;
pub mod relation_lexicon;
pub mod scope_predicate_lexicon;
pub mod semantics;
pub mod sumo;
pub mod symbols;
pub mod text;
pub mod verbal_relation_lexicon;
pub mod verbnet;
pub mod wordnet;
