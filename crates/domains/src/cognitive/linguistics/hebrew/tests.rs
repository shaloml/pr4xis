//! Hebrew module tests — the Phase-2 (lexicon + pullback) slice of the
//! acceptance spec. Inline fixtures only; the END-TO-END test over the real
//! `omw-he.xml` against the real English lives in the heavy
//! `praxis-corpus-tests` lane (`tests/wordnet.rs`), the same split every
//! giant-corpus assertion follows.

use super::*;
use crate::cognitive::linguistics::english::english_sample;
use crate::cognitive::linguistics::language::Language;
use crate::cognitive::linguistics::reasoner::LexicalReasoner;
use crate::social::software::markup::xml::lmf::reader::read_wordnet;

/// A VOCALIZED Hebrew WN-LMF fixture with **no SynsetRelations at all** and
/// ilis aligned to [`english_sample`]'s (i1 dog / i3 mammal / i4 animal / i5
/// run) — the satellite shape omw-he really has. One `!`-flagged entry
/// exercises the reliability filter.
const ALIGNED_HE_LMF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="test-he" label="Test Hebrew" language="he" email="" license="" version="1.0" url="">
    <LexicalEntry id="e-kelev-n"><Lemma writtenForm="כֶּלֶב" partOfSpeech="n"/><Sense id="kelev-n-01" synset="s-kelev"/></LexicalEntry>
    <LexicalEntry id="e-yonek-n"><Lemma writtenForm="יוֹנֵק" partOfSpeech="n"/><Sense id="yonek-n-01" synset="s-yonek"/></LexicalEntry>
    <LexicalEntry id="e-chaya-n"><Lemma writtenForm="חַיָּה" partOfSpeech="n"/><Sense id="chaya-n-01" synset="s-chaya"/></LexicalEntry>
    <LexicalEntry id="e-bad-n"><Lemma writtenForm="!כלבלב" partOfSpeech="n"/><Sense id="bad-n-01" synset="s-kelev"/></LexicalEntry>
    <Synset id="s-kelev" ili="i1" partOfSpeech="n"><Definition>חיה מבויתת ממשפחת הכלביים</Definition></Synset>
    <Synset id="s-yonek" ili="i3" partOfSpeech="n"><Definition>בעל חוליות המניק את צאצאיו</Definition></Synset>
    <Synset id="s-chaya" ili="i4" partOfSpeech="n"><Definition>יצור חי</Definition></Synset>
  </Lexicon>
</LexicalResource>"#;

/// The same satellite shape MINUS the intermediate (i3 יונק is absent) — the
/// nearest-ancestor-compression case: omw-he covers ~5K of English's ~120K
/// synsets, so a missing intermediate is the common case, not the corner.
const COMPRESSED_HE_LMF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="test-he" label="Test Hebrew" language="he" email="" license="" version="1.0" url="">
    <LexicalEntry id="e-kelev-n"><Lemma writtenForm="כֶּלֶב" partOfSpeech="n"/><Sense id="kelev-n-01" synset="s-kelev"/></LexicalEntry>
    <LexicalEntry id="e-chaya-n"><Lemma writtenForm="חַיָּה" partOfSpeech="n"/><Sense id="chaya-n-01" synset="s-chaya"/></LexicalEntry>
    <Synset id="s-kelev" ili="i1" partOfSpeech="n"><Definition>חיה מבויתת</Definition></Synset>
    <Synset id="s-chaya" ili="i4" partOfSpeech="n"><Definition>יצור חי</Definition></Synset>
  </Lexicon>
</LexicalResource>"#;

fn aligned_fixture() -> Lexicon {
    let en = english_sample();
    hebrew_from_wordnet_aligned(
        &read_wordnet(ALIGNED_HE_LMF).expect("parse he fixture"),
        &en,
    )
}

#[pr4xis::praxis_value(Verifiable)]
#[test]
fn identity_is_hebrew_rtl() {
    use crate::cognitive::linguistics::symbols::character::Direction;
    let he = aligned_fixture();
    assert_eq!(he.name(), "Hebrew");
    assert_eq!(he.code(), "he");
    assert_eq!(he.writing_system().direction, Direction::RightToLeft);
}

/// A.5 test 12 — the pullback proper: a fixture with NO SynsetRelations at
/// all resolves niqqud-stripped, and its taxonomy is pulled from English
/// through `ili` — with no fabricated reverse edge.
#[pr4xis::praxis_value(Verifiable, Honest)]
#[test]
fn aligned_pulls_taxonomy_from_english_via_ili() {
    let he = aligned_fixture();

    // All three lemmas resolve by their BARE consonantal surface (the stored
    // lemma is vocalized; the dual index carries both).
    let dog = *he
        .lookup("כלב")
        .first()
        .expect("bare surface must resolve via strip_niqqud");
    let mammal = *he.lookup("יונק").first().expect("יונק resolves");
    let animal = *he.lookup("חיה").first().expect("חיה resolves");
    // The vocalized citation form still resolves too.
    assert!(!he.lookup("כֶּלֶב").is_empty(), "vocalized lemma resolves");

    // Taxonomy pulled from English (the fixture itself asserted none).
    assert!(
        he.parents(dog).contains(&mammal),
        "parents(כלב) must contain יונק — pulled from English via ili"
    );
    assert!(he.is_a(dog, mammal));
    assert!(he.is_a(dog, animal), "transitive through the pulled chain");
    assert!(he.is_a(mammal, animal));
    // No fabricated reverse edge.
    assert!(!he.is_a(animal, dog), "no reverse edge is invented");
    assert!(he.children(mammal).contains(&dog));
}

/// A.5 test 13 — nearest-ancestor compression: Hebrew has כלב(i1) and
/// חיה(i4) but NOT the intermediate יונק(i3); the pullback must link
/// dog → animal directly (the edge is still true — dog IS-A animal in the
/// English backbone), preserving connectivity across the gap.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn aligned_compresses_missing_intermediate() {
    let en = english_sample();
    let he = hebrew_from_wordnet_aligned(
        &read_wordnet(COMPRESSED_HE_LMF).expect("parse he fixture"),
        &en,
    );
    let dog = *he.lookup("כלב").first().expect("כלב resolves");
    let animal = *he.lookup("חיה").first().expect("חיה resolves");
    assert!(
        he.parents(dog).contains(&animal),
        "the missing intermediate must be compressed over, not break the chain"
    );
    assert!(he.is_a(dog, animal));
}

/// A.1a — the `!`-imperfect-match reliability filter: a flagged lemma is
/// dropped from the word index entirely (its synset keeps its perfect lemmas).
#[pr4xis::praxis_value(Honest)]
#[test]
fn imperfect_match_lemmas_are_dropped() {
    let he = aligned_fixture();
    assert!(
        he.lookup("!כלבלב").is_empty(),
        "a '!'-flagged imperfect match must not be indexed"
    );
    assert!(
        he.lookup("כלבלב").is_empty(),
        "nor is its unflagged surface invented"
    );
    // The synset the flagged entry pointed at still resolves via its
    // perfectly-matched lemma.
    assert!(!he.lookup("כלב").is_empty());
}

/// The definitions ride the concept (reachable by synset id), and the
/// concept count reflects synsets, not surviving entries.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn definitions_and_counts_come_from_synsets() {
    let he = aligned_fixture();
    assert_eq!(he.concept_count().value, 3.0);
    let kelev = he
        .concept_by_synset("s-kelev")
        .expect("synset id resolves to its concept");
    assert!(
        kelev.definitions().any(|d| d.contains("מבויתת")),
        "the Hebrew definition must survive the fold"
    );
}

/// `strip_niqqud` removes exactly the combining range U+0591–U+05C7 and
/// preserves base letters (incl. finals) — the dual-index invariant.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn strip_niqqud_preserves_base_letters() {
    assert_eq!(strip_niqqud("כֶּלֶב"), "כלב");
    assert_eq!(strip_niqqud("חַיָּה"), "חיה");
    assert_eq!(strip_niqqud("שָׁלוֹם"), "שלום");
    // Finals and bare consonantal text pass through unchanged.
    assert_eq!(strip_niqqud("ארץ"), "ארץ");
    assert_eq!(strip_niqqud("כלב"), "כלב");
}

/// A.5 test 6 (the Phase-2 half) — the committed function-word `.prx`
/// resolves the four closed classes by their OLiA-encoded synsets: ה →
/// Determiner, ו → Conjunction, הוא → Pronoun, לא → Particle.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn function_words_resolve_by_class() {
    use crate::cognitive::linguistics::lexicon::pos::PosTag;
    let he = aligned_fixture();
    let tag = |w: &str| {
        he.lexical_lookup(w)
            .unwrap_or_else(|| panic!("function word {w:?} must resolve"))
            .pos_tag()
    };
    assert_eq!(tag("ה"), PosTag::Determiner);
    assert_eq!(tag("ו"), PosTag::Conjunction);
    assert_eq!(tag("הוא"), PosTag::Pronoun);
    assert_eq!(tag("לא"), PosTag::Particle);
}

/// A.5 test 8 (the Phase-2 morphology half) — a plural surface stems to its
/// singular noun through Hebrew's OWN MorphologicalRules (`lemmatizer: None`
/// — the English dual-route analysis must NOT be consulted).
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn plural_stems_to_singular_noun() {
    use crate::cognitive::linguistics::lexicon::pos::PosTag;
    let he = aligned_fixture();
    let entries = he.lexical_lookup_all("כלבים");
    assert!(
        entries.iter().any(|e| e.pos_tag() == PosTag::Noun),
        "כלבים must stem to the noun כלב via the ־ים suffix rule; got {entries:?}"
    );
}

/// The homograph את: both the 2fs personal pronoun and the accusative-marker
/// particle readings are carried (A.1i) — `lexical_lookup_all` surfaces both.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn et_homograph_carries_both_readings() {
    use crate::cognitive::linguistics::lexicon::pos::PosTag;
    let he = aligned_fixture();
    let tags: Vec<PosTag> = he
        .lexical_lookup_all("את")
        .iter()
        .map(|e| e.pos_tag())
        .collect();
    assert!(tags.contains(&PosTag::Pronoun), "את the 2fs pronoun");
    assert!(tags.contains(&PosTag::Particle), "את the accusative marker");
}

/// Honest degradation: no verb-transitivity frames and no English lemmatizer
/// route — an unknown surface resolves to nothing, never a guess.
#[pr4xis::praxis_value(Honest)]
#[test]
fn unknown_word_resolves_to_nothing() {
    let he = aligned_fixture();
    assert!(he.lexical_lookup("גרגיר").is_none());
    assert!(
        he.lookup("dog").is_empty(),
        "English surfaces are not Hebrew's"
    );
}

/// The shared-pipeline witness (A.5 test 18's Phase-2 core): Hebrew is a
/// `&dyn Language` + `&dyn LexicalReasoner` like any other — the SAME trait
/// object surface the chat is typed on.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn plugs_into_the_shared_dyn_traits() {
    let he = aligned_fixture();
    let lang: &dyn Language = &he;
    assert_eq!(lang.code(), "he");
    let reasoner: &dyn LexicalReasoner = &he;
    assert!(!reasoner.lookup("כלב").is_empty());
    assert!(reasoner.is_function_word("על"));
}
