//! The evidence tiers, one test each, plus the rejections that keep the
//! taxonomy zero-fabrication.

use alloc::{format, string::String, string::ToString, vec, vec::Vec};

use super::*;
use crate::cognitive::linguistics::english::english_from_wordnet;
use crate::social::software::markup::xml::lmf::multiwordnet::read_multiwordnet;
use crate::social::software::markup::xml::lmf::reader::read_wordnet;

/// A reference lexicon shaped to exercise every tier: a polysemous noun with a
/// discriminating definition (`dog`), a three-way synonym set (`flu`), a
/// monosemous noun (`neurosurgery`), a partial synonym overlap (`group`/`team`
/// vs `ensemble`), a pair separable only by gloss overlap (`table`), and a pair
/// NOT separable at all (`mouse`, whose two definitions share their only
/// content word).
fn reference() -> Lexicon {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="ref" label="Reference" language="en" email="" license="" version="1.0" url="">
    <LexicalEntry id="e-dog"><Lemma writtenForm="dog" partOfSpeech="n"/>
      <Sense id="dog-1" synset="s-dog-animal"/><Sense id="dog-2" synset="s-dog-person"/></LexicalEntry>
    <LexicalEntry id="e-influenza"><Lemma writtenForm="influenza" partOfSpeech="n"/><Sense id="i-1" synset="s-flu"/></LexicalEntry>
    <LexicalEntry id="e-flu"><Lemma writtenForm="flu" partOfSpeech="n"/><Sense id="f-1" synset="s-flu"/></LexicalEntry>
    <LexicalEntry id="e-grippe"><Lemma writtenForm="grippe" partOfSpeech="n"/><Sense id="g-1" synset="s-flu"/></LexicalEntry>
    <LexicalEntry id="e-neuro"><Lemma writtenForm="neurosurgery" partOfSpeech="n"/><Sense id="n-1" synset="s-neuro"/></LexicalEntry>
    <LexicalEntry id="e-group"><Lemma writtenForm="group" partOfSpeech="n"/><Sense id="gr-1" synset="s-band"/></LexicalEntry>
    <LexicalEntry id="e-team"><Lemma writtenForm="team" partOfSpeech="n"/><Sense id="t-1" synset="s-band"/></LexicalEntry>
    <LexicalEntry id="e-ensemble"><Lemma writtenForm="ensemble" partOfSpeech="n"/><Sense id="en-1" synset="s-ensemble"/></LexicalEntry>
    <LexicalEntry id="e-table"><Lemma writtenForm="table" partOfSpeech="n"/>
      <Sense id="ta-1" synset="s-table-data"/><Sense id="ta-2" synset="s-table-furniture"/></LexicalEntry>
    <LexicalEntry id="e-mouse"><Lemma writtenForm="mouse" partOfSpeech="n"/>
      <Sense id="m-1" synset="s-mouse-animal"/><Sense id="m-2" synset="s-mouse-device"/></LexicalEntry>
    <LexicalEntry id="e-run"><Lemma writtenForm="run" partOfSpeech="v"/><Sense id="r-1" synset="s-run"/></LexicalEntry>
    <Synset id="s-dog-animal" ili="i-dog" partOfSpeech="n"><Definition>a member of the genus Canis, a domesticated carnivore</Definition></Synset>
    <Synset id="s-dog-person" ili="i-cad" partOfSpeech="n"><Definition>a smarmy unpleasant person</Definition></Synset>
    <Synset id="s-flu" ili="i-flu" partOfSpeech="n"><Definition>an acute contagious viral disease</Definition></Synset>
    <Synset id="s-neuro" ili="i-neuro" partOfSpeech="n"><Definition>surgery on the nervous system</Definition></Synset>
    <Synset id="s-band" ili="i-band" partOfSpeech="n"><Definition>a cooperative unit</Definition></Synset>
    <Synset id="s-ensemble" ili="i-ensemble" partOfSpeech="n"><Definition>a group of musicians</Definition></Synset>
    <Synset id="s-table-data" ili="i-tabular" partOfSpeech="n"><Definition>a set of data arranged in rows and columns</Definition></Synset>
    <Synset id="s-table-furniture" ili="i-table" partOfSpeech="n"><Definition>a piece of furniture with a flat top</Definition></Synset>
    <Synset id="s-mouse-animal" ili="i-mouse" partOfSpeech="n"><Definition>a small rodent</Definition></Synset>
    <Synset id="s-mouse-device" ili="i-pointer" partOfSpeech="n"><Definition>a small pointing device</Definition></Synset>
    <Synset id="s-run" ili="i-run" partOfSpeech="v"><Definition>move fast on foot</Definition></Synset>
  </Lexicon>
</LexicalResource>"#;
    english_from_wordnet(&read_wordnet(xml).expect("reference fixture must parse"))
}

/// Wrap glosses in the MultiWordNet syntax the satellite lexicons ship in.
/// `(id, pos, gloss, lemma)`.
fn satellite(rows: &[(&str, &str, &str, &str)]) -> WordNet {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<multiwordnet language="hebrew" version="1.0" id_version="test"><synsets>"#,
    );
    for (id, pos, gloss, lemma) in rows {
        xml.push_str(&format!(
            r#"<synset id="{id}" pos="{pos}"><gloss>{gloss}</gloss>
               <synonyms belongs="synset"><lemma>{lemma}</lemma></synonyms></synset>"#
        ));
    }
    xml.push_str("</synsets></multiwordnet>");
    read_multiwordnet(&xml).expect("satellite fixture must parse")
}

/// The `ili` each synset ended up with, in input order.
fn ilis(wn: &WordNet) -> Vec<Option<&str>> {
    wn.synsets.iter().map(|s| s.ili.as_deref()).collect()
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_synonym_set_identifies_its_synset_outright() {
    // Tier 1. Two mutual synonyms co-occur in exactly one reference synset;
    // listing them IS naming that synset, with nothing left to disambiguate.
    let mut wn = satellite(&[("s1", "n", "influenza, flu", "שפעת")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-flu")]);
    assert_eq!(report.tier(AnchorTier::SynsetIdentification), 1);
    assert_eq!(report.tie_broken, 0);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_monosemous_term_needs_no_disambiguation() {
    // Tier 2.
    let mut wn = satellite(&[("s1", "n", "neurosurgery", "נוירוכירורגיה")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-neuro")]);
    assert_eq!(report.tier(AnchorTier::Monosemous), 1);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn two_agreeing_terms_outvote_one() {
    // Tier 3. No synset holds all three terms, but `s-band` holds two of them
    // and `s-ensemble` only one — two independent synonyms agreeing on a sense
    // is evidence, one is not.
    let mut wn = satellite(&[("s1", "n", "group, team, ensemble", "חבר")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-band")]);
    assert_eq!(report.tier(AnchorTier::TermAgreement), 1);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_parenthetical_elaboration_disambiguates_by_gloss_overlap() {
    // Tier 4 (Lesk 1986). `table` alone is ambiguous; its elaboration overlaps
    // exactly one reference definition.
    let mut wn = satellite(&[("s1", "n", "table (piece of furniture)", "שולחן")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-table")]);
    assert_eq!(report.tier(AnchorTier::GlossOverlap), 1);

    // And the terms that FOLLOW a parenthetical are still terms — splitting on
    // nesting depth, not on the first '('.
    let (terms, context) = split_gloss("table (piece of furniture), desk");
    assert_eq!(terms, vec!["table".to_string(), "desk".to_string()]);
    assert!(context.contains("furniture"));
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn the_headword_itself_is_not_evidence_about_which_sense_it_is() {
    // A definition that merely repeats the gloss's own term must not score:
    // both `mouse` senses would otherwise match "mouse", and the tier would
    // fire on no information at all. Here the probe reduces to `small`, which
    // BOTH definitions carry — a real tie, resolved by the reference lexicon's
    // own sense order (`s-mouse-animal` is listed first).
    let mut wn = satellite(&[("s1", "n", "mouse (a small one)", "עכבר")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-mouse")]);
    assert_eq!(report.tie_broken, 1);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn an_ambiguous_gloss_anchors_nothing_rather_than_guessing() {
    // THE rule. `dog` names two reference senses and the gloss offers no
    // evidence for either. The synset keeps its lemma (it stays available for
    // lookup and definition) and asserts no is-a edge.
    let mut wn = satellite(&[("s1", "n", "dog", "כלב")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![None]);
    assert_eq!(report.anchored, 0);
    assert_eq!(report.rejected.ambiguous, 1);
    // The word survives; only the taxonomy claim is withheld.
    assert_eq!(wn.synsets[0].members, vec!["כלב".to_string()]);

    // Given evidence, the SAME word anchors — and to the animal, not the cad.
    let mut wn = satellite(&[("s1", "n", "dog (of the genus Canis, domesticated)", "כלב")]);
    anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-dog")]);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_gloss_that_describes_a_word_is_refused_before_any_lookup() {
    // `defective spelling of חיתול` contains the reference term `spelling`,
    // which would match confidently and wrongly. The frame is recognised first.
    let mut wn = satellite(&[
        ("s1", "n", "defective spelling of חיתול", "חתול"),
        ("s2", "n", "plural of דבר", "דברים"),
        ("s3", "n", "see כלב", "כלבה"),
    ]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![None, None, None]);
    assert_eq!(report.rejected.metalinguistic, 3);
    assert_eq!(report.rejected.foreign_script, 0);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_gloss_in_the_satellites_own_script_is_not_a_translation() {
    // Recognised through the REFERENCE lexicon's writing system, so this rule
    // names no language and holds for any reference/satellite pair.
    let mut wn = satellite(&[("s1", "n", "כלי נגינה", "חליל")]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![None]);
    assert_eq!(report.rejected.foreign_script, 1);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_part_of_speech_mismatch_blocks_an_otherwise_perfect_term_match() {
    // `run` is a reference VERB. A satellite NOUN glossed `run` must not
    // anchor to it — and the same gloss as a verb must.
    let mut wn = satellite(&[("s1", "n", "run", "ריצה"), ("s2", "v", "run", "רץ")]);
    anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![None, Some("i-run")]);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_declared_index_is_never_overwritten_by_an_inferred_one() {
    let mut wn = satellite(&[("s1", "n", "influenza, flu", "שפעת")]);
    wn.synsets[0].ili = Some("i-already-known".to_string());
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![Some("i-already-known")]);
    assert_eq!(report.already_anchored, 1);
    assert_eq!(report.anchored, 0);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn an_unknown_term_and_an_empty_gloss_are_counted_apart() {
    let mut wn = satellite(&[
        ("s1", "n", "quomplifram", "פלוני"),
        ("s2", "n", "1234 ...", "אלמוני"),
    ]);
    let report = anchor_by_gloss(&mut wn, &reference());
    assert_eq!(ilis(&wn), vec![None, None]);
    assert_eq!(report.rejected.unknown_term, 1);
    assert_eq!(report.rejected.no_terms, 1);
    assert_eq!(report.rejected.total(), 2);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn a_leading_article_or_infinitive_marker_is_not_part_of_the_lemma() {
    let (terms, _) = split_gloss("a window");
    assert_eq!(terms, vec!["window".to_string()]);
    let (terms, _) = split_gloss("to fish");
    assert_eq!(terms, vec!["fish".to_string()]);
    // Duplicate segments collapse; case is normalized.
    let (terms, _) = split_gloss("Decline, decline; fall.");
    assert_eq!(terms, vec!["decline".to_string(), "fall".to_string()]);
}

#[pr4xis::praxis_value(Verifiable, Deterministic)]
#[test]
fn the_pass_is_deterministic_so_the_emitted_bundle_is_byte_identical() {
    let rows = &[
        ("s1", "n", "influenza, flu", "שפעת"),
        ("s2", "n", "table (piece of furniture)", "שולחן"),
        ("s3", "n", "group, team, ensemble", "חבר"),
        ("s4", "n", "dog", "כלב"),
    ];
    let reference = reference();
    let (mut a, mut b) = (satellite(rows), satellite(rows));
    let (ra, rb) = (
        anchor_by_gloss(&mut a, &reference),
        anchor_by_gloss(&mut b, &reference),
    );
    assert_eq!(ilis(&a), ilis(&b));
    assert_eq!(ra.anchored, rb.anchored);
    assert_eq!(ra.by_tier, rb.by_tier);
    assert_eq!(ilis(&a), vec![Some("i-flu"), Some("i-table"), Some("i-band"), None]);
}
