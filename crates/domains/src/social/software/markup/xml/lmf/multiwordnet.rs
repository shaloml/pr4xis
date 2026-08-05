//! The MultiWordNet XML concrete syntax — a SECOND serialization of the one
//! WordNet ontology in [`super::ontology`].
//!
//! [`super::reader`] reads Global WordNet LMF (`<LexicalResource><Lexicon>`,
//! Vossen et al. 2013). This module reads the older **MultiWordNet** interchange
//! format (`<multiwordnet><synsets><synset>`) introduced by the MultiWordNet
//! project (Pianta, Bentivogli & Girardi 2002) and still used by every
//! MultiWordNet-derived satellite lexicon. Both are surface syntaxes over the
//! SAME ontology: the reader's whole job is to land on the identical
//! [`WordNet`] value, so everything downstream — the folds, the compact codec,
//! the store bundles, the lenses — is written once and does not know which
//! syntax a lexicon arrived in.
//!
//! ## The structural difference that matters
//!
//! WN-LMF is **entry-primary**: `<LexicalEntry>` carries the lemma, and its
//! `<Sense synset="…">` children point OUT at synsets. MultiWordNet is
//! **synset-primary**: `<synset>` carries its own `<synonyms><lemma>` children
//! and there is no lexical-entry layer at all. So the reader must SYNTHESIZE
//! the entry layer, inverting `synset → lemmas` into `lemma → senses`; a lemma
//! appearing in three synsets becomes ONE entry with three `<Sense>`s, which is
//! what every WN-LMF consumer expects. Synthesized ids are derived
//! deterministically from the lemma and the synset id (never a counter), so the
//! same input yields byte-identical output on every run — the content-address
//! discipline the `.prx` pipeline depends on.
//!
//! ## What the format does NOT carry
//!
//! A MultiWordNet `<synset>` has **no `ili` attribute**. The interlingual index
//! is exactly what makes a satellite lexicon usable (it is how the taxonomy is
//! pulled back from a reference lexicon — see
//! [`hebrew`](crate::cognitive::linguistics::hebrew)), so a MultiWordNet
//! lexicon is inert until its senses are identified some other way. For the
//! gloss-bearing dialects that is
//! [`gloss_anchor`](crate::cognitive::linguistics::gloss_anchor), which
//! recovers the `ili` from the gloss against a reference lexicon. This reader
//! leaves `ili: None` and does not guess.
//!
//! Literature: Pianta, E., Bentivogli, L. & Girardi, C. (2002)
//! "MultiWordNet: developing an aligned multilingual database", *Proceedings of
//! the First International Conference on Global WordNet*, Mysore, pp. 293–302.

#[allow(unused_imports)]
use alloc::{format, string::String, string::ToString, vec, vec::Vec};

use hashbrown::HashMap;

use super::ontology::*;
use super::reader::LmfReadError;
use crate::social::software::markup::xml::ontology::{XmlElement, XmlNode};
use crate::social::software::markup::xml::reader as xml_reader;

/// Read a MultiWordNet XML document into the SAME [`WordNet`] value
/// [`read_wordnet`](super::reader::read_wordnet) produces from WN-LMF.
///
/// The root is `<multiwordnet>`; `<synsets>` holds the `<synset>` elements.
/// Each synset contributes its `<gloss>` as the single
/// [`definitions`](Synset::definitions) entry, its `<synonyms><lemma>` children
/// as [`members`](Synset::members) AND as the synthesized
/// [`entries`](WordNet::entries), and its `<semantic_rels><relation>` children
/// as [`relations`](Synset::relations).
///
/// `ili` is left `None` on every synset — the format has no interlingual index
/// (see the module doc).
pub fn read_multiwordnet(xml_text: &str) -> Result<WordNet, LmfReadError> {
    let xml_doc =
        xml_reader::read_xml(xml_text).map_err(|e| LmfReadError::Xml(e.message.clone()))?;

    let root = xml_doc
        .find_all("multiwordnet")
        .into_iter()
        .next()
        .ok_or_else(|| LmfReadError::Structure("no multiwordnet element found".into()))?;

    let lexicon = LexiconMetadata {
        language: attr_value(root, "language"),
        version: attr_value(root, "version"),
        // `id_version` names the build the file came from ("wiktextract",
        // "merged", "1.6"). It is the only identity the format carries, so it
        // becomes the lexicon id rather than being dropped.
        id: attr_value(root, "id_version"),
        ..LexiconMetadata::default()
    };

    let mut synsets = Vec::new();
    // lemma → the senses it expresses, in document order. The inversion that
    // turns a synset-primary format into the entry-primary shape WN-LMF
    // consumers read; `Vec` (not a set) because a lemma legitimately expresses
    // many synsets and every one is a distinct sense.
    let mut lemma_senses: HashMap<String, Vec<Sense>> = HashMap::new();
    // Each synthesized entry's part of speech is its FIRST synset's — the same
    // lemma under two parts of speech (Hebrew דג "fish" n / "to fish" v) is
    // therefore two entries, keyed below by `lemma\u{1}pos`.
    let mut entry_pos: HashMap<String, LmfPos> = HashMap::new();

    for synsets_elem in root.children.iter().filter_map(element) {
        if synsets_elem.name.local != "synsets" {
            continue;
        }
        for elem in synsets_elem.children.iter().filter_map(element) {
            if elem.name.local != "synset" {
                continue;
            }
            let Some((synset, lemmas)) = read_synset(elem) else {
                continue;
            };
            for lemma in &lemmas {
                let key = format!("{lemma}\u{1}{}", synset.pos.to_tag());
                entry_pos.insert(key.clone(), synset.pos);
                lemma_senses.entry(key).or_default().push(Sense {
                    // Deterministic, collision-free, and readable: the sense IS
                    // the (lemma, synset) pair, so the id is spelled as one.
                    id: format!("{lemma}%{}", synset.id),
                    synset: synset.id.clone(),
                    // MultiWordNet carries none of the sense-level WN-LMF
                    // layers — no sense relations, no subcategorization, no
                    // adjective position, no corpus counts. Empty is the
                    // faithful reading, not a stub.
                    relations: Vec::new(),
                    subcat: Vec::new(),
                    adjposition: None,
                    dc_source: None,
                    counts: Vec::new(),
                });
            }
            synsets.push(synset);
        }
    }

    // Sorted so the entry order is a function of the CONTENT, not of hash-map
    // iteration — the emitted `.prx` has to be byte-identical across runs.
    let mut keys: Vec<String> = lemma_senses.keys().cloned().collect();
    keys.sort_unstable();
    let entries = keys
        .into_iter()
        .map(|key| {
            let (written_form, _) = key.split_once('\u{1}').unwrap_or((key.as_str(), ""));
            let pos = entry_pos.get(&key).copied().unwrap_or(LmfPos::Other);
            LexicalEntry {
                id: format!("{written_form}-{}", pos.to_tag()),
                lemma: Lemma {
                    written_form: written_form.to_string(),
                    pos,
                    script: None,
                    pronunciations: Vec::new(),
                },
                senses: lemma_senses.get(&key).cloned().unwrap_or_default(),
                forms: Vec::new(),
                syntactic_behaviours: Vec::new(),
            }
        })
        .collect();

    Ok(WordNet {
        lexicon,
        synsets,
        entries,
        // MultiWordNet has no subcategorization-frame layer at all.
        syntactic_behaviours: Vec::new(),
    })
}

/// Read one `<synset>` into a [`Synset`] plus the lemmas it lists, or `None`
/// when it carries no `id` (the one attribute without which nothing can refer
/// to it).
fn read_synset(elem: &XmlElement) -> Option<(Synset, Vec<String>)> {
    let id = attr_value(elem, "id")?;
    let pos = LmfPos::parse(&attr_value(elem, "pos").unwrap_or_default());

    let mut definitions = Vec::new();
    let mut lemmas: Vec<String> = Vec::new();
    let mut relations = Vec::new();

    for child in elem.children.iter().filter_map(element) {
        match child.name.local.as_str() {
            // MultiWordNet's `<gloss>` IS WN-LMF's `<Definition>` — one per
            // synset, and the only sense evidence the format carries.
            "gloss" => {
                let text = text_content(child);
                if !text.is_empty() {
                    definitions.push(text);
                }
            }
            "synonyms" => {
                for lemma_elem in child.children.iter().filter_map(element) {
                    if lemma_elem.name.local != "lemma" {
                        continue;
                    }
                    let text = text_content(lemma_elem);
                    // `GAP!` is MultiWordNet's explicit marker for a synset
                    // present in the reference wordnet with NO word in this
                    // language — a lexical gap. It is a statement ABOUT the
                    // language, not a word IN it, so it must never be indexed
                    // as one.
                    if text.is_empty() || text == "GAP!" || lemmas.contains(&text) {
                        continue;
                    }
                    lemmas.push(text);
                }
            }
            "semantic_rels" => {
                for rel in child.children.iter().filter_map(element) {
                    if rel.name.local != "relation" {
                        continue;
                    }
                    if let (Some(rel_type), Some(target)) =
                        (attr_value(rel, "type"), attr_value(rel, "target_id"))
                    {
                        relations.push(SynsetRelation {
                            rel_type: parse_mwn_relation(&rel_type),
                            target,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    Some((
        Synset {
            id,
            // The format carries no interlingual index. See the module doc.
            ili: None,
            pos,
            members: lemmas.clone(),
            definitions,
            ili_definition: None,
            examples: Vec::new(),
            relations,
            lexfile: None,
            dc_source: None,
            confidence_score: None,
        },
        lemmas,
    ))
}

/// Map a MultiWordNet relation name onto the WN-LMF
/// [`SynsetRelationType`] the rest of the system reads.
///
/// MultiWordNet spells its relations in the EuroWordNet `HAS-*` style
/// (Vossen 1998 §3) where WN-LMF uses the Princeton names; the two vocabularies
/// denote the same relations, so this is a renaming, not a reinterpretation. A
/// name outside the mapped set is preserved verbatim through
/// [`SynsetRelationType::Other`] rather than dropped — an unknown relation is
/// information, and silently discarding it would make the reader lossy.
fn parse_mwn_relation(name: &str) -> SynsetRelationType {
    match name {
        "HAS-HYPERNYM" => SynsetRelationType::Hypernym,
        "HAS-HYPONYM" => SynsetRelationType::Hyponym,
        "HAS-INSTANCE" => SynsetRelationType::InstanceHyponym,
        "BELONGS-TO-CLASS" => SynsetRelationType::InstanceHypernym,
        "HAS-HOLO-MEMBER" => SynsetRelationType::HoloMember,
        "HAS-HOLO-PART" => SynsetRelationType::HoloPart,
        "HAS-HOLO-MADEOF" => SynsetRelationType::HoloSubstance,
        "HAS-MERO-MEMBER" => SynsetRelationType::MeroMember,
        "HAS-MERO-PART" => SynsetRelationType::MeroPart,
        "HAS-MERO-MADEOF" => SynsetRelationType::MeroSubstance,
        "CAUSES" => SynsetRelationType::Causes,
        "IS-CAUSED-BY" => SynsetRelationType::IsCausedBy,
        "ENTAILS" => SynsetRelationType::Entails,
        "IS-ENTAILED-BY" => SynsetRelationType::IsEntailedBy,
        "SIMILAR-TO" => SynsetRelationType::Similar,
        "ALSO-SEE" => SynsetRelationType::Also,
        "HAS-ATTRIBUTE" => SynsetRelationType::Attribute,
        other => SynsetRelationType::Other(other.to_string()),
    }
}

/// The element children of a node, skipping text and comments.
fn element(node: &XmlNode) -> Option<&XmlElement> {
    match node {
        XmlNode::Element(e) => Some(e),
        _ => None,
    }
}

/// An element's direct `#PCDATA`, trimmed — MultiWordNet pretty-prints its
/// `<lemma>`/`<gloss>` content across lines, so the surrounding whitespace is
/// layout, never part of the word.
fn text_content(elem: &XmlElement) -> String {
    elem.children
        .iter()
        .map(|c| c.text_content())
        .collect::<String>()
        .trim()
        .to_string()
}

fn attr_value(elem: &XmlElement, name: &str) -> Option<String> {
    elem.attributes
        .iter()
        .find(|a| a.name.qualified() == name)
        .map(|a| a.value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One synset with two lemmas, one lemma shared across two synsets under
    /// two parts of speech, a lexical gap, and a semantic relation — the four
    /// structural facts that distinguish the format from WN-LMF.
    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<multiwordnet language="hebrew" version="1.0" id_version="wiktextract">
 <synsets>
  <synset id="s-fish-n" pos="n">
    <gloss>fish</gloss>
    <synonyms belongs="synset">
      <lemma>דג</lemma>
      <lemma>דגה</lemma>
    </synonyms>
  </synset>
  <synset id="s-fish-v" pos="v">
    <gloss>to fish</gloss>
    <synonyms belongs="synset">
      <lemma>דג</lemma>
    </synonyms>
  </synset>
  <synset id="s-gap" pos="n">
    <synonyms belongs="synset">
      <lemma>GAP!</lemma>
    </synonyms>
    <semantic_rels>
      <relation type="HAS-HYPERNYM" target_id="s-fish-n" pos="n"/>
    </semantic_rels>
  </synset>
 </synsets>
</multiwordnet>"#;

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn synsets_carry_their_gloss_lemmas_and_pos() {
        let wn = read_multiwordnet(SAMPLE).expect("parse");
        assert_eq!(wn.lexicon.language.as_deref(), Some("hebrew"));
        assert_eq!(wn.lexicon.id.as_deref(), Some("wiktextract"));
        assert_eq!(wn.synsets.len(), 3);

        let fish = &wn.synsets[0];
        assert_eq!(fish.id, "s-fish-n");
        assert_eq!(fish.pos, LmfPos::Noun);
        assert_eq!(fish.definitions, vec!["fish".to_string()]);
        assert_eq!(fish.members, vec!["דג".to_string(), "דגה".to_string()]);
        // The format carries no interlingual index — the reader does not guess.
        assert!(fish.ili.is_none());
        assert_eq!(wn.synsets[1].pos, LmfPos::Verb);
    }

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn the_entry_layer_is_synthesized_by_inverting_synset_to_lemma() {
        let wn = read_multiwordnet(SAMPLE).expect("parse");
        // Three entries: דג as a noun, דג as a verb, דגה as a noun. The same
        // written form under two parts of speech is two entries, not one.
        assert_eq!(wn.entries.len(), 3);
        let dag_n = wn
            .entries
            .iter()
            .find(|e| e.lemma.written_form == "דג" && e.lemma.pos == LmfPos::Noun)
            .expect("דג as a noun");
        assert_eq!(dag_n.senses.len(), 1);
        assert_eq!(dag_n.senses[0].synset, "s-fish-n");
        let dag_v = wn
            .entries
            .iter()
            .find(|e| e.lemma.written_form == "דג" && e.lemma.pos == LmfPos::Verb)
            .expect("דג as a verb");
        assert_eq!(dag_v.senses[0].synset, "s-fish-v");
    }

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn a_lexical_gap_is_a_statement_about_the_language_not_a_word_in_it() {
        let wn = read_multiwordnet(SAMPLE).expect("parse");
        // The `GAP!` synset survives (it is a real concept the language lacks
        // a word for, and it still carries relations) but contributes no
        // member and no entry — nothing may ever look up "GAP!".
        let gap = wn.synsets.iter().find(|s| s.id == "s-gap").expect("gap");
        assert!(gap.members.is_empty());
        assert!(!wn.entries.iter().any(|e| e.lemma.written_form == "GAP!"));
    }

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn eurowordnet_relation_names_map_onto_the_princeton_vocabulary() {
        let wn = read_multiwordnet(SAMPLE).expect("parse");
        let gap = wn.synsets.iter().find(|s| s.id == "s-gap").expect("gap");
        assert_eq!(gap.relations.len(), 1);
        assert_eq!(gap.relations[0].rel_type, SynsetRelationType::Hypernym);
        assert_eq!(gap.relations[0].target, "s-fish-n");
        // An unmapped name is preserved, never dropped.
        assert_eq!(
            parse_mwn_relation("NEAR-SYNONYM"),
            SynsetRelationType::Other("NEAR-SYNONYM".to_string())
        );
    }

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn the_read_is_deterministic_so_the_emitted_archive_is_byte_identical() {
        // Entry order must be a function of the content, not of hash-map
        // iteration order — the `.prx` pipeline is content-addressed.
        let a = read_multiwordnet(SAMPLE).expect("parse");
        let b = read_multiwordnet(SAMPLE).expect("parse");
        let forms = |wn: &WordNet| -> Vec<String> {
            wn.entries
                .iter()
                .map(|e| format!("{}/{}", e.lemma.written_form, e.lemma.pos.to_tag()))
                .collect()
        };
        assert_eq!(forms(&a), forms(&b));
        assert_eq!(forms(&a), vec!["דג/n", "דג/v", "דגה/n"]);
    }

    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn a_document_that_is_not_multiwordnet_is_refused() {
        let lmf = r#"<LexicalResource><Lexicon id="x"/></LexicalResource>"#;
        assert!(read_multiwordnet(lmf).is_err());
    }
}
