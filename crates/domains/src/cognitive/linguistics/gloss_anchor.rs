//! Recover a satellite lexicon's interlingual index from its GLOSSES.
//!
//! A satellite wordnet earns its taxonomy by the ILI-pullback: its concepts
//! carry a CILI `ili`, the reference lexicon carries the same `ili`, and the
//! relational backbone is inherited across that shared index (see
//! [`hebrew`](crate::cognitive::linguistics::hebrew)). A lexicon with no `ili`
//! is therefore inert — it can spell words, but it cannot answer `is_a` about
//! any of them.
//!
//! Many gloss-bearing lexicons are exactly in that position: MultiWordNet-format
//! satellites (see
//! [`multiwordnet`](crate::social::software::markup::xml::lmf::multiwordnet))
//! carry NO `ili`, but they do carry, per synset, a short gloss written in a
//! REFERENCE language — and that gloss is very often literally a lemma of the
//! reference lexicon. This module recovers the `ili` from that: gloss → the
//! reference lexicon's own sense → its `ili`. It is the same pullback argument
//! one step further back, with the gloss standing in for the index the format
//! omits.
//!
//! ## The rule: anchor on EVIDENCE, otherwise anchor not at all
//!
//! A gloss is not a sense identification. `cat` names eight English noun senses;
//! `defective spelling of חיתול` names no concept at all. Guessing here would
//! quietly fabricate taxonomy — the exact failure the pullback exists to rule
//! out — so [`anchor_by_gloss`] anchors only where the gloss carries positive
//! evidence for ONE reference sense, and leaves `ili: None` otherwise. An
//! unanchored synset is not lost: its words still enter the lexicon and still
//! answer lookup and definition queries. They simply assert no is-a edge,
//! which is the honest reading of "we do not know which sense this is".
//!
//! The four evidence tiers, strongest first — see [`AnchorTier`].
//!
//! ## Why this module names no language
//!
//! Everything language-specific is READ FROM the reference lexicon rather than
//! written down here: which script a gloss must be in comes from its
//! [`writing_system`](Language::writing_system), which words are too
//! grammatical to count as Lesk evidence comes from its closed-class
//! [`is_function_word`](Language::is_function_word), and the sense inventory
//! and ordering are its own. Anchoring a Farsi satellite against English, or a
//! Hebrew satellite against Spanish, needs no new code here.
//!
//! Literature: Lesk, M. (1986) "Automatic sense disambiguation using machine
//! readable dictionaries: how to tell a pine cone from an ice cream cone",
//! *Proceedings of SIGDOC '86*, pp. 24–26 — the definition-overlap method
//! tier 4 applies. Pianta, Bentivogli & Girardi (2002) — the satellite format
//! whose missing index this recovers.

#[allow(unused_imports)]
use alloc::{format, string::String, string::ToString, vec, vec::Vec};

use hashbrown::HashSet;

use crate::cognitive::linguistics::english::{ConceptId, Lexicon};
use crate::cognitive::linguistics::language::Language;
use crate::cognitive::linguistics::reasoner::LexicalReasoner;
use crate::social::software::markup::xml::lmf::ontology::{LmfPos, WordNet};

/// Which evidence admitted an anchor. Recorded per anchor in
/// [`AnchorReport::by_tier`] so the yield of each rule is measurable and a
/// weak tier can be removed on evidence rather than on taste.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnchorTier {
    /// **Synset identification.** The gloss lists two or more reference terms
    /// and exactly one reference synset contains ALL of them. A set of mutual
    /// synonyms IS a synset; listing them identifies it outright, with no
    /// disambiguation involved. (`influenza, flu` → the one synset holding
    /// both.)
    SynsetIdentification,
    /// **Monosemy.** The gloss is a single term and that term expresses exactly
    /// one reference sense at this part of speech, so there is nothing to
    /// disambiguate. (`neurosurgery`.)
    Monosemous,
    /// **Partial synset identification.** No single synset holds all the gloss
    /// terms, but one holds strictly more of them than any other, and at least
    /// two. Two independent synonyms agreeing on a sense is evidence; one is
    /// not.
    TermAgreement,
    /// **Gloss overlap (Lesk 1986).** The gloss's parenthetical elaboration
    /// shares open-class vocabulary with exactly one candidate sense's
    /// definition. (`dog (the species Canis familiaris …)` overlaps the
    /// `genus Canis` sense and no other.)
    GlossOverlap,
}

/// Why a synset was left unanchored — the denominator behind the yield.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnchorRejections {
    /// No gloss at all: no evidence exists.
    pub no_gloss: usize,
    /// A METALINGUISTIC gloss — one that describes a WORD rather than denoting
    /// a concept (`defective spelling of …`, `plural of …`). The Wiktionary
    /// "form-of" templates are the concrete instance. These name a lemma of the
    /// satellite's OWN language, so no reference sense can exist for them and
    /// matching one would be an outright error.
    pub metalinguistic: usize,
    /// The gloss is not written in the reference lexicon's script, so it is not
    /// a reference-language expression at all.
    pub foreign_script: usize,
    /// The gloss parses to no usable term (punctuation, digits, empty).
    pub no_terms: usize,
    /// Every term parsed, but none is a lemma of the reference lexicon at this
    /// part of speech.
    pub unknown_term: usize,
    /// Terms resolved to reference senses, but no tier could single one out.
    /// The honest floor: real ambiguity, recorded rather than guessed through.
    pub ambiguous: usize,
}

impl AnchorRejections {
    /// Every synset this pass declined to anchor.
    pub fn total(&self) -> usize {
        self.no_gloss
            + self.metalinguistic
            + self.foreign_script
            + self.no_terms
            + self.unknown_term
            + self.ambiguous
    }
}

/// What one [`anchor_by_gloss`] pass did, in enough detail to justify it.
#[derive(Debug, Clone, Default)]
pub struct AnchorReport {
    /// Synsets that gained an `ili`.
    pub anchored: usize,
    /// Synsets that already carried an `ili`; the pass never overwrites one.
    pub already_anchored: usize,
    /// Per-tier yield, indexed by [`AnchorTier`] in declaration order.
    pub by_tier: [usize; 4],
    /// Anchors where several candidates tied on the tier's own evidence and
    /// the reference lexicon's sense order decided. Reported separately
    /// because a tie is weaker evidence than a clear win.
    pub tie_broken: usize,
    /// Why the rest were declined.
    pub rejected: AnchorRejections,
}

impl AnchorReport {
    /// Yield of one tier.
    pub fn tier(&self, tier: AnchorTier) -> usize {
        self.by_tier[tier as usize]
    }
}

/// Fill in `wn`'s missing `ili`s from its glosses, against `reference`.
///
/// Mutates each [`Synset`](crate::social::software::markup::xml::lmf::ontology::Synset)
/// whose `ili` is `None` and whose gloss carries evidence for exactly one
/// reference sense (see the module doc and [`AnchorTier`]); leaves every other
/// synset untouched. A synset that ALREADY carries an `ili` is never
/// reconsidered — a declared index beats an inferred one.
///
/// Deterministic: the same `wn` and `reference` always produce the same
/// anchoring, because every tier's tie-break is the reference lexicon's own
/// sense order, never iteration order.
pub fn anchor_by_gloss(wn: &mut WordNet, reference: &Lexicon) -> AnchorReport {
    let mut report = AnchorReport::default();
    let script = reference.writing_system();

    for synset in &mut wn.synsets {
        if synset.ili.is_some() {
            report.already_anchored += 1;
            continue;
        }
        let Some(gloss) = synset.definitions.first() else {
            report.rejected.no_gloss += 1;
            continue;
        };
        if is_metalinguistic(gloss) {
            report.rejected.metalinguistic += 1;
            continue;
        }
        // The gloss must be an expression OF the reference language. A gloss
        // written in the satellite's own script is a same-language definition,
        // not a translation, so no reference lemma can match it.
        if gloss
            .chars()
            .any(|c| c.is_alphabetic() && !script.recognizes(c))
        {
            report.rejected.foreign_script += 1;
            continue;
        }

        let (terms, context) = split_gloss(gloss);
        if terms.is_empty() {
            report.rejected.no_terms += 1;
            continue;
        }
        // Candidates in the reference lexicon's OWN order: the sense inventory
        // of term 1, then term 2, … Preserving that order is what makes the
        // tie-break below meaningful.
        let mut candidates: Vec<ConceptId> = Vec::new();
        for term in &terms {
            for id in reference.lookup_case_folded(term) {
                let Some(view) = reference.concept(id) else {
                    continue;
                };
                if pos_matches(synset.pos, view.pos()) && !candidates.contains(&id) {
                    candidates.push(id);
                }
            }
        }
        if candidates.is_empty() {
            report.rejected.unknown_term += 1;
            continue;
        }

        let Some((chosen, tier, tied)) = choose(&terms, &context, &candidates, reference) else {
            report.rejected.ambiguous += 1;
            continue;
        };
        let Some(ili) = reference.concept(chosen).and_then(|c| c.ili()) else {
            // A reference concept with no `ili` anchors nothing — the whole
            // point of the anchor is the index it carries.
            report.rejected.ambiguous += 1;
            continue;
        };
        synset.ili = Some(ili.to_string());
        report.anchored += 1;
        report.by_tier[tier as usize] += 1;
        if tied {
            report.tie_broken += 1;
        }
    }
    report
}

/// Apply the evidence tiers in order; the first that singles out a candidate
/// wins. Returns the chosen concept, the tier that chose it, and whether the
/// choice needed the sense-order tie-break.
fn choose(
    terms: &[String],
    context: &str,
    candidates: &[ConceptId],
    reference: &Lexicon,
) -> Option<(ConceptId, AnchorTier, bool)> {
    // Tier 1 — a single synset holding EVERY listed term.
    if terms.len() >= 2 {
        let full: Vec<ConceptId> = candidates
            .iter()
            .copied()
            .filter(|&id| terms.iter().all(|t| has_lemma(reference, id, t)))
            .collect();
        if !full.is_empty() {
            let tied = full.len() > 1;
            return Some((full[0], AnchorTier::SynsetIdentification, tied));
        }
    }
    // Tier 2 — one term, one sense.
    if terms.len() == 1 && candidates.len() == 1 {
        return Some((candidates[0], AnchorTier::Monosemous, false));
    }
    // Tier 3 — the synset sharing the most listed terms, if that is at least
    // two. One shared term is just "this synset contains the word", which every
    // candidate satisfies by construction.
    if terms.len() >= 2 {
        let scored: Vec<(usize, ConceptId)> = candidates
            .iter()
            .map(|&id| {
                (
                    terms.iter().filter(|t| has_lemma(reference, id, t)).count(),
                    id,
                )
            })
            .collect();
        let best = scored.iter().map(|(n, _)| *n).max().unwrap_or(0);
        if best >= 2 {
            let top: Vec<ConceptId> = scored
                .iter()
                .filter(|(n, _)| *n == best)
                .map(|(_, id)| *id)
                .collect();
            return Some((top[0], AnchorTier::TermAgreement, top.len() > 1));
        }
    }
    // Tier 4 — Lesk overlap between the gloss's own elaboration and each
    // candidate's definition. The listed TERMS are excluded from the probe: a
    // definition that merely repeats the headword is not evidence about which
    // sense it is.
    let mut probe: HashSet<String> = content_words(context, reference);
    for term in terms {
        for w in content_words(term, reference) {
            probe.remove(&w);
        }
    }
    if !probe.is_empty() {
        let scored: Vec<(usize, ConceptId)> = candidates
            .iter()
            .map(|&id| {
                let mut overlap = 0usize;
                if let Some(view) = reference.concept(id) {
                    let mut seen: HashSet<String> = HashSet::new();
                    for def in view.definitions() {
                        for w in content_words(def, reference) {
                            if probe.contains(&w) && seen.insert(w) {
                                overlap += 1;
                            }
                        }
                    }
                }
                (overlap, id)
            })
            .collect();
        let best = scored.iter().map(|(n, _)| *n).max().unwrap_or(0);
        if best >= 1 {
            let top: Vec<ConceptId> = scored
                .iter()
                .filter(|(n, _)| *n == best)
                .map(|(_, id)| *id)
                .collect();
            return Some((top[0], AnchorTier::GlossOverlap, top.len() > 1));
        }
    }
    None
}

/// Does `id` carry `term` as one of its lemmas (case-insensitively, since a
/// gloss is lower-cased running text and a lemma may be capitalized)?
fn has_lemma(reference: &Lexicon, id: ConceptId, term: &str) -> bool {
    reference
        .concept(id)
        .is_some_and(|view| view.lemmas().any(|l| l.eq_ignore_ascii_case(term)))
}

/// The open-class words of `text`, lower-cased. Closed-class words are dropped
/// because they occur in every definition and so carry no discriminating
/// information — and WHICH words are closed-class is the reference lexicon's
/// own answer, not a list written here.
fn content_words(text: &str, reference: &Lexicon) -> HashSet<String> {
    text.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '-'))
        .filter(|w| w.len() > 1)
        .map(|w| w.trim_matches(['\'', '-']).to_lowercase())
        .filter(|w| !w.is_empty() && !reference.is_function_word(w))
        .collect()
}

/// Split a gloss into the reference TERMS it lists and the CONTEXT that
/// elaborates them.
///
/// The convention these glosses follow is `term, term (elaboration), term`:
/// comma- and semicolon-separated segments OUTSIDE parentheses name the sense;
/// parenthesised text describes it. Splitting on nesting depth (rather than on
/// the first `(`) keeps the terms that FOLLOW a parenthetical — `table (piece
/// of furniture), desk` lists two terms, not one.
fn split_gloss(gloss: &str) -> (Vec<String>, String) {
    let mut head = String::new();
    let mut context = String::new();
    let mut depth = 0usize;
    for ch in gloss.chars() {
        match ch {
            '(' | '[' => {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    context.push(' ');
                    continue;
                }
            }
            _ => {}
        }
        if depth == 0 {
            head.push(ch);
        } else {
            context.push(ch);
        }
    }

    let terms = head
        .split([',', ';'])
        .filter_map(|seg| {
            let seg = seg.trim().trim_matches(['.', ' ']).to_lowercase();
            // Strip a leading article or infinitive marker: a gloss reads
            // `a window` / `to fish`, the lemma is `window` / `fish`.
            let seg = ["a ", "an ", "the ", "to "]
                .iter()
                .find_map(|p| seg.strip_prefix(p))
                .unwrap_or(&seg)
                .trim()
                .to_string();
            // A term is a word or phrase; anything carrying digits or other
            // machinery is not a lemma to look up.
            let usable = !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_alphabetic() || c == ' ' || c == '\'' || c == '-' || c == '.');
            usable.then_some(seg)
        })
        .fold(Vec::new(), |mut acc: Vec<String>, t| {
            if !acc.contains(&t) {
                acc.push(t);
            }
            acc
        });
    (terms, context)
}

/// Does this gloss describe a WORD rather than denote a concept?
///
/// The Wiktionary "form-of" templates render as a fixed set of English frames
/// (`defective spelling of X`, `plural of X`, `see X`) whose X is a lemma of
/// the SATELLITE's language. Such a gloss has no reference sense by
/// construction, and the reference terms inside the frame (`spelling`,
/// `plural`) would match confidently and wrongly — so the frame is recognised
/// and refused before any lookup happens.
fn is_metalinguistic(gloss: &str) -> bool {
    /// The frame heads, each of which is followed by ` of` in the rendered
    /// template.
    const FORM_OF: [&str; 27] = [
        "defective spelling",
        "alternative spelling",
        "alternative form",
        "obsolete spelling",
        "obsolete form",
        "nonstandard spelling",
        "nonstandard form",
        "superseded spelling",
        "dated spelling",
        "dated form",
        "misspelling",
        "eye dialect",
        "plural",
        "singular",
        "construct state",
        "feminine",
        "masculine",
        "gender-neutral form",
        "diminutive",
        "augmentative",
        "abbreviation",
        "acronym",
        "initialism",
        "clipping",
        "apocopic form",
        "inflection",
        "form",
    ];
    let lower = gloss.trim_start().to_lowercase();
    if lower.starts_with("see ") || lower.starts_with("used in") {
        return true;
    }
    FORM_OF
        .iter()
        .any(|frame| lower.starts_with(frame) && lower[frame.len()..].starts_with(" of"))
}

/// Do a satellite part of speech and a reference part of speech denote the same
/// class?
///
/// Exact equality, except that WN-LMF splits adjectives into head (`a`) and
/// satellite (`s`) — a distinction internal to the reference lexicon's
/// adjective clusters (Fellbaum 1998 §1.5), not a different word class. A
/// satellite lexicon tagging a word `a` must be allowed to anchor to either.
fn pos_matches(satellite: LmfPos, reference: LmfPos) -> bool {
    use LmfPos::{Adjective, SatelliteAdjective};
    satellite == reference
        || matches!(
            (satellite, reference),
            (Adjective | SatelliteAdjective, Adjective | SatelliteAdjective)
        )
}

#[cfg(test)]
mod tests;
