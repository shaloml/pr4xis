//! The lexical-reasoning surface — the closed set of concept-level queries the
//! chat pipeline issues, as a trait that any reasoner can satisfy.
//!
//! This trait lives HERE, in neutral linguistics space, rather than in
//! [`english`](super::english) — because its whole reason for existing is to be
//! satisfied by things that are NOT English. Its own doc says so: re-typing the
//! pipeline onto the trait "is what lets a COMPOSED ontology (English ⊕ a loaded
//! corpus) later satisfy the same interface". A trait defined so that
//! non-English implementors can exist should not be reachable only through
//! `english::`. [`ComposedReasoner`](super::composed::ComposedReasoner) already
//! implements it, and it is not English.
//!
//! English remains the canonical implementor — the methods still mirror its
//! inherent query API 1:1, and `english::LexicalReasoner` still resolves (the
//! re-export is preserved), so this move is invisible to every consumer.
//!
//! The concept id and view types the trait quantifies over are still the
//! substrate's ([`ConceptId`], [`ConceptView`]); this module takes no position
//! on them beyond naming them in the signatures.

#[allow(unused_imports)]
use alloc::{string::String, vec::Vec};

use pr4xis::ontology::meta::OntologyName;
use pr4xis_runtime::ontology::{ConceptRef, subsumption_kind};

use crate::cognitive::linguistics::english::concept_store::ConceptView;
use crate::cognitive::linguistics::english::ontology::ConceptId;
use crate::formal::math::quantity::value::Quantity;

/// The lexical-reasoning surface the chat pipeline queries — the closed set of
/// English operations it actually uses. Re-typing the pipeline onto this trait
/// (instead of the concrete `English`) is what lets a COMPOSED ontology
/// (English ⊕ a loaded corpus) later satisfy the same interface. English is the
/// canonical implementor; the methods mirror its inherent query API 1:1.
pub trait LexicalReasoner {
    fn lookup(&self, word: &str) -> &[ConceptId];
    fn concept(&self, id: ConceptId) -> Option<ConceptView<'_>>;
    fn concept_by_synset(&self, synset_id: &str) -> Option<ConceptView<'_>>;
    fn parents(&self, id: ConceptId) -> &[ConceptId];
    fn children(&self, id: ConceptId) -> &[ConceptId];
    fn is_a(&self, child: ConceptId, ancestor: ConceptId) -> bool;
    /// The reflexive-transitive is-a image of `id` — every ancestor (hypernym)
    /// reachable up the taxonomy, including `id` itself, ordered nearest-first.
    ///
    /// This is a REQUIRED method, not a defaulted breadth-first ascent: every
    /// implementor must answer it from its OWN materialized reachability closure
    /// (the reasoner owns the closure; reachability is never re-derived per
    /// query). The previous per-query BFS default has been eliminated — there is
    /// no hand-walk fallback anywhere on this surface.
    fn ancestors(&self, id: ConceptId) -> Vec<ConceptId>;
    /// The lowest common ancestor of `a` and `b` — the nearest shared hypernym,
    /// or `None` if they share none. The LATTICE MEET over the implementor's
    /// materialized closure (`strict_ancestors(b) ∩ ancestors(a)`, nearest-
    /// first), a categorical op over the materialized set — REQUIRED, never a
    /// hand-BFS.
    fn common_ancestor(&self, a: ConceptId, b: ConceptId) -> Option<ConceptId>;
    /// The ORDERED hypernym chain from `child` up to and including `ancestor` —
    /// `[child, …intermediate hypernyms…, ancestor]`, nearest-first — when
    /// `child` is-a `ancestor`, else `None`. This is the is-a EVIDENCE/
    /// justification path, owned by the reasoner's closure rather than
    /// hand-walked by a consumer. Read off the materialized closure (the chain is
    /// the ancestors of `child` that are themselves at-or-below `ancestor`,
    /// ordered by is-a distance), never a `0..N` parent loop.
    fn ancestor_chain(&self, child: ConceptId, ancestor: ConceptId) -> Option<Vec<ConceptId>>;
    fn concept_count(&self) -> Quantity;

    /// The maximum number of whitespace-separated words in any surface this
    /// reasoner can resolve — the window the chat's multi-token recognizer scans
    /// to collapse a multi-word surface (a loaded citation/label, a WordNet
    /// collocation) into one lookup unit. Defaults to `1` (a single-word lexicon
    /// like embedded English's primary path → the recognizer is a no-op, so the
    /// single-token pipeline is unchanged); a composed reasoner that holds
    /// multi-word surfaces overrides it with its real maximum.
    fn max_surface_words(&self) -> usize {
        1
    }

    /// The [`ConditionalRule`](crate::social::judicial::conditional_rule::ConditionalRule)
    /// governing `predicate` when asked about `object`, if a loaded
    /// registry has grounded one — e.g. `predicate` "eligible for" and
    /// `object` naming an asset transfer → the Medicaid asset-transfer rule
    /// extracted from 42 U.S.C. § 1396p(c)(1)(A). `object` is REQUIRED, not
    /// optional: a real registry entry is topically narrow (this one is
    /// specifically about asset transfers, not general program eligibility),
    /// so matching on `predicate` alone would confidently attach a rule to
    /// unrelated questions — see `conditional_rule::registry::
    /// rule_for_predicate_and_object`'s module doc. Defaults to `None`
    /// (embedded English carries no rule corpus, making every existing
    /// question shape byte-identical); `English`'s own impl delegates to the
    /// registry's matcher, and a composed reasoner delegates to `English`.
    fn conditional_rule_for_predicate(
        &self,
        predicate: &str,
        object: &str,
    ) -> Option<crate::social::judicial::conditional_rule::ConditionalRule> {
        let _ = (predicate, object);
        None
    }

    /// Case-FOLDED fallback lookup — tried only after `lookup(word)` (exact
    /// case) misses. Recovers a loaded surface whose ORIGINAL casing differs
    /// from `word` (the WordNet lemma "Section Eight" for a query surface
    /// "section eight"; "O.K."; "Turkish bath") via the loaded Unicode
    /// simple case-folding table
    /// ([`case_folding`](crate::cognitive::linguistics::orthography::case_folding)),
    /// never `str::to_lowercase` (Slice D,
    /// `.notes/chat-fix-c-build-state.md`: 17,272 of 131,798 loaded WordNet
    /// surfaces carry an uppercase letter, and the tokenizer's lowercasing
    /// discards that case before `lookup`'s exact-case index ever runs).
    ///
    /// Returns an OWNED `Vec` (unlike `lookup`'s zero-copy `&[ConceptId]`) —
    /// this is a rarely-hit fallback tier, not the hot exact-match path, so
    /// unioning across every differently-cased variant that shares a fold is
    /// not worth a second zero-copy index for every implementor.
    ///
    /// Default: no fold support (an empty result) — matching
    /// [`max_surface_words`](Self::max_surface_words)'s own default-no-op
    /// pattern. Embedded English overrides it (the concrete loaded lexicon
    /// case-folding targets); a composed reasoner overrides it too,
    /// delegating to the wrapped English substrate for the English-vertex
    /// population.
    fn lookup_case_folded(&self, _word: &str) -> Vec<ConceptId> {
        Vec::new()
    }

    /// Is `word` a loaded function word (closed-class: determiner,
    /// preposition, auxiliary, …)? Used to strip non-content words from the
    /// gloss-overlap word-sense scorer ([`word_sense::best_reaching_pair`](super::english::word_sense::best_reaching_pair) —
    /// standard Lesk-family stopword removal, sourced from this reasoner's
    /// OWN loaded closed-class lexicon, never a hand-authored stopword list.
    ///
    /// Default: `false` — a reasoner with no loaded function-word lexicon
    /// treats every word as content (conservative: no false stripping).
    fn is_function_word(&self, _word: &str) -> bool {
        false
    }

    /// Is `word`'s loaded closed-class reading SPECIFICALLY a non-possessive
    /// pronoun ("I", "he", "who", …)? A narrower query than
    /// [`is_function_word`](Self::is_function_word): several closed-class
    /// words ("above", "so") are ALSO legitimate open-class content words in
    /// a different sense ("the above information", "deadly serious"), so
    /// gating entity-hood on `is_function_word` over-excludes those
    /// polysemous readings. A personal/interrogative/demonstrative/relative/
    /// reflexive/indefinite pronoun essentially never IS the queried content
    /// word in a caregiver-style question (Bobrow, Kaplan, Norman, Thompson &
    /// Winograd 1977, GUS: refuse rather than guess), so excluding those
    /// kinds is exact rather than a coarse stopword-style filter.
    ///
    /// [`PronounKind::Possessive`](crate::cognitive::linguistics::lexicon::pos::PronounKind::Possessive)
    /// is DELIBERATELY excluded from this check even though it is a pronoun
    /// reading: Huddleston & Pullum 2002 Ch. 5 §10's genitive/independent-
    /// possessive class ("mine", "yours", "his", …) is exactly the kind that
    /// collides with an unrelated open-class common noun ("mine" = "a gold
    /// mine") — the same over-exclusion failure mode `is_function_word`
    /// has for "above"/"so", now known to recur inside the pronoun class
    /// itself. A caller that also needs to catch a genuine possessive-
    /// pronoun content word must query the loaded [`PronounKind`](crate::cognitive::linguistics::lexicon::pos::PronounKind) directly,
    /// not this coarse gate.
    ///
    /// Default: `false` — a reasoner with no loaded closed-class lexicon
    /// treats no word as a pronoun (conservative: no false exclusion).
    fn is_pronoun(&self, _word: &str) -> bool {
        false
    }

    /// Is `word` an interrogative pronoun/determiner whose expected-answer
    /// type is a THING or a SELECTION-from-a-set ("what"/"which") — as
    /// opposed to a PERSON-asking wh-word ("who"/"whom"/"whose")? The
    /// cross-linguistic THING/SELECTION vs PERSON split among wh-words
    /// (Cysouw 2004, "Interrogative words: an exercise in lexical typology",
    /// handout, session on question formation in Bantu, ZAS Berlin, 13 Feb
    /// 2004, §3.2 table (9)) — the loaded [`WhReferentRole`](crate::cognitive::linguistics::lexicon::pos::WhReferentRole)
    /// (`crate::cognitive::linguistics::lexicon::pos`) feature this reads,
    /// grouping `Thing`+`Selection` together (not `Selection` alone) since
    /// this gate's only use so far ("is this a 'what/which is X' definitional
    /// query, not a person-identifying one") treats both the same way a
    /// caller needing the finer 3-way split must query [`WhReferentRole`](crate::cognitive::linguistics::lexicon::pos::WhReferentRole)(crate::cognitive::linguistics::lexicon::pos::WhReferentRole)
    /// directly, the same "coarse gate vs. loaded feature" split
    /// [`is_pronoun`](Self::is_pronoun)'s own doc draws for
    /// `PronounKind::Possessive`.
    ///
    /// Default: `false` — a reasoner with no loaded closed-class lexicon
    /// treats no word as any interrogative kind (conservative: no false
    /// inclusion).
    fn is_nonpersonal_interrogative(&self, _word: &str) -> bool {
        false
    }

    /// Every real statutory definition of `word` reachable through a loaded
    /// USC-style corpus's `defines` grounding edges — `(provision URN, the
    /// defining provision's own prose)` pairs, most-specific-first as the
    /// loaded ontology orders them. Distinct from
    /// [`concept`](Self::concept)'s WordNet/LKIF gloss: this reads the
    /// separate statutory-definition channel a
    /// `social::judicial::statute_structure::grounding::defines_pointers`
    /// chart-parse extraction (never regex) grounds onto a provision node,
    /// letting a "what is X" answer cite the actual controlling statutory
    /// text when one exists, rather than (or alongside) a dictionary gloss.
    ///
    /// Default: empty — a reasoner with no loaded statute corpus (or no
    /// `defines` edges within it) has no statutory definitions to offer.
    fn statute_definitions(&self, _word: &str) -> alloc::vec::Vec<(&str, &str)> {
        alloc::vec::Vec::new()
    }

    /// Does `child` reach `ancestor` along the loaded relation `kind`? — the
    /// RELATION-PARAMETRIC generalization of [`is_a`](Self::is_a) (which is the
    /// `kind = `[`subsumption_kind`] case). ONE query parameterized by a typed
    /// relation [`ConceptRef`], never a family of per-relation `part_of()` /
    /// `has_part()` methods (that would re-bake the relation set into Rust — the
    /// Subsumption-OR-Parthood anti-pattern). The relation identity is loaded
    /// data; this method only interprets it against the implementor's closures.
    ///
    /// The standard shape is a single relation-parametrized reachability query
    /// (SPARQL property paths; OWL-RL): a transitive closure read keyed by which
    /// relation, not N specialized predicates.
    ///
    /// Default: a Subsumption query delegates to [`is_a`](Self::is_a); any other
    /// kind is an honest `false` — an implementor that carries only a taxonomy
    /// cannot witness a non-Subsumption relation, and must not guess. A reasoner
    /// holding loaded ontologies overrides this to read each kind's MATERIALIZED
    /// closure (Parthood, etc.).
    fn reaches(&self, child: ConceptId, ancestor: ConceptId, kind: &ConceptRef) -> bool {
        if *kind == subsumption_kind() {
            self.is_a(child, ancestor)
        } else {
            false
        }
    }

    /// The relation a natural-language surface asserts, resolved through the
    /// loaded relation lexicon — `"is a"` ↦ [`subsumption_kind`], `"part of"` ↦
    /// the Parthood kind, etc. The ONE blessed surface→kind crossing for a
    /// relational question (the lexicon is `.prx` data; this is its lookup).
    ///
    /// Default: `None` — a reasoner with no loaded relation lexicon (embedded
    /// English) cannot name a relation from a surface, and the caller falls back
    /// to Subsumption. A composed reasoner that loaded the lexicon overrides it.
    fn relation_for_surface(&self, _surface: &str) -> Option<ConceptRef> {
        None
    }

    /// The comparison-relation kind a DERIVED relational-noun HEAD word
    /// asserts, resolved through the loaded comparison-relation lexicon —
    /// `"difference"` ↦ the Relations vocabulary's `Association` kind, etc.
    /// (`comparison_relation_lexicon::comparison_relation_surface_index`).
    /// Barker (2011) "Possessives and Relational Nouns" §1.4: a DERIVED
    /// relational noun ("difference", deverbal from "differ (from)") can
    /// overtly express MULTIPLE participants via its own PP complement
    /// ("the difference BETWEEN X and Y"), unlike an underived relational
    /// noun's single-participant ceiling ("the Secretary OF Commerce" —
    /// "secretary" is never in this lexicon). A SEPARATE method/index from
    /// [`relation_for_surface`](Self::relation_for_surface) — deliberately:
    /// a "difference between X and Y" question is not a fact to verify
    /// against a materialized closure (there is no Contrast edge between
    /// two arbitrary defined terms), it is a request to recite each named
    /// term's own gloss, so folding it into the closure-verification
    /// surface `relation_for_surface` feeds would silently misroute it into
    /// relation-verification instead (see
    /// `comparison_relation_lexicon`'s own module doc for the full
    /// rationale).
    ///
    /// Default: `None` — a reasoner with no loaded comparison-relation
    /// lexicon (embedded English) cannot name a comparison relation from a
    /// surface. A composed reasoner that loaded the lexicon overrides it.
    fn comparison_relation_for_surface(&self, _head_word: &str) -> Option<ConceptRef> {
        None
    }

    /// The LOADED ontology a concept belongs to, by [`OntologyName`] — `Some` only
    /// for a concept materialized from a loaded `.prx` (its provenance); `None` for
    /// an embedded-English concept (which has no loaded ontology). The answer path
    /// reads this to record WHICH loaded ontology a turn reasoned over (doc §2.3 —
    /// the trace names a loaded ontology, not just the compiled pipeline ones).
    ///
    /// Default: `None` — embedded English's concepts are the substrate, not a
    /// loaded source. A composed reasoner overrides it (decoding the id's universe).
    fn ontology_of_concept(&self, _id: ConceptId) -> Option<OntologyName> {
        None
    }

    /// The natural-language SURFACE for a relation kind — the inverse of
    /// [`relation_for_surface`](Self::relation_for_surface), used to PHRASE an
    /// affirmation ("part of" for Parthood, so the answer reads "X is part of Y",
    /// not "X is a Y"). Reads the SAME loaded relation lexicon, so the phrasing
    /// connective is loaded data, never a hardcoded "is part of".
    ///
    /// Default: `None` — the is-a default (the copula "is a") and any kind not in
    /// the loaded lexicon have no relational connective. A composed reasoner that
    /// loaded the lexicon overrides it.
    fn surface_for_relation(&self, _kind: &ConceptRef) -> Option<String> {
        None
    }

    /// Does this surface resolve to a LOADED-corpus concept (not the embedded
    /// substrate)? — distinct from [`lookup`](Self::lookup), which unions English
    /// AND loaded. The chat uses this to type a single-word LOADED entity as a
    /// proper noun (NP) so "is X part of Y" parses with a one-word X, WITHOUT
    /// touching English function words (which resolve to the substrate, never a
    /// loaded ontology — so they are not upgraded, the parse-breaking trap a naive
    /// union-lookup gate falls into).
    ///
    /// Default: `false` — embedded English carries no loaded corpus. A composed
    /// reasoner overrides it (true iff a lookup hits a `Loaded` vertex).
    fn is_loaded_surface(&self, _surface: &str) -> bool {
        false
    }

    /// The ordered EVIDENCE chain `[child, …, ancestor]` along the relation `kind` —
    /// the relation-parametric generalization of [`ancestor_chain`](Self::ancestor_chain)
    /// (which is the `kind = `[`subsumption_kind`] case). For Parthood it is the
    /// part-of chain (`subsection → section → title`), so a "is X part of Y" answer
    /// can show its mereological evidence, not just the endpoints.
    ///
    /// Default: a Subsumption chain delegates to [`ancestor_chain`](Self::ancestor_chain);
    /// any other kind is `None` — the embedded substrate has ONE un-keyed hypernym
    /// closure and cannot chain a non-is-a relation (the audit's constraint: the
    /// relation-parametric chain lives on the closure + composed reasoner, never the
    /// substrate). A composed reasoner reads each kind's materialized closure.
    fn relation_chain(
        &self,
        child: ConceptId,
        ancestor: ConceptId,
        kind: &ConceptRef,
    ) -> Option<Vec<ConceptId>> {
        if *kind == subsumption_kind() {
            self.ancestor_chain(child, ancestor)
        } else {
            None
        }
    }
}

