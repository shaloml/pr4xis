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
/// run / i7 big) — the satellite shape omw-he really has. That ili alignment
/// is what makes the cross-lingual `translate` test possible at all. One
/// `!`-flagged entry exercises the reliability filter.
const ALIGNED_HE_LMF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="test-he" label="Test Hebrew" language="he" email="" license="" version="1.0" url="">
    <LexicalEntry id="e-kelev-n"><Lemma writtenForm="כֶּלֶב" partOfSpeech="n"/><Sense id="kelev-n-01" synset="s-kelev"/></LexicalEntry>
    <LexicalEntry id="e-yonek-n"><Lemma writtenForm="יוֹנֵק" partOfSpeech="n"/><Sense id="yonek-n-01" synset="s-yonek"/></LexicalEntry>
    <LexicalEntry id="e-chaya-n"><Lemma writtenForm="חַיָּה" partOfSpeech="n"/><Sense id="chaya-n-01" synset="s-chaya"/></LexicalEntry>
    <LexicalEntry id="e-bad-n"><Lemma writtenForm="!כלבלב" partOfSpeech="n"/><Sense id="bad-n-01" synset="s-kelev"/></LexicalEntry>
    <LexicalEntry id="e-ratz-v"><Lemma writtenForm="רָץ" partOfSpeech="v"/><Sense id="ratz-v-01" synset="s-ratz"/></LexicalEntry>
    <LexicalEntry id="e-gadol-a"><Lemma writtenForm="גָּדוֹל" partOfSpeech="a"/><Sense id="gadol-a-01" synset="s-gadol"/></LexicalEntry>
    <Synset id="s-kelev" ili="i1" partOfSpeech="n"><Definition>חיה מבויתת ממשפחת הכלביים</Definition></Synset>
    <Synset id="s-yonek" ili="i3" partOfSpeech="n"><Definition>בעל חוליות המניק את צאצאיו</Definition></Synset>
    <Synset id="s-chaya" ili="i4" partOfSpeech="n"><Definition>יצור חי</Definition></Synset>
    <Synset id="s-ratz" ili="i5" partOfSpeech="v"><Definition>נע במהירות ברגליו</Definition></Synset>
    <Synset id="s-gadol" ili="i7" partOfSpeech="a"><Definition>בעל ממדים נכבדים</Definition></Synset>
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
    assert_eq!(he.concept_count().value, 5.0);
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

// =========================================================================
// Phase 3 — Hebrew the LANGUAGE: the grammar hooks, the three Lambek types,
// the tokenizer normalizations, and the realiser. English byte-identity is
// asserted alongside each, so a Hebrew value can never silently become the
// shared default.
// =========================================================================

/// A.2 — every grammar/NLG hook answers with Hebrew's value, and the SAME
/// hooks on English still answer with English's. One test, both sides: the
/// point of the `GrammarProfile` is that neither language is the default.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn the_grammar_hooks_are_per_language() {
    use crate::cognitive::linguistics::lambek::types::svo;
    let he = aligned_fixture();
    let en = english_sample();

    assert_eq!(he.adjective_type(), svo::adjective_postnominal());
    assert_eq!(en.adjective_type(), svo::adjective());

    assert_eq!(he.copula(), "הוא");
    assert_eq!(en.copula(), "is");
    assert_eq!(he.negator(), "לא");
    assert_eq!(en.negator(), "not");
    assert_eq!(he.affirmation_marker(), "כן.");
    assert_eq!(en.affirmation_marker(), "Yes.");
    assert_eq!(he.denial_marker(), "לא,");
    assert_eq!(en.denial_marker(), "No,");

    // Hebrew has no indefinite article; English's is phonologically
    // conditioned.
    assert_eq!(he.indefinite_article("כלב"), "");
    assert_eq!(en.indefinite_article("dog"), "a ");
    assert_eq!(en.indefinite_article("animal"), "an ");

    // The propriety cue is DERIVED from the script, not declared: Hebrew is
    // unicameral, so there is no capital to read it off.
    assert!(en.capitalization_marks_propriety());
    assert!(!he.capitalization_marks_propriety());

    // Polar questions: particle vs copula fronting.
    assert_eq!(
        he.realize_copula_question("כלב", "יונק"),
        "האם כלב הוא יונק?"
    );
    assert_eq!(
        en.realize_copula_question("a dog", "a mammal"),
        "is a dog a mammal?"
    );
}

/// A.2 — the covert copula and the sentence-initial question words are
/// Hebrew's alone; English takes the (absent) defaults.
#[pr4xis::praxis_value(Verifiable, Honest)]
#[test]
fn the_covert_copula_and_question_words_are_hebrews_alone() {
    use crate::cognitive::linguistics::lambek::types::svo;
    let he = aligned_fixture();
    let en = english_sample();

    for w in ["הוא", "היא", "הם", "הן", "זה", "זאת", "זו", "זהו", "זוהי"] {
        assert!(he.is_covert_copula(w), "{w} spells out the covert copula");
    }
    assert!(
        !he.is_covert_copula("כלב"),
        "a content word is not a copula"
    );
    for w in ["is", "he", "it", "this"] {
        assert!(
            !en.is_covert_copula(w),
            "English's present-tense copula is OVERT — nothing spells out a covert one"
        );
    }

    // A.3 — the two sentence-initial question categories.
    assert_eq!(
        he.sentence_initial_question_type("האם"),
        Some(svo::polar_question_particle())
    );
    assert_eq!(
        he.sentence_initial_question_type("מה"),
        Some(svo::definitional_wh())
    );
    assert_eq!(
        he.sentence_initial_question_type("מי"),
        Some(svo::definitional_wh())
    );
    assert_eq!(he.sentence_initial_question_type("כלב"), None);
    // English types its interrogatives from the loaded OLiA→CCG functor, not
    // from a per-language word list — so this hook stays silent for it.
    for w in ["what", "who", "is", "which"] {
        assert_eq!(en.sentence_initial_question_type(w), None);
    }
}

/// A.5 test 9 — the ADJECTIVE is postnominal: the token גדול carries `N\N`,
/// not the `N/N` the loaded CCGbank row (English-ordered) supplies.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn adjective_is_postnominal() {
    use crate::cognitive::linguistics::lambek::tokenize::tokenize;
    use crate::cognitive::linguistics::lambek::types::svo;
    let he = aligned_fixture();
    let tokens = tokenize("כלב גדול", &he);
    assert_eq!(tokens.len(), 2, "got {tokens:?}");
    assert_eq!(tokens[1].word, "גדול");
    assert_eq!(
        tokens[1].lambek_type,
        svo::adjective_postnominal(),
        "the Hebrew attributive adjective takes its noun on the LEFT"
    );

    // English is untouched: its attributive adjective is still prenominal.
    let en = english_sample();
    let en_tokens = tokenize("big dog", &en);
    assert_eq!(en_tokens[0].word, "big");
    assert_eq!(en_tokens[0].lambek_type, svo::adjective());
}

/// A.5 test 15 — the polar particle האם types as `(S[q]/N)/N`, so the whole
/// clause reduces to a question over two bare nouns (no article to lift them
/// to `NP` with, and no overt copula).
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn polar_question_particle_yields_a_question() {
    use crate::cognitive::linguistics::lambek::montague;
    use crate::cognitive::linguistics::lambek::reduce::chart_reduce;
    use crate::cognitive::linguistics::lambek::tokenize::tokenize_with_alternatives;
    use crate::cognitive::linguistics::lambek::types::{LambekType, svo};
    let he = aligned_fixture();
    let (tokens, alternatives) = tokenize_with_alternatives("האם כלב יונק", &he);
    assert_eq!(tokens.len(), 3, "got {tokens:?}");
    assert_eq!(tokens[0].lambek_type, svo::polar_question_particle());

    let words: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();
    let mut type_sets: Vec<Vec<LambekType>> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let mut set = alloc::vec![t.lambek_type.clone()];
        set.extend(alternatives[i].iter().cloned());
        type_sets.push(set);
    }
    let reduction = chart_reduce(&words, &type_sets);
    assert!(reduction.success, "האם כלב יונק must reduce");
    assert_eq!(
        reduction.final_type,
        Some(LambekType::q()),
        "…and it must reduce to a QUESTION, not a declarative"
    );

    // …and the semantics agrees: the turn is a Question, so the chat routes
    // to the answer layer rather than the explore fallback.
    let meaning = montague::interpret(&reduction.remaining, &he);
    assert!(meaning.is_question(), "got {meaning:?}");
}

/// A.5 test 16 — the covert copula is dropped strictly BETWEEN two nouns, so
/// "כלב הוא יונק" parses like the juxtaposed "כלב יונק". The guard is the
/// point: sentence-initial "הוא רץ" keeps its subject pronoun.
#[pr4xis::praxis_value(Verifiable, Honest)]
#[test]
fn covert_copula_dropped_between_nouns() {
    use crate::cognitive::linguistics::lambek::tokenize::tokenize;
    let he = aligned_fixture();

    let overt = tokenize("האם כלב הוא יונק", &he);
    let surfaces: Vec<&str> = overt.iter().map(|t| t.word.as_str()).collect();
    assert_eq!(surfaces, alloc::vec!["האם", "כלב", "יונק"]);

    let declarative = tokenize("כלב הוא יונק", &he);
    assert_eq!(declarative.len(), 2, "got {declarative:?}");

    // GUARD: the pronoun as SUBJECT survives — nothing precedes it, so the
    // between-two-nominals condition never holds.
    let subject = tokenize("הוא רץ", &he);
    assert_eq!(subject.len(), 2, "got {subject:?}");
    assert_eq!(subject[0].word, "הוא");

    // English is untouched — its `is_covert_copula` is the default `false`,
    // so no token is ever dropped.
    let en = english_sample();
    assert_eq!(tokenize("a dog is a mammal", &en).len(), 5);
    assert_eq!(tokenize("it runs", &en).len(), 2);
}

/// A.5 test 17 — the definitional wh word types as `S[wq]/N` and takes ONE
/// bare noun, with the demonstrative copula normalized away ("מה זה כלב" →
/// "מה כלב").
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn definitional_wh_asks_for_a_definition() {
    use crate::cognitive::linguistics::lambek::tokenize::tokenize;
    use crate::cognitive::linguistics::lambek::types::{LambekType, reduce, svo};
    let he = aligned_fixture();

    let tokens = tokenize("מה זה כלב", &he);
    let surfaces: Vec<&str> = tokens.iter().map(|t| t.word.as_str()).collect();
    assert_eq!(surfaces, alloc::vec!["מה", "כלב"]);
    assert_eq!(tokens[0].lambek_type, svo::definitional_wh());
    assert_eq!(
        reduce(&tokens[0].lambek_type, &tokens[1].lambek_type),
        Some(LambekType::wq()),
        "S[wq]/N + N must reduce to the wh-question"
    );

    // The bare form parses identically.
    let bare = tokenize("מה כלב", &he);
    assert_eq!(bare.len(), 2);
    assert_eq!(bare[0].lambek_type, svo::definitional_wh());
}

/// A.5 test 10 — the Lemon payoff: `translate` crosses between the two
/// lexicons through the shared CILI index alone, in BOTH directions, with no
/// bilingual dictionary anywhere in the tree.
#[pr4xis::praxis_value(Verifiable, Honest)]
#[test]
fn translates_to_and_from_english_via_ili() {
    use crate::cognitive::linguistics::language::translate;
    let he = aligned_fixture();
    let en = english_sample();

    assert!(
        translate("כלב", &he, &en).contains(&"dog".to_string()),
        "got {:?}",
        translate("כלב", &he, &en)
    );
    assert!(
        translate("dog", &en, &he).iter().any(|w| w == "כֶּלֶב"),
        "the English→Hebrew direction returns the STORED (vocalized) lemma; got {:?}",
        translate("dog", &en, &he)
    );
    assert!(translate("רץ", &he, &en).contains(&"run".to_string()));
    assert!(translate("חיה", &he, &en).contains(&"animal".to_string()));

    // Honest empty: `cat` (i2) has no Hebrew counterpart in this fixture, so
    // nothing is returned rather than a nearest guess.
    assert!(translate("cat", &en, &he).is_empty());
    // …and an unknown surface resolves to no ili at all.
    assert!(he.ili_of("גרגיר").is_empty());
}

/// A.5 test 18 — Hebrew runs through the SHARED `&dyn Language` tokenizer,
/// the same trait object English rides.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn plugs_into_the_shared_dyn_language_pipeline() {
    use crate::cognitive::linguistics::lambek::tokenize::tokenize;
    let he = aligned_fixture();
    let lang: &dyn Language = &he;
    let tokens = tokenize("כלב רץ", lang);
    assert_eq!(tokens.len(), 2, "got {tokens:?}");
    assert_eq!(tokens[0].word, "כלב");
    assert_eq!(tokens[1].word, "רץ");
}

/// A.5 (the realiser) — every generated surface is Hebrew's, composed from
/// the same grammar functions English's answers come from.
#[pr4xis::praxis_value(Verifiable)]
#[test]
fn the_realiser_generates_hebrew() {
    use crate::cognitive::linguistics::pragmatics::realize::{
        ResponseContent, realize, realize_negation, sentence_copula, sentence_relation,
    };
    use crate::cognitive::linguistics::pragmatics::response::ResponseFrame;
    let he = aligned_fixture();

    assert_eq!(sentence_copula("כלב", "יונק", &he), "כלב הוא יונק");
    assert_eq!(
        sentence_relation("כלב", "יונק", None, &he),
        "כלב הוא יונק",
        "the is-a default reduces to the plain copula sentence"
    );
    assert_eq!(
        realize_negation("כלב", "דג", None, &he),
        "לא, כלב הוא לא דג."
    );
    assert_eq!(
        he.realize_copula_question("כלב", "יונק"),
        "האם כלב הוא יונק?"
    );

    // The AssertKnowledge frame's affirmed taxonomy sentence.
    let content = ResponseContent::new(ResponseFrame::AssertKnowledge)
        .with_predicate("is_a")
        .with_entity("כלב")
        .with_entity("יונק");
    assert!(
        realize(&content, &he).starts_with("כן. כלב הוא יונק."),
        "got {:?}",
        realize(&content, &he)
    );
}
