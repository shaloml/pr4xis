//! Hebrew, on the REAL loaded corpus.
//!
//! Until now every Hebrew test in the tree ran against `aligned_fixture()` — a
//! seven-synset inline fixture. That is why two defects in the loaded corpus
//! survived review: nothing exercised `hebrew_loaded()` at all. These tests are
//! the missing half. They assert over the corpus a user actually gets.
//!
//! Loading Hebrew means loading English too (the ILI-pullback's substrate), so
//! this lives in the corpus lane — `cargo test`, one process, parse-once — not
//! under nextest's 30 s cap.
//!
//! ## The claim under test
//!
//! `omw-he` alone is too small to answer questions about ordinary Hebrew: `כלב`
//! ("dog") and `יונק` ("mammal") are both absent from it, so the canonical demo
//! question "האם כלב יונק" could not be answered from real data at all. The
//! `hebrew_wiktionary` gloss-anchored extension is folded in at emit to fix
//! exactly that, and the number that says whether it worked is NOT the word
//! count — it is how many Hebrew surfaces `is_a` answers for.

use pr4xis_domains::cognitive::linguistics::english::{Lexicon, english_loaded};
use pr4xis_domains::cognitive::linguistics::hebrew::{
    hebrew_from_wordnet_aligned, hebrew_loaded,
};
use pr4xis_domains::social::software::markup::xml::lmf::reader::read_wordnet;

/// The Hebrew a checkout would have WITHOUT the gloss-anchored extension —
/// `omw-he` folded alone. The before-measurement, built from the same committed
/// source, so the comparison is like-for-like rather than against a remembered
/// number.
fn omw_he_only() -> Lexicon {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("crates/domains/data/wordnet/hebrew/omw-he.xml");
    let xml = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let wn = read_wordnet(&xml).expect("parse omw-he");
    hebrew_from_wordnet_aligned(&wn, english_loaded())
}

/// Distinct surfaces in the word index that `is_a` can answer FOR — i.e. that
/// resolve to at least one concept with a taxonomy parent.
///
/// This is the metric that matters, and it is deliberately not `word_count()`.
/// A word with no ILI gets no pullback and therefore no taxonomy: it can be
/// looked up and defined, but every `is_a` question about it comes back empty.
/// Merging a bare surface list would move `word_count` by hundreds of thousands
/// and move THIS number by zero.
fn is_a_answering_surfaces(lex: &Lexicon) -> usize {
    lex.word_index
        .words()
        .filter(|w| lex.lookup(w).iter().any(|&c| !lex.parents(c).is_empty()))
        .count()
}

/// Can the loaded lexicon answer `is_a` about this surface?
fn answers(lex: &Lexicon, word: &str) -> bool {
    lex.lookup(word).iter().any(|&c| !lex.parents(c).is_empty())
}

#[test]
fn the_gloss_anchored_extension_is_folded_into_the_loaded_hebrew() {
    let he = hebrew_loaded();
    let base = omw_he_only();

    // The extension contributes concepts, and every one it contributes carries
    // a recovered ILI — an unanchored synset is dropped, never admitted as a
    // taxonomy-less word.
    assert!(
        he.concepts().count() > base.concepts().count(),
        "loaded Hebrew ({}) should carry more concepts than omw-he alone ({}) — \
         the hebrew_wiktionary extension is not being folded in",
        he.concepts().count(),
        base.concepts().count(),
    );
    assert!(
        he.concepts().all(|c| c.ili().is_some()),
        "every concept in the merged lexicon must carry an ILI: omw-he declares \
         one for all 5,448 of its synsets, and `extended_by` admits an extension \
         synset only once gloss-anchoring has recovered one",
    );
}

#[test]
fn the_extension_more_than_doubles_nothing_and_raises_what_matters() {
    let he = hebrew_loaded();
    let base = omw_he_only();

    let (before, after) = (
        is_a_answering_surfaces(&base),
        is_a_answering_surfaces(he),
    );
    println!(
        "is_a-answering surfaces: {before} (omw-he alone) -> {after} (merged), \
         x{:.2}; surfaces {} -> {}",
        after as f64 / before as f64,
        base.word_index.len(),
        he.word_index.len(),
    );

    // RATCHET, not an equality: the measured value is 9,316 against 6,368.
    // A floor below it catches a regression (a broken anchoring tier, a merge
    // that silently drops the extension) without pinning a number that a
    // legitimate improvement to the tiers would have to keep re-editing.
    assert!(
        after >= 9_000,
        "is_a-answering surfaces fell to {after}; the merged Hebrew measured \
         9,316 when the gloss-anchored extension landed",
    );
    assert!(
        after > before,
        "the extension must raise is_a coverage ({before} -> {after}), not just \
         the word count — a merge that grows the index without growing this is \
         the failure mode the whole quality gate exists to prevent",
    );
}

#[test]
fn ordinary_hebrew_vocabulary_absent_from_omw_he_is_now_answerable() {
    let he = hebrew_loaded();
    let base = omw_he_only();

    // THE case the extension exists for. Both words are missing from omw-he
    // entirely, which is why "האם כלב יונק" — the canonical demo question —
    // could not be answered from the real corpus before this.
    for word in ["כלב", "יונק"] {
        assert!(
            base.lookup(word).is_empty(),
            "test premise broken: {word} was expected to be ABSENT from omw-he",
        );
        assert!(
            answers(he, word),
            "{word} must be answerable in the merged Hebrew",
        );
    }

    // And the relation itself resolves, through the ILI-pullback, over real
    // data: every edge backed by a Princeton hypernym edge plus two verified
    // ILI links.
    let dog = he.lookup("כלב").to_vec();
    let mammal = he.lookup("יונק").to_vec();
    assert!(
        dog.iter()
            .any(|&d| mammal.iter().any(|&m| he.is_a(d, m))),
        "is_a(כלב, יונק) must hold on the loaded corpus",
    );

    // Words omw-he DOES carry keep answering — the merge is additive.
    for word in ["חתול", "חיה", "ספר", "עיר"] {
        assert!(answers(&base, word), "test premise: {word} answered before");
        assert!(answers(he, word), "{word} stopped answering after the merge");
    }
}

#[test]
fn the_quality_gate_declined_the_glosses_it_could_not_evidence() {
    let he = hebrew_loaded();

    // A METALINGUISTIC gloss must anchor nothing. `חתול` carries a Wiktionary
    // entry glossed "defective spelling of חיתול" ("diaper") alongside its real
    // "cat" entry. That gloss contains the English word `spelling`, which would
    // match confidently and wrongly; the frame is refused before any lookup, so
    // no sense of חתול may be a kind of writing.
    let spelling = english_loaded().lookup("spelling").to_vec();
    let spelling_ilis: Vec<&str> = spelling
        .iter()
        .filter_map(|&c| english_loaded().concept(c))
        .filter_map(|c| c.ili())
        .collect();
    for &c in he.lookup("חתול") {
        let Some(view) = he.concept(c) else { continue };
        if let Some(ili) = view.ili() {
            assert!(
                !spelling_ilis.contains(&ili),
                "חתול anchored to an English `spelling` sense — the metalinguistic \
                 form-of gloss was not refused",
            );
        }
    }

    // A BARE POLYSEMOUS gloss must anchor nothing either. `סוס` is glossed
    // simply "horse", and `horse` names several English noun senses with no
    // evidence to choose between them. Declining is the designed behaviour: the
    // word contributes no taxonomy rather than a guessed one. If a future tier
    // makes this answerable ON EVIDENCE, this assertion is the place to say so
    // deliberately.
    assert!(
        !answers(he, "סוס"),
        "סוס became answerable — check that it was anchored on real evidence and \
         not by a sense-frequency guess, then update this test to record why",
    );
}

#[test]
fn the_chat_answers_the_canonical_question_over_the_real_corpus() {
    let he = hebrew_loaded();
    let result = pr4xis_chat::process_with_metadata(he, "האם כלב יונק");
    println!("האם כלב יונק -> {}", result.response);
    assert!(
        result.from_ontology,
        "the answer must come from the ontology, not a fallback",
    );
    assert!(
        result.response.contains("כן"),
        "expected an affirmation, got: {}",
        result.response,
    );
    assert!(
        result.response.contains("כלב") && result.response.contains("יונק"),
        "expected the realised copular clause, got: {}",
        result.response,
    );
}
