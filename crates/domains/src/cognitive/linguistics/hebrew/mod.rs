//! Hebrew — pr4xis's second natural language, as a [`Lexicon`] value.
//!
//! Built from the University of Haifa Hebrew WordNet (Ordan & Wintner 2007)
//! as distributed by the Open Multilingual Wordnet (`omw-he`, WN-LMF) —
//! registered as the `hebrew_wordnet` source. The lexicon is built **aligned
//! to an English [`Lexicon`]** — the reliable path for *satellite* wordnets
//! like `omw-he`, which carry lemmas + definitions + a CILI `ili` per synset
//! but **zero taxonomy relations** (in the OMW design the relational backbone
//! lives in the English WordNet; satellites inherit it through the shared
//! interlingual index — the archive's own `<Requires id="omw-en"/>` says so).
//!
//! Here the Hebrew taxonomy is built by **ILI-pullback**: a Hebrew concept's
//! parents are the *nearest* Hebrew concepts whose `ili` matches an English
//! ancestor of the English synset that shares the Hebrew concept's `ili`.
//! Every Hebrew is-a edge is therefore backed by a real English (Princeton)
//! hypernym edge plus two verified `ili` links — the machine verification
//! that keeps the Hebrew taxonomy zero-fabrication: an edge is asserted only
//! when English asserts it and both endpoints cross-reference cleanly. A
//! Hebrew synset whose `ili` does not resolve in English simply contributes
//! no taxonomy (it stays available for definition/lookup) rather than
//! guessing.
//!
//! The pullback runs at EMIT time (`pr4xis compile`): its output is the
//! Hebrew `TaxonomyStore`, shipped in the Hebrew store bundle. The runtime
//! never re-derives it — [`hebrew_load_owned`]'s fastest tier assembles the
//! materialized CSR, exactly what
//! [`LexicalReasoner`](crate::cognitive::linguistics::reasoner::LexicalReasoner)
//! demands (the ascent lives inside the store, never a query-time re-fold).
//!
//! Literature: Ordan & Wintner (2007) "Hebrew WordNet: a test case of
//! aligning lexical databases across languages", *International Journal of
//! Translation* 19(1):39–58 — the source lexicon and its PWN alignment.

#[allow(unused_imports)]
use alloc::{format, string::String, string::ToString, vec, vec::Vec};

use hashbrown::{HashMap, HashSet};

use crate::cognitive::linguistics::english::{Concept, ConceptId, Lexicon, WordnetRelations};
use crate::cognitive::linguistics::language::{
    GrammarProfile, LanguageIdentity, PolarQuestionForm, SentenceInitialQuestion,
};
use crate::cognitive::linguistics::lexicon::pos::LexicalEntry;
use crate::social::software::markup::xml::lmf::ontology as lmf;

/// The registry NAME of Hebrew's lexicon source — the `[sources.*]` key in
/// `praxis.toml` whose store bundle, archive and pins are Hebrew's. The
/// sibling of [`ENGLISH_WORDNET_SOURCE`](crate::cognitive::linguistics::english::ENGLISH_WORDNET_SOURCE):
/// every Hebrew loader (and the emit dispatch) reaches for it by this one
/// constant, never "the Language-kind source".
pub const HEBREW_WORDNET_SOURCE: &str = "hebrew_wordnet";

/// The registry NAME of the Hebrew closed-class (function-word) source — the
/// `ClosedClassLexicon` sibling of `english_function_words`.
pub const HEBREW_FUNCTION_WORDS_SOURCE: &str = "hebrew_function_words";

/// The registry NAME of the Hebrew GLOSS-ANCHORED extension — the Hebrew
/// entries of the English Wiktionary, in the MultiWordNet interchange syntax.
///
/// `omw-he` is a small, precise satellite: 5,448 synsets, every one CILI-aligned
/// — but it covers a fraction of Modern Hebrew, and the gaps are not exotic
/// (`כלב` "dog" and `יונק` "mammal" are both absent). The Wiktionary extraction
/// is an order of magnitude larger and carries NO interlingual index at all;
/// what it carries is an English gloss per sense, from which the index is
/// recovered at emit time (see
/// [`gloss_anchor`](crate::cognitive::linguistics::gloss_anchor)) and the two
/// lexicons are folded into one on that index.
pub const HEBREW_WIKTIONARY_SOURCE: &str = "hebrew_wiktionary";

/// Hebrew's [`LanguageIdentity`] — the values the shared
/// `impl Language for Lexicon` reads. `lemmatizer: None` is honest, not a
/// stub: the dual-route lemmatizer's analysis (AGID irregulars + English rule
/// inversion) is an ENGLISH route; Hebrew inflection is answered by its own
/// [`MorphologicalRule`](crate::cognitive::linguistics::morphology::MorphologicalRule)s
/// ([`hebrew_rules`](crate::cognitive::linguistics::morphology::hebrew::hebrew_rules))
/// through the warm suffix-stripping path instead.
pub fn hebrew_identity() -> LanguageIdentity {
    LanguageIdentity {
        name: "Hebrew",
        code: "he",
        lemmatizer: None,
        grammar: hebrew_grammar(),
    }
}

/// Modern Hebrew's [`GrammarProfile`] — the per-language grammar and NLG
/// choices the shared `impl Language for Lexicon` reads. Every value differs
/// from English's, and each is the datum for one `Language` hook:
///
/// - **Postnominal adjective** (`N\N`): "כלב גדול" is *dog big*. Glinert
///   (1989), *The Grammar of Modern Hebrew*, Cambridge University Press,
///   §3.1; Coffin & Bolozky (2005), *A Reference Grammar of Modern Hebrew*,
///   Cambridge University Press.
/// - **Sentence-initial question words**: the polar particle האם over two
///   bare nouns, and the definitional מה/מי over one (Glinert §14.1). Both
///   let a VERBLESS clause reduce to a question, which is what routes the
///   chat to the answer layer rather than the explore fallback.
/// - **Covert copula**: Modern Hebrew's present-tense copular clause is
///   verbless; the pronominal copulas הוא/היא/הם/הן ("כלב הוא יונק") and the
///   demonstrative copulas זה/זאת/זו/זהו/זוהי ("מה זה כלב") optionally spell
///   it out (Glinert §5.1). The tokenizer drops one only between two nouns,
///   so the pronoun-as-subject reading ("הוא רץ") survives.
/// - **Verbless copular clause**: two juxtaposed nominals are a COMPLETE
///   present-tense clause ("כלב יונק" = "a dog is a mammal"), not only a
///   compound — so a predicate-less Hebrew token stream must not be read as
///   necessarily a noun phrase (Stassen 1997 ch. 3; Glinert §5.1).
/// - **No indefinite article**: Hebrew marks definiteness with the proclitic
///   ה־ and leaves the indefinite unmarked (Glinert §4.1) — `None`, so the
///   realiser emits the bare noun rather than inventing a determiner.
/// - **Polar questions by particle**, not by fronting: the clause keeps its
///   declarative order behind האם.
///
/// The copula is the unmarked 3rd-person-singular-masculine הוא. Hebrew's
/// copula really agrees with its subject in gender and number (היא/הם/הן),
/// which needs a `Gender` feature `LexicalEntry` does not carry — a
/// deliberately deferred gap, named here rather than papered over.
pub fn hebrew_grammar() -> GrammarProfile {
    GrammarProfile {
        adjective_type: crate::cognitive::linguistics::lambek::types::svo::adjective_postnominal,
        sentence_initial_question_words: &[
            ("האם", SentenceInitialQuestion::Polar),
            ("מה", SentenceInitialQuestion::Definitional),
            ("מי", SentenceInitialQuestion::Definitional),
        ],
        covert_copulas: &["הוא", "היא", "הם", "הן", "זה", "זאת", "זו", "זהו", "זוהי"],
        verbless_copular_clause: true,
        copula: "הוא",
        negator: "לא",
        affirmation_marker: "כן.",
        denial_marker: "לא,",
        // Hebrew has no indefinite article.
        indefinite_article: None,
        polar_question: PolarQuestionForm::InitialParticle("האם"),
    }
}

/// Strip Hebrew niqqud / cantillation marks (the combining points in
/// U+0591–U+05C7) so a vocalized OMW lemma (`כֶּלֶב`) is also indexed under its
/// bare consonantal form (`כלב`) — the form users actually type. Base letters
/// (U+05D0–U+05EA) and final forms lie outside the range and are preserved.
pub fn strip_niqqud(s: &str) -> String {
    s.chars()
        .filter(|&c| !('\u{0591}'..='\u{05C7}').contains(&c))
        .collect()
}

/// Build the Hebrew function-word lexicon — the closed-class stratum, the
/// disjoint complement of the open-class `hebrew_wordnet` (the same
/// closed/open split `build_english_function_words` realizes for English,
/// Quirk et al. 1985 §2.34's closed-class notion applied to Modern Hebrew per
/// Glinert 1989 / Coffin & Bolozky 2005).
///
/// Materializes the committed `hebrew.prx` through the SAME generalized
/// feature-light RAW-bytes `.prx` gate (`raw_source_prx`) English's builder
/// uses: the git-tracked `hebrew.xml` is the source-of-truth but ships in NO
/// published crate (the publish allowlist is `data/**/*.prx` only); only this
/// committed `.prx` is embedded, loaded fail-closed against its `praxis.lock`
/// `[compact_archive_signatures]` pin, then parsed by the one WN-LMF reader
/// and projected by the one closed-class projector
/// (`function_words_from_lmf`).
pub fn build_hebrew_function_words() -> HashMap<String, Vec<LexicalEntry>> {
    const PRX: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/data/function-words/hebrew.prx"
    ));
    let xml = crate::applied::data_provisioning::raw_source_prx::raw_source_text_embedded(
        HEBREW_FUNCTION_WORDS_SOURCE,
        "2026",
        PRX,
    );
    let wn = crate::social::software::markup::xml::lmf::reader::read_wordnet(&xml).expect(
        "hebrew_function_words committed .prx bytes failed to parse — build-time invariant violated",
    );
    crate::cognitive::linguistics::language::function_words_from_lmf(&wn)
}

/// Build HEBREW from a WN-LMF WordNet instance **aligned to `english`** — the
/// Hebrew analogue of
/// [`english_from_wordnet`](crate::cognitive::linguistics::english::english_from_wordnet),
/// with the aligned fold in place of the pure one (see the module doc for the
/// ILI-pullback argument). Names Hebrew's identity and its four builders:
/// [`build_hebrew_function_words`], an EMPTY verb-transitivity index (omw-he
/// carries no subcategorization frames — the empty index degrades honestly:
/// `lmf_pos_to_lexical_entries` returns both transitivities when the frame
/// list is empty),
/// [`hebrew_writing_system`](crate::cognitive::linguistics::orthography::hebrew_writing_system),
/// and [`hebrew_rules`](crate::cognitive::linguistics::morphology::hebrew::hebrew_rules).
///
/// omw-he carries no mereonymy or antonymy of its own either; those stores
/// stay empty rather than fabricate edges (reliability), so the whole
/// sense-level key space is empty (`sense_count` 0).
pub fn hebrew_from_wordnet_aligned(wn: &lmf::WordNet, english: &Lexicon) -> Lexicon {
    // Phase 0: synset → lemmas reverse index. RELIABILITY FILTER: the W&O HWN
    // marks a Hebrew entry with a leading '!' when it does NOT perfectly match
    // the English synset (per the omw-he README); those imperfect matches are
    // dropped so the lexicon contains only Hebrew words that exactly fit
    // their concept — no near-miss senses.
    let mut synset_lemmas: HashMap<String, Vec<String>> = HashMap::new();
    for entry in &wn.entries {
        if entry.lemma.written_form.starts_with('!') {
            continue;
        }
        for sense in &entry.senses {
            synset_lemmas
                .entry(sense.synset.clone())
                .or_default()
                .push(entry.lemma.written_form.clone());
        }
    }

    // Phase 1: concepts + the DUAL (vocalized + bare) word index — the stored
    // lemma keeps its niqqud (the citation form), and the niqqud-stripped
    // surface indexes to the same concept (see `strip_niqqud`).
    let mut concepts = Vec::with_capacity(wn.synsets.len());
    let mut word_index: HashMap<String, Vec<ConceptId>> = HashMap::new();
    let mut synset_to_concept: HashMap<String, ConceptId> = HashMap::new();
    for (idx, synset) in wn.synsets.iter().enumerate() {
        let concept_id = ConceptId::new(idx as u64);
        synset_to_concept.insert(synset.id.clone(), concept_id);
        // A synset left lemma-less (all its entries were '!'-flagged, or none
        // pointed at it) is real information, not a failure — it stays
        // reachable by synset id for definitions, and anchors no taxonomy.
        let lemmas = synset_lemmas.remove(&synset.id).unwrap_or_default();
        for lemma in &lemmas {
            word_index
                .entry(lemma.clone())
                .or_default()
                .push(concept_id);
            let bare = strip_niqqud(lemma);
            if bare != *lemma && !bare.is_empty() {
                let entry = word_index.entry(bare).or_default();
                if !entry.contains(&concept_id) {
                    entry.push(concept_id);
                }
            }
        }
        concepts.push(Concept {
            id: concept_id,
            original_id: synset.id.clone(),
            pos: synset.pos,
            lemmas,
            definitions: synset.definitions.clone(),
            examples: synset.examples.clone(),
            ili: synset.ili.clone(),
        });
    }

    // Phase 2: the ILI-pullback — the Hebrew taxonomy, pulled from English.
    //
    // English `ili` → English ConceptId (the gold relational backbone).
    let mut en_by_ili: HashMap<&str, ConceptId> = HashMap::new();
    for c in english.concepts() {
        if let Some(ili) = c.ili() {
            en_by_ili.entry(ili).or_insert(c.id());
        }
    }
    // Hebrew `ili` → Hebrew ConceptId(s). Only concepts that actually carry a
    // (perfectly-matched) Hebrew lemma anchor the taxonomy — so a Hebrew is-a
    // edge always connects two real, displayable Hebrew words, never a
    // lemma-less placeholder synset.
    let mut he_by_ili: HashMap<String, Vec<ConceptId>> = HashMap::new();
    for c in &concepts {
        if c.lemmas.is_empty() {
            continue;
        }
        if let Some(ili) = c.ili.as_deref() {
            he_by_ili.entry(ili.to_string()).or_default().push(c.id);
        }
    }

    let mut taxonomy_parents: HashMap<ConceptId, Vec<ConceptId>> = HashMap::new();
    let mut taxonomy_children: HashMap<ConceptId, Vec<ConceptId>> = HashMap::new();
    for h in &concepts {
        // Anchor the Hebrew concept to its English twin via `ili`; if the
        // `ili` does not resolve in English, no taxonomy is asserted.
        let Some(hx) = h.ili.as_deref() else { continue };
        let Some(&eid) = en_by_ili.get(hx) else {
            continue;
        };
        // Climb the English hypernym graph to the NEAREST English ancestors
        // that have a Hebrew counterpart, and link `h` to those. Stopping at
        // the first anchored ancestor on each branch keeps only direct Hebrew
        // parents — `is_a`'s BFS supplies the transitive closure — while
        // *skipping past* English ancestors absent from Hebrew preserves
        // connectivity (omw-he covers ~5K of English's ~120K synsets).
        let mut visited: HashSet<ConceptId> = HashSet::new();
        let mut frontier: Vec<ConceptId> = english.parents(eid).to_vec();
        while let Some(aid) = frontier.pop() {
            if !visited.insert(aid) {
                continue;
            }
            let Some(ac) = english.concept(aid) else {
                continue;
            };
            let mut anchored = false;
            if let Some(ay) = ac.ili()
                && let Some(he_parents) = he_by_ili.get(ay)
            {
                for &hp in he_parents {
                    if hp == h.id {
                        continue;
                    }
                    anchored = true;
                    let ps = taxonomy_parents.entry(h.id).or_default();
                    if !ps.contains(&hp) {
                        ps.push(hp);
                    }
                    let cs = taxonomy_children.entry(hp).or_default();
                    if !cs.contains(&h.id) {
                        cs.push(h.id);
                    }
                }
            }
            if !anchored {
                frontier.extend(english.parents(aid).iter().copied());
            }
        }
    }

    // Phase 3: assemble. omw-he carries no opposition / mereology / relation
    // web / senses of its own — empty, never fabricated — and the four
    // language builders are Hebrew's.
    Lexicon::new(
        hebrew_identity(),
        concepts,
        word_index,
        taxonomy_children,
        taxonomy_parents,
        HashMap::new(), // opposition: no sense-level antonymy in omw-he
        HashMap::new(), // mereology: no part-whole edges in omw-he
        WordnetRelations::default(),
        0,              // sense_count: no senses assigned (see above)
        HashMap::new(), // sense_concept: empty over the empty sense space
        synset_to_concept,
        build_hebrew_function_words(),
        HashMap::new(), // verb_transitivity: omw-he has no subcat frames
        crate::cognitive::linguistics::orthography::hebrew_writing_system(),
        crate::cognitive::linguistics::morphology::hebrew::hebrew_rules(),
    )
}

/// The workspace root, from this crate's manifest directory — the anchor every
/// committed-source path is resolved against.
#[cfg(feature = "std")]
fn workspace_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Fold Hebrew's gloss-anchored extension into `base`, against `english`.
///
/// **The single point at which the extension enters Hebrew.** The loader has
/// three tiers and the emitter is a fourth entry point; if any of them applied
/// the extension differently, `hebrew_loaded()` would answer differently
/// depending on which artifacts happened to be on disk — the one bug this
/// arrangement exists to make impossible. The store-bundle tier is the
/// exception that proves it: it needs no call here precisely because this call
/// already ran, at emit, and its result is what the bundle holds.
///
/// Reads [`HEBREW_WIKTIONARY_SOURCE`], parses the MultiWordNet syntax, recovers
/// each synset's `ili` from its English gloss, and folds the result into `base`
/// on that index. Returns `base` unchanged, and says so, when the source is not
/// registered or not on disk — a checkout without it still builds a correct, if
/// smaller, Hebrew rather than failing.
#[cfg(feature = "std")]
pub fn hebrew_wordnet_extended(base: &lmf::WordNet, english: &Lexicon) -> lmf::WordNet {
    use crate::applied::data_provisioning::registry::by_name;
    use crate::cognitive::linguistics::gloss_anchor::anchor_by_gloss;
    use crate::social::software::markup::xml::lmf::multiwordnet::read_multiwordnet;

    let Some(entry) = by_name(HEBREW_WIKTIONARY_SOURCE) else {
        return base.clone();
    };
    let Ok(xml) = std::fs::read_to_string(workspace_root().join(entry.local_path())) else {
        return base.clone();
    };
    // A committed source that IS present and does NOT parse is a broken tree,
    // not a missing optional input — the two must not degrade the same way.
    let mut extension = read_multiwordnet(&xml).unwrap_or_else(|e| {
        panic!("hebrew_wordnet_extended(): {HEBREW_WIKTIONARY_SOURCE} is on disk but failed to parse: {e}")
    });
    anchor_by_gloss(&mut extension, english);
    base.extended_by(&extension, "wikt-")
}

/// The canonical full Hebrew lexicon, loaded per call — the Hebrew analogue
/// of [`english_load_owned`](crate::cognitive::linguistics::english::english_load_owned).
///
/// Three tiers, fastest first: (1) the content-addressed STORE BUNDLE — the
/// ten BUILT store buffers behind the fail-closed `[store_bundle_signatures]`
/// gate, assembled with NO WordNet decode and NO pullback (the taxonomy was
/// materialized at emit); (2) the content-addressed compact `.prx` archive —
/// gunzip + content gate + succinct decode + [`hebrew_wordnet_extended`] +
/// [`hebrew_from_wordnet_aligned`] against
/// [`english_loaded`](crate::cognitive::linguistics::english::english_loaded);
/// (3) the committed WN-LMF XML parse + the same extension and fold. The fold
/// tiers MUST remain: they are the path that emits tier (1) in the first place
/// (`pr4xis compile`).
///
/// Tiers 2 and 3 apply the gloss-anchored extension explicitly because their
/// artifact — the compact archive — is per-SOURCE, and so holds `omw-he`
/// alone. Tier 1's bundle already carries the merged lexicon, the extension
/// having been folded in at emit. All three therefore agree, which is the
/// property that matters: WHICH tier served a load must never be observable.
#[cfg(feature = "std")]
pub fn hebrew_load_owned() -> Lexicon {
    use crate::applied::data_provisioning::registry::language_source;
    use crate::social::software::markup::xml::lmf::reader::read_wordnet;

    let workspace_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    // THE canonical Hebrew, selected BY NAME (the `language_source` kind check
    // still fails LOUD on a rename/reclassification) — never "the first
    // Language-kind source", which is exactly the order-dependency the
    // de-singularization removed.
    let entry = language_source(HEBREW_WORDNET_SOURCE).unwrap_or_else(|| {
        panic!(
            "hebrew_load_owned(): no Language-kind source named `{HEBREW_WORDNET_SOURCE}` \
             is registered"
        )
    });

    // FASTEST tier: the STORE BUNDLE — the ten BUILT store buffers with the
    // pullback taxonomy already materialized, admitted through the
    // fail-closed `[store_bundle_signatures]` gate. Needs no English at all.
    #[cfg(all(feature = "prx", target_endian = "little"))]
    {
        use crate::applied::data_provisioning::registry::lock_store_bundle_signature;
        use crate::social::software::markup::xml::lmf::prx;
        let bundle_path = prx::english_store_bundle_cache_dir(&workspace_root)
            .join(format!("{}-{}.stores.gz", entry.name, entry.version));
        if let Ok(bundle_gz) = std::fs::read(&bundle_path)
            && let Some(pin) = lock_store_bundle_signature(&entry.name, &entry.version)
        {
            let key = format!("{}@{}", entry.name, entry.version);
            match prx::load_store_bundle_gz_gated(&bundle_gz, pin, &key, hebrew_identity()) {
                Ok(he) => return he,
                // Pinned but failed the content gate — the committed pin and
                // emitted bytes disagree. Fail LOUD, exactly as English does.
                Err(e) => panic!(
                    "hebrew_load_owned(): store bundle {} is pinned but failed the \
                     content gate: {e} — re-run `pr4xis compile --lock` after a \
                     deliberate toolchain/codec change",
                    bundle_path.display()
                ),
            }
        }
    }

    // Fast path: the content-addressed COMPACT archive — the succinct WordNet
    // decode, then the aligned fold against the loaded English.
    #[cfg(feature = "prx")]
    {
        use crate::applied::data_provisioning::registry::lock_compact_archive_signature;
        use crate::cognitive::linguistics::english::english_loaded;
        use crate::social::software::markup::xml::lmf::prx;
        let cprx_path = prx::english_compact_prx_cache_dir(&workspace_root)
            .join(format!("{}-{}.cprx.gz", entry.name, entry.version));
        if let Ok(cprx_gz) = std::fs::read(&cprx_path)
            && let Some(pin) = lock_compact_archive_signature(&entry.name, &entry.version)
        {
            let key = format!("{}@{}", entry.name, entry.version);
            match prx::load_compact_wordnet_gz_gated(&cprx_gz, pin, &key) {
                Ok(wn) => {
                    let english = english_loaded();
                    return hebrew_from_wordnet_aligned(
                        &hebrew_wordnet_extended(&wn, english),
                        english,
                    );
                }
                Err(e) => panic!(
                    "hebrew_load_owned(): compact archive {} is pinned but failed the \
                     content gate: {e}",
                    cprx_path.display()
                ),
            }
        }
    }

    // Fallback: parse the committed WN-LMF XML (2.75 MB — a fresh checkout
    // with no compiled archive pays a small parse) and fold against English.
    let src_path = workspace_root.join(entry.local_path());
    let xml = std::fs::read_to_string(&src_path).expect(
        "hebrew_load_owned(): omw-he.xml not on disk — it is a committed source; \
         restore it from git",
    );
    let wn = read_wordnet(&xml).expect("hebrew_load_owned(): parse omw-he WN-LMF");
    let english = crate::cognitive::linguistics::english::english_loaded();
    hebrew_from_wordnet_aligned(&hebrew_wordnet_extended(&wn, english), english)
}

/// [`hebrew_load_owned`] behind a process-wide `OnceLock`, for callers that
/// want a shared `&'static` — the sibling of
/// [`english_loaded`](crate::cognitive::linguistics::english::english_loaded).
#[cfg(feature = "std")]
pub fn hebrew_loaded() -> &'static Lexicon {
    use std::sync::OnceLock;
    static INSTANCE: OnceLock<Lexicon> = OnceLock::new();
    INSTANCE.get_or_init(hebrew_load_owned)
}

#[cfg(test)]
mod tests;
