#[allow(unused_imports)]
use alloc::{boxed::Box, format, string::String, string::ToString, vec, vec::Vec};

use hashbrown::HashMap;

use super::lexicon::pos::*;
use super::morphology::MorphologicalRule;
use super::orthography::WritingSystem;
use crate::cognitive::linguistics::lambek::pregroup::{self, PregroupType};
use crate::cognitive::linguistics::lambek::types::{LambekType, svo};
use crate::formal::math::quantity::value::Quantity;
use crate::social::software::markup::xml::lmf::ontology as lmf;

// The Language trait — the SINGLE interface for all lexical access.
//
// Grounded in:
// - LMF (ISO 24613): Language → Lexicon → LexicalEntry → Form + Sense
// - OntoLex-Lemon (W3C 2016): lexicon-ontology bridge
// - Pustejovsky, The Generative Lexicon (1991): structured lexical entries
//
// The tokenizer calls language.lexical_lookup(word) — it doesn't know
// which language it's processing. English, Hebrew, whatever implements it.
// No static word lists. No hardcoded files. The language IS the ontology.

/// A natural language — the complete ontological binding of all linguistic layers.
pub trait Language {
    /// Human-readable name of this language.
    fn name(&self) -> &str;

    /// ISO 639-1 code (e.g., "en", "he", "ar").
    fn code(&self) -> &str;

    /// The writing system this language uses.
    ///
    /// Returned BY VALUE, not by borrow: an implementor may hold its writing system
    /// as a zero-copy `rkyv` archive (English does — see
    /// [`writing_system_store`](super::english::writing_system_store)), whose
    /// archived form is a structurally distinct type, so a `&WritingSystem` cannot
    /// borrow into it without materializing an owned copy anyway. This is a COLD
    /// reader (no tokenizer/runtime caller), so deserialize-on-call is free.
    fn writing_system(&self) -> WritingSystem;

    /// Morphological rules for word formation.
    ///
    /// Returned BY VALUE, not by borrow, for the same reason as
    /// [`writing_system`](Self::writing_system): an implementor may hold the rules
    /// as a zero-copy `rkyv` archive (English does — see
    /// [`morphology_store`](super::english::morphology_store)). The warm stemming
    /// path reads the archive directly; this cold reader materializes the rules.
    fn morphological_rules(&self) -> Vec<MorphologicalRule>;

    /// Look up a word in the language's lexicon.
    /// Returns the lexical entry with full POS and features.
    /// This is the ONLY way to look up words — no static lists, no hardcoding.
    /// Function words and content words both come through here.
    fn lexical_lookup(&self, word: &str) -> Option<LexicalEntry>;

    /// Look up all entries for a word (handles homographs).
    fn lexical_lookup_all(&self, word: &str) -> Vec<LexicalEntry>;

    /// Get the pregroup type(s) for a word.
    /// The pregroup type determines how the word composes grammatically.
    /// Returns all possible types (verbs may be both transitive and intransitive).
    fn pregroup_types(&self, word: &str) -> Vec<PregroupType>;

    /// Get all known words (for spelling correction candidate generation).
    fn known_words(&self) -> Vec<&str>;

    /// Number of concepts (meanings) in this language's lexicon.
    fn concept_count(&self) -> Quantity;

    /// Number of unique words.
    fn word_count(&self) -> Quantity;

    /// Is `word` (as spelled, INCLUDING any trailing period) a form the
    /// lexicon actually holds? The tokenizer's `flush_word`
    /// (`lambek::tokenize`) consults this to decide whether a trailing
    /// period is ordinary sentence punctuation to strip, or part of an
    /// abbreviation's DEFINING spelling (`"O.K."`, `"Ph.D."` — WordNet
    /// lemmas that are themselves period-bearing) that must survive to reach
    /// lexicon lookup. Default `false`: an implementor with no such
    /// distinction (or no case-folded index) keeps the tokenizer's
    /// unconditional strip-trailing-punctuation behavior.
    fn is_known_surface(&self, _word: &str) -> bool {
        false
    }

    /// The largest whitespace-separated word count among any multi-word
    /// surface THIS language's own lexicon recognizes via
    /// [`is_known_surface`](Self::is_known_surface) — e.g. a WordNet
    /// multi-word lemma like "old age" (2) or "give someone a piece of
    /// one's mind" (6). The bound `tokenize::multiword_surface_spans`
    /// searches up to when deciding whether a span is an already-known
    /// surface (so `correct_unknown_word_surfaces`'s per-word noisy-channel
    /// correction never mangles one word of it) — mirrors
    /// [`LexicalReasoner::max_surface_words`](crate::cognitive::linguistics::reasoner::LexicalReasoner::max_surface_words)'s
    /// identical rationale for a COMPOSED reasoner's REGISTERED domain
    /// surfaces; this is the language-lexicon-only half of the same bound.
    ///
    /// Default `1` (no multi-word surface known — a degenerate, single-word
    /// window), matching [`is_known_surface`](Self::is_known_surface)'s own
    /// default-`false`: an implementor with no multi-word lexicon entries
    /// need not override this. `English` overrides it with the REAL maximum
    /// measured over its own loaded `word_index` at construction (never a
    /// hand-picked constant, and never recomputed per query — see
    /// `English`'s own `max_multiword_surface_words` field doc).
    fn max_known_surface_words(&self) -> usize {
        1
    }

    // ---------------------------------------------------------------------
    // Per-language grammar and NLG choices.
    //
    // Each is a DEFAULT method, so the parser and the realiser stay
    // language-agnostic and a new language overrides only what differs.
    // Further hooks (clitic `segment`, agreement, …) land here with their
    // consumers as the grammar layer grows.
    //
    // The defaults are the DEGENERATE values — the unmarked category, the
    // absent marker — never one language's. A language that has the thing
    // supplies it through its own [`GrammarProfile`]; a language that does
    // not (Hebrew has no indefinite article) keeps the default and the
    // consumer degrades honestly rather than emitting another language's
    // morpheme.
    // ---------------------------------------------------------------------

    /// The category an ATTRIBUTIVE adjective takes. Default `N/N`
    /// (prenominal — the adjective takes its noun on the right); a language
    /// whose attributive adjective FOLLOWS its noun overrides with
    /// [`svo::adjective_postnominal`] (`N\N`). Dryer (2013), *WALS* ch. 87
    /// "Order of Adjective and Noun" — the two orders are the two majority
    /// coordinates, so this is a per-language selection, not an exception.
    fn adjective_type(&self) -> LambekType {
        svo::adjective()
    }

    /// The category a SENTENCE-INITIAL question word projects, when this
    /// language marks interrogation with one. Default `None` — no such word;
    /// the tokenizer then falls through to its generic copula-fronting
    /// branch, so a language without the construction is unaffected.
    ///
    /// Hebrew supplies the polar particle האם (`(S[q]/N)/N`,
    /// [`svo::polar_question_particle`]) and the definitional מה/מי
    /// (`S[wq]/N`, [`svo::definitional_wh`]).
    fn sentence_initial_question_type(&self, _word: &str) -> Option<LambekType> {
        None
    }

    /// Is `word` a spelled-out form of this language's COVERT present-tense
    /// copula — a pronominal/demonstrative element standing where a copular
    /// verb would in a language whose present-tense copular clause is
    /// verbless? Default `false`: a language with an overt copular verb has
    /// no such element, and the tokenizer's normalization is then a no-op.
    ///
    /// Hebrew's are the pronominal copulas הוא/היא/הם/הן ("כלב הוא יונק")
    /// and the demonstrative copulas זה/זאת/זו/זהו/זוהי ("מה זה כלב") —
    /// Glinert (1989), *The Grammar of Modern Hebrew*, §5.1 (the verbless
    /// present-tense copular clause and its optional pronominal copula).
    fn is_covert_copula(&self, _word: &str) -> bool {
        false
    }

    /// Does this language form its present-tense copular clause WITHOUT a
    /// verb — is "כלב יונק" ("a dog \[is\] a mammal") a complete clause rather
    /// than only a nominal compound? Default `false`.
    ///
    /// Distinct from [`is_covert_copula`](Self::is_covert_copula), which asks
    /// whether a PARTICULAR WORD spells such a copula out: a language can
    /// have the verbless clause with no optional spell-out at all (Russian's
    /// present tense), so the two are separate declarations rather than one
    /// derived from the other. Stassen (1997), *Intransitive Predication*,
    /// Oxford University Press, ch. 3 — zero-copula (juxtaposition) is one of
    /// the cross-linguistically standard nominal-predication strategies;
    /// Glinert (1989), *The Grammar of Modern Hebrew*, §5.1, for Hebrew.
    ///
    /// Read by the consumers that would otherwise treat a PREDICATE-LESS
    /// token stream as necessarily a noun phrase.
    fn has_verbless_copular_clause(&self) -> bool {
        false
    }

    /// The surface of this language's present-tense copula, for GENERATION
    /// ("is", "הוא"). Default `""` — the honest empty value for a language
    /// this trait has no copula surface for; the realiser then composes the
    /// bare juxtaposition rather than another language's morpheme.
    ///
    /// One invariant surface, not an agreement paradigm: person/number/gender
    /// agreement needs features the lexicon does not carry yet (there is no
    /// `Gender` on `LexicalEntry`), so a language whose copula inflects gets
    /// its unmarked (3rd-person-singular-masculine) form here. Tracked as a
    /// deliberate gap, not hidden.
    fn copula(&self) -> &str {
        ""
    }

    /// The surface of this language's clausal NEGATOR ("not", "לא").
    /// Default `""` — see [`copula`](Self::copula).
    fn negator(&self) -> &str {
        ""
    }

    /// The surface that AFFIRMS before a positive answer ("Yes.", "כן.").
    /// Default `""` — see [`copula`](Self::copula).
    fn affirmation_marker(&self) -> &str {
        ""
    }

    /// The surface that DENIES before a negative answer ("No,", "לא,").
    /// Default `""` — see [`copula`](Self::copula).
    fn denial_marker(&self) -> &str {
        ""
    }

    /// The INDEFINITE ARTICLE `word` takes, INCLUDING its trailing space, or
    /// `""` when this language has none (Hebrew) or the word takes none.
    /// Default `""`: the article is a language-particular morpheme, and the
    /// article-less realization is the honest degradation.
    fn indefinite_article(&self, _word: &str) -> &'static str {
        ""
    }

    /// Does an initial CAPITAL mark a word as a proper name in this
    /// language's writing system — the propriety cue the realiser uses to
    /// suppress a determiner ("Fido", not "*a Fido")?
    ///
    /// DERIVED, not declared: capitalization can only carry the contrast in
    /// a BICAMERAL script — one whose loaded character inventory has an
    /// uppercase letter at all. Hebrew's script is unicameral (Aleph–Tav,
    /// no case), so the cue is unavailable there and this correctly reports
    /// `false` without Hebrew having to say so. Daniels & Bright (1996),
    /// *The World's Writing Systems* — the bicameral/unicameral distinction.
    fn capitalization_marks_propriety(&self) -> bool {
        script_is_bicameral(&self.writing_system())
    }

    /// Realize a POLAR (yes/no) copular question over two already-realized
    /// nominal surfaces. Default: COPULA FRONTING — the copula raised to
    /// clause-initial position (Huddleston & Pullum 2002, *The Cambridge
    /// Grammar of the English Language*, Ch. 11: subject-auxiliary
    /// inversion), the construction [`svo::question_copula`] types.
    ///
    /// A language that marks the polar question with a sentence-initial
    /// PARTICLE over a verbless clause overrides ("האם כלב הוא יונק?" —
    /// [`svo::polar_question_particle`]).
    fn realize_copula_question(&self, subject: &str, complement: &str) -> String {
        format!("{} {subject} {complement}?", self.copula())
    }

    /// Every CILI interlingual index `word` expresses in this language,
    /// deduplicated — the LEFT half of [`translate`]. Default empty: a
    /// language whose lexicon carries no interlingual index reports none
    /// rather than inventing an alignment.
    fn ili_of(&self, _word: &str) -> Vec<String> {
        Vec::new()
    }

    /// Every word in this language expressing the CILI interlingual index
    /// `ili`, deduplicated — the RIGHT half of [`translate`]. Default empty,
    /// for the same reason as [`ili_of`](Self::ili_of).
    fn words_for_ili(&self, _ili: &str) -> Vec<String> {
        Vec::new()
    }
}

/// Does `writing`'s loaded character inventory contain an UPPERCASE letter —
/// is the script BICAMERAL (Latin, Greek, Cyrillic) rather than unicameral
/// (Hebrew, Arabic, Devanagari)? Daniels & Bright (1996), *The World's
/// Writing Systems*, Oxford University Press — the case distinction is a
/// property of the script, not of the language written in it.
///
/// The one derivation behind
/// [`Language::capitalization_marks_propriety`]: an initial capital can
/// only signal a proper name where the script HAS an initial capital to
/// spend.
pub fn script_is_bicameral(writing: &WritingSystem) -> bool {
    use crate::cognitive::linguistics::symbols::character::UnicodeCategory;
    writing
        .script
        .characters
        .iter()
        .any(|c| c.category == UnicodeCategory::UppercaseLetter)
}

/// Translate `word` from one language to another through the shared
/// Collaborative InterLingual Index — `word` → its ILI ids in `from` → the
/// words expressing those same ILIs in `to`. Works in both directions.
///
/// This is the OntoLex-Lemon payoff made operational: ONE ontology (the
/// concepts, keyed by `ili`), MANY lexicons (the per-language surfaces). No
/// bilingual dictionary is consulted and none exists in the tree — every
/// pair falls out of the two lexicons' own alignment to the same
/// interlingual index (Bond & Foster 2013, "Linking and Extending an Open
/// Multilingual Wordnet", ACL 2013, pp. 1352–1362 — the OMW design this
/// realizes; Vossen 1998, *EuroWordNet*, Kluwer — the ILI as the
/// cross-lingual pivot).
///
/// Honest by construction: a word whose ili does not resolve in `to` yields
/// nothing, never a guess.
pub fn translate(word: &str, from: &dyn Language, to: &dyn Language) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for ili in from.ili_of(word) {
        for w in to.words_for_ili(&ili) {
            if !out.contains(&w) {
                out.push(w);
            }
        }
    }
    out
}

/// How a language forms a POLAR (yes/no) question — the datum
/// [`Language::realize_copula_question`] dispatches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarQuestionForm {
    /// The copula is FRONTED over the subject (subject-auxiliary inversion):
    /// "is a dog a mammal?". Huddleston & Pullum (2002), *The Cambridge
    /// Grammar of the English Language*, Ch. 11.
    CopulaFronting,
    /// A sentence-initial interrogative PARTICLE introduces the clause,
    /// which keeps its declarative order: "האם כלב הוא יונק?". Glinert
    /// (1989), *The Grammar of Modern Hebrew*, §14.1 (האם, the formal
    /// yes/no question marker).
    InitialParticle(&'static str),
}

/// A language's INDEFINITE ARTICLE rule, when it has one — the datum
/// [`Language::indefinite_article`] reads.
///
/// Phonologically conditioned allomorphy only (English a/an, Quirk et al.
/// 1985 §5.36): a language whose article also inflects for gender or number
/// needs features `LexicalEntry` does not carry yet, and is deliberately out
/// of scope rather than half-modelled here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndefiniteArticleRule {
    /// The allomorph before a vowel-initial word, with its trailing space.
    pub before_vowel: &'static str,
    /// The allomorph elsewhere, with its trailing space.
    pub elsewhere: &'static str,
    /// The letters that select `before_vowel`.
    pub vowel_letters: &'static str,
}

/// Which question category a SENTENCE-INITIAL question word projects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceInitialQuestion {
    /// A polar (yes/no) particle over two bare nouns —
    /// [`svo::polar_question_particle`], `(S[q]/N)/N`.
    Polar,
    /// A definitional wh word over one bare noun —
    /// [`svo::definitional_wh`], `S[wq]/N`.
    Definitional,
}

impl SentenceInitialQuestion {
    /// The Lambek category this question class projects to.
    pub fn lambek_type(self) -> LambekType {
        match self {
            Self::Polar => svo::polar_question_particle(),
            Self::Definitional => svo::definitional_wh(),
        }
    }
}

/// The per-language GRAMMAR and NLG choices a [`Lexicon`] carries — the data
/// behind every [`Language`] hook above whose value differs between
/// languages. Carried on [`LanguageIdentity`] for the same reason the name
/// and code are: the shared `impl Language for Lexicon` is ONE impl, so
/// "which grammar is this?" must be a constructor argument, never a type.
///
/// [`Lexicon`]: crate::cognitive::linguistics::english::ontology::Lexicon
#[derive(Debug, Clone)]
pub struct GrammarProfile {
    /// The category an attributive adjective takes —
    /// [`Language::adjective_type`].
    pub adjective_type: fn() -> LambekType,
    /// The sentence-initial question words and the category each projects —
    /// [`Language::sentence_initial_question_type`]. Empty for a language
    /// with no such word.
    pub sentence_initial_question_words: &'static [(&'static str, SentenceInitialQuestion)],
    /// The spelled-out forms of a covert present-tense copula —
    /// [`Language::is_covert_copula`]. Empty for a language with an overt
    /// copular verb.
    pub covert_copulas: &'static [&'static str],
    /// Whether the present-tense copular clause is VERBLESS —
    /// [`Language::has_verbless_copular_clause`]. Declared separately from
    /// `covert_copulas` because the two are independent facts.
    pub verbless_copular_clause: bool,
    /// The present-tense copula's generation surface — [`Language::copula`].
    pub copula: &'static str,
    /// The clausal negator — [`Language::negator`].
    pub negator: &'static str,
    /// The affirmation marker — [`Language::affirmation_marker`].
    pub affirmation_marker: &'static str,
    /// The denial marker — [`Language::denial_marker`].
    pub denial_marker: &'static str,
    /// The indefinite-article rule, or `None` for a language with no
    /// indefinite article (Hebrew) — [`Language::indefinite_article`].
    pub indefinite_article: Option<IndefiniteArticleRule>,
    /// How a polar question is formed —
    /// [`Language::realize_copula_question`].
    pub polar_question: PolarQuestionForm,
}

/// English's [`GrammarProfile`] — the values that were hardcoded as literals
/// in the tokenizer and the realiser before the grammar layer was
/// parameterized (`"is"`, `"not"`, `"Yes."`, `"No,"`, the a/an rule, the
/// prenominal `N/N` adjective, copula fronting). Named as English's, so
/// nothing here is mistaken for a universal.
pub fn english_grammar() -> GrammarProfile {
    GrammarProfile {
        adjective_type: svo::adjective,
        // English's interrogatives are typed from their loaded OLiA class
        // through the OLiA→CCG functor (`category_projection`), not from a
        // per-language word list — so this stays empty and the tokenizer's
        // existing clause-initial branches decide, byte-identically.
        sentence_initial_question_words: &[],
        // English's present-tense copula is overt ("is"), so there is no
        // covert copula to spell out — and no verbless copular clause: a
        // predicate-less English N N stream really is a nominal compound.
        covert_copulas: &[],
        verbless_copular_clause: false,
        copula: "is",
        negator: "not",
        affirmation_marker: "Yes.",
        denial_marker: "No,",
        // Quirk et al. (1985), *A Comprehensive Grammar of the English
        // Language*, §5.36: a/an is phonologically conditioned.
        indefinite_article: Some(IndefiniteArticleRule {
            before_vowel: "an ",
            elsewhere: "a ",
            vowel_letters: "aeiou",
        }),
        polar_question: PolarQuestionForm::CopulaFronting,
    }
}

/// The identity of the language a [`Lexicon`] carries — the per-language values
/// the shared `impl Language for Lexicon` reads where the old concrete `English`
/// type hardcoded literals. A [`Lexicon`] is nine language-neutral stores plus
/// THIS: the loader (`english_from_wordnet` today, `hebrew::load` next) supplies
/// it, so "which language is this?" is a constructor argument, never a type.
///
/// Deliberately NOT serialized into the store bundle: the frame format carries
/// only the stores, and every load leg receives the identity from the same
/// loader that knows which source it is reading — so the bundle bytes stay
/// language-agnostic and byte-identical across this refactor.
///
/// [`Lexicon`]: crate::cognitive::linguistics::english::ontology::Lexicon
#[derive(Debug, Clone)]
pub struct LanguageIdentity {
    /// Human-readable name — [`Language::name`] reads this ("English").
    pub name: &'static str,
    /// ISO 639-1 code — [`Language::code`] reads this ("en").
    pub code: &'static str,
    /// The dual-route lemmatizer wired into `lexical_lookup_all`'s
    /// morphological analysis, when this language has one. `None` disables
    /// that analysis block entirely (honest degradation for a language whose
    /// inflection is answered by its own [`MorphologicalRule`]s instead) —
    /// the generation-direction checks inside the block (`ing_form`,
    /// participle, plural) are keyed to the English route and run only when
    /// it is wired.
    pub lemmatizer: Option<super::morphology::lemmatizer::Language>,
    /// The per-language grammar and NLG choices the shared
    /// `impl Language for Lexicon` reads for every hook whose value differs
    /// between languages — see [`GrammarProfile`].
    pub grammar: GrammarProfile,
}

/// English's [`LanguageIdentity`] — the values the concrete `English` type used
/// to hardcode, now data the English loaders pass to [`Lexicon`] construction.
///
/// [`Lexicon`]: crate::cognitive::linguistics::english::ontology::Lexicon
pub fn english_identity() -> LanguageIdentity {
    LanguageIdentity {
        name: "English",
        code: "en",
        lemmatizer: Some(super::morphology::lemmatizer::Language::English),
        grammar: english_grammar(),
    }
}

/// Map WordNet's LmfPos to ALL possible lexical entries.
/// For verbs, uses transitivity from WordNet subcategorization frames.
/// If no frames are available, returns both transitive and intransitive.
pub fn lmf_pos_to_lexical_entries(
    word: &str,
    pos: lmf::LmfPos,
    verb_transitivities: &[Transitivity],
) -> Vec<LexicalEntry> {
    match pos {
        lmf::LmfPos::Noun => vec![LexicalEntry::Noun(Noun {
            text: word.into(),
            number: Number::Singular,
            person: Person::Third,
            countability: Countability::Countable,
            kind: NounKind::Common,
        })],
        lmf::LmfPos::Verb => {
            if verb_transitivities.is_empty() {
                // No frame data — return both (grammar resolves in context)
                vec![
                    LexicalEntry::Verb(Verb {
                        text: word.into(),
                        lemma: word.into(),
                        number: Number::Singular,
                        person: Person::Third,
                        tense: Tense::Present,
                        transitivity: Transitivity::Intransitive,
                        olia_class: None,
                    }),
                    LexicalEntry::Verb(Verb {
                        text: word.into(),
                        lemma: word.into(),
                        number: Number::Singular,
                        person: Person::Third,
                        tense: Tense::Present,
                        transitivity: Transitivity::Transitive,
                        olia_class: None,
                    }),
                ]
            } else {
                // Frame data available — return only the known transitivities
                verb_transitivities
                    .iter()
                    .map(|&t| {
                        LexicalEntry::Verb(Verb {
                            text: word.into(),
                            lemma: word.into(),
                            number: Number::Singular,
                            person: Person::Third,
                            tense: Tense::Present,
                            transitivity: t,
                            olia_class: None,
                        })
                    })
                    .collect()
            }
        }
        // A satellite adjective (WN-LMF `s`) is, grammatically, an
        // adjective — it differs from a head adjective only in its
        // cluster role (Fellbaum 1998 §1.5), which the pregroup grammar
        // does not distinguish. So it maps to the same lexical entry.
        lmf::LmfPos::Adjective | lmf::LmfPos::SatelliteAdjective => {
            vec![LexicalEntry::Adjective(Adjective { text: word.into() })]
        }
        lmf::LmfPos::Adverb => vec![LexicalEntry::Adverb(Adverb {
            text: word.into(),
            olia_class: None,
            role: None,
        })],
        lmf::LmfPos::Determiner | lmf::LmfPos::Numeral => {
            vec![LexicalEntry::Determiner(Determiner {
                text: word.into(),
                kind: DeterminerKind::Indefinite,
                number: None,
                olia_class: None,
                referent_role: None,
            })]
        }
        lmf::LmfPos::Pronoun => vec![LexicalEntry::Pronoun(Pronoun {
            text: word.into(),
            kind: PronounKind::Personal,
            number: Number::Singular,
            person: Person::Third,
            olia_class: None,
            referent_role: None,
        })],
        lmf::LmfPos::Preposition => {
            vec![LexicalEntry::Preposition(Preposition { text: word.into() })]
        }
        lmf::LmfPos::Conjunction => {
            vec![LexicalEntry::Conjunction(Conjunction {
                text: word.into(),
                olia_class: None,
            })]
        }
        lmf::LmfPos::Particle => vec![LexicalEntry::Particle(Particle {
            text: word.into(),
            olia_class: None,
        })],
        lmf::LmfPos::Copula => vec![LexicalEntry::Copula(Copula {
            text: word.into(),
            number: Number::Singular,
            person: Person::Third,
            tense: Tense::Present,
        })],
        lmf::LmfPos::Auxiliary => {
            vec![LexicalEntry::Auxiliary(Auxiliary {
                text: word.into(),
                number: Some(Number::Singular),
                tense: Some(Tense::Present),
            })]
        }
        lmf::LmfPos::Interjection => vec![LexicalEntry::Interjection(Interjection {
            text: word.into(),
            kind: InterjectionKind::Expressive,
            polarity: None,
        })],
        lmf::LmfPos::Other => vec![LexicalEntry::Noun(Noun {
            text: word.into(),
            number: Number::Singular,
            person: Person::Third,
            countability: Countability::Countable,
            kind: NounKind::Common,
        })],
    }
}

/// Map a lexical entry to its pregroup type.
/// This is the bridge between the lexicon ontology and the grammar ontology.
///
/// TRACKED-LEGACY (Batch K): pregroup is a SECOND grammar formalism (Lambek
/// adjoints, not CCG slashes); the live parse path is `chart_reduce` over the
/// loaded-functor Lambek categories (`pregroup_types` has no non-test callers).
/// This match is NOT migrated into the OLiA→CCG functor because that functor's
/// values are CCG notation, not pregroup types — feeding pregroup from it would
/// need a separate `notation → PregroupType` interpreter, not built for dead
/// code. If pregroup parity is ever wanted, add a `pregroup-notation` column +
/// that interpreter; until then this stays as the formalism's own map.
pub fn lexical_entry_to_pregroup(entry: &LexicalEntry) -> PregroupType {
    use pregroup::{BasicType, PregroupElement};

    match entry {
        LexicalEntry::Noun(_) => pregroup::svo::noun(),
        LexicalEntry::Verb(v) => match v.transitivity {
            Transitivity::Intransitive => pregroup::svo::intransitive_verb(),
            Transitivity::Transitive => pregroup::svo::transitive_verb(),
            Transitivity::Ditransitive => {
                // np^r · s · np^l · np^l (subject + two objects)
                PregroupType::new(vec![
                    PregroupElement::right_adj(BasicType::NP),
                    PregroupElement::basic(BasicType::S),
                    PregroupElement::left_adj(BasicType::NP),
                    PregroupElement::left_adj(BasicType::NP),
                ])
            }
        },
        LexicalEntry::Determiner(_) => pregroup::svo::determiner(),
        LexicalEntry::Adjective(_) => pregroup::svo::adjective(),
        LexicalEntry::Adverb(_) => {
            // Adverb modifies verb: (np^r · s)^r · np^r · s
            // Simplified: s^r · np · np^r · s = modifier of VP
            // For now, use simple s · s^l (sentence modifier)
            PregroupType::new(vec![
                PregroupElement::basic(BasicType::S),
                PregroupElement::left_adj(BasicType::S),
            ])
        }
        LexicalEntry::Preposition(_) => {
            // pp · np^l (takes NP on right, produces PP)
            PregroupType::new(vec![
                PregroupElement::basic(BasicType::PP),
                PregroupElement::left_adj(BasicType::NP),
            ])
        }
        LexicalEntry::Pronoun(_) => pregroup::svo::proper_noun(),
        LexicalEntry::Conjunction(_) => {
            // Simplified: s · s^l · s^l (joins two sentences)
            PregroupType::new(vec![
                PregroupElement::basic(BasicType::S),
                PregroupElement::left_adj(BasicType::S),
                PregroupElement::left_adj(BasicType::S),
            ])
        }
        LexicalEntry::Copula(_) => {
            // Copula with NP predicate: np^r · s · np^l (like transitive)
            pregroup::svo::transitive_verb()
        }
        LexicalEntry::Auxiliary(_) => {
            // Auxiliary modifies VP: (np^r · s)^r · np^r · s
            // Simplified: s · s^l (sentence-level modifier)
            PregroupType::new(vec![
                PregroupElement::basic(BasicType::S),
                PregroupElement::left_adj(BasicType::S),
            ])
        }
        LexicalEntry::Interjection(_) => {
            // Standalone: s
            PregroupType::single(BasicType::S)
        }
        LexicalEntry::Particle(_) => {
            // Modifier: s · s^l
            PregroupType::new(vec![
                PregroupElement::basic(BasicType::S),
                PregroupElement::left_adj(BasicType::S),
            ])
        }
        LexicalEntry::Numeral(_) => pregroup::svo::determiner(),
    }
}

/// Pre-compute verb transitivity from WordNet subcategorization frames.
pub fn build_verb_transitivity(
    wn: &crate::social::software::markup::xml::lmf::ontology::WordNet,
) -> HashMap<String, Vec<Transitivity>> {
    let mut result: HashMap<String, Vec<Transitivity>> = HashMap::new();

    // The frame id → frame-TEXT index from the LOADED inventory (audit D-15):
    // a sense's `subcat` is an IDREF into the lexicon's `<SyntacticBehaviour>`
    // definitions; transitivity is read from the frame text, not the id prefix.
    let frame_text: HashMap<&str, &str> = wn
        .syntactic_behaviours
        .iter()
        .filter_map(|sb| {
            sb.id
                .as_deref()
                .map(|id| (id, sb.subcategorization_frame.as_str()))
        })
        .collect();

    for entry in &wn.entries {
        if entry.lemma.pos != lmf::LmfPos::Verb {
            continue;
        }
        let word = &entry.lemma.written_form;

        for sense in &entry.senses {
            for frame_id in &sense.subcat {
                // Prefer the loaded frame text; fall back to the id-prefix only
                // for an orphan id with no SyntacticBehaviour (never on OEWN 2025).
                let vt = frame_text
                    .get(frame_id.as_str())
                    .and_then(|text| lmf::VerbTransitivity::from_frame(text))
                    .or_else(|| lmf::VerbTransitivity::from_frame_id(frame_id));
                if let Some(vt) = vt {
                    let transitivity = match vt {
                        lmf::VerbTransitivity::Intransitive => Transitivity::Intransitive,
                        lmf::VerbTransitivity::Transitive => Transitivity::Transitive,
                        lmf::VerbTransitivity::Ditransitive => Transitivity::Ditransitive,
                    };
                    let entry = result.entry(word.to_lowercase()).or_default();
                    if !entry.contains(&transitivity) {
                        entry.push(transitivity);
                    }
                }
            }
        }
    }

    result
}

/// Build the English function-word lexicon — the closed-class `ClosedClassLexicon`
/// stratum, the disjoint complement of the open-class english_wordnet
/// (Quirk et al. 1985 §2.34).
///
/// It materializes the committed `english.prx` through the generalized
/// feature-light RAW-bytes `.prx` gate (`raw_source_prx`) — the
/// `[compact_archive_signatures]` content-addressed path that works in the
/// default `std`-only build (no `prx`/gzip feature, where the graph `.prx.gz`
/// envelope is unavailable). `read_wordnet` recovers the parsed `WordNet` with
/// its human-meaningful `fw-*` synset ids intact, then `function_words_from_lmf`
/// projects it. The raw `english.xml` is the git-tracked source-of-truth but
/// ships in NO published crate; only the committed `.prx` is embedded, loaded
/// fail-closed against its `praxis.lock` pin. The byte-exact graph round-trip is
/// still witnessed by the registered `WordNetLmfLens` audit. Function words are
/// DATA; the interrogative class rides each `Sense.subcat`, the
/// determiner/interjection features ride each `Sense.synset`.
pub fn build_english_function_words() -> HashMap<String, Vec<LexicalEntry>> {
    // The committed `.prx` — the content-addressed envelope carrying the authored
    // English function-word inventory. The raw `english.xml` is the git-tracked
    // source-of-truth but is EXCLUDED from the published crate; only this `.prx`
    // ships, materialized through the generalized feature-light
    // `[compact_archive_signatures]` gate (phase 2d) — so it loads in the default
    // `std`-only build with no `prx`/gzip feature (where the graph `.prx.gz`
    // envelope is unavailable). The `read_wordnet` reader recovers the parsed
    // `WordNet` with its human-meaningful `fw-*` synset ids intact, then
    // `function_words_from_lmf` projects it; the byte-exact graph round-trip is
    // still witnessed by the registered `WordNetLmfLens` audit.
    const PRX: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/data/function-words/english.prx"
    ));
    let xml = crate::applied::data_provisioning::raw_source_prx::raw_source_text_embedded(
        "english_function_words",
        "2026",
        PRX,
    );
    let wn = crate::social::software::markup::xml::lmf::reader::read_wordnet(&xml).expect(
        "english_function_words committed .prx bytes failed to parse — build-time invariant violated",
    );
    function_words_from_lmf(&wn)
}

/// Parse function words from an LMF WordNet instance.
/// Maps synset categories (from OLiA) to rich LexicalEntry types.
/// ONE projector for every closed-class source — `build_english_function_words`
/// and `hebrew::build_hebrew_function_words` both route through it (the
/// synset-id feature encoding is the shared wire format).
#[cfg_attr(not(feature = "std"), allow(dead_code))]
pub(crate) fn function_words_from_lmf(
    wn: &crate::social::software::markup::xml::lmf::ontology::WordNet,
) -> HashMap<String, Vec<LexicalEntry>> {
    let mut map: HashMap<String, Vec<LexicalEntry>> = HashMap::new();

    // Build synset → synset_id lookup
    let synset_ids: HashMap<String, &str> = wn
        .synsets
        .iter()
        .map(|s| (s.id.clone(), s.id.as_str()))
        .collect();

    for entry in &wn.entries {
        let word = entry.lemma.written_form.to_lowercase();
        let synset_id = entry
            .senses
            .first()
            .map(|s| s.synset.as_str())
            .unwrap_or("");

        // The loaded OLiA class fragment, decoded ONCE from the Sense `subcat`
        // (the universal grammatical-class identity); the OLiA→CCG functor
        // projects it to a category. The interrogative dispatch is this typed
        // value, not a `synset_id.contains("interrogative")` substring test.
        let olia_class = entry.senses.first().and_then(|s| s.subcat.first()).cloned();

        let lexical_entry = match entry.lemma.pos {
            lmf::LmfPos::Determiner => {
                // DeterminerKind decoded ONCE from the loaded synset (the wire form
                // of the feature), not a scattered `synset_id.contains(...)`
                // dispatch — the codec lowering, like the OLiA fragment resolver.
                let kind = determiner_kind_from_synset(synset_id);
                let referent_role = wh_referent_role_from_synset(synset_id);
                LexicalEntry::Determiner(Determiner {
                    text: word.clone(),
                    kind,
                    number: None,
                    olia_class: olia_class.clone(),
                    referent_role,
                })
            }
            lmf::LmfPos::Copula => LexicalEntry::Copula(Copula {
                text: word.clone(),
                number: Number::Singular,
                person: Person::Third,
                tense: Tense::Present,
            }),
            lmf::LmfPos::Auxiliary => LexicalEntry::Auxiliary(Auxiliary {
                text: word.clone(),
                number: None,
                tense: None,
            }),
            lmf::LmfPos::Pronoun => {
                let kind = pronoun_kind_from_synset(synset_id, olia_class.as_deref());
                let referent_role = wh_referent_role_from_synset(synset_id);
                LexicalEntry::Pronoun(Pronoun {
                    text: word.clone(),
                    number: Number::Singular,
                    person: Person::Third,
                    kind,
                    olia_class: olia_class.clone(),
                    referent_role,
                })
            }
            // Interrogative adverbs (where/when/why/how) are closed-class
            // function words carrying an OLiA class — retained, not dropped by
            // the `_ => continue` below (the silent-drop the redesign removes).
            lmf::LmfPos::Adverb => LexicalEntry::Adverb(Adverb {
                text: word.clone(),
                olia_class: olia_class.clone(),
                role: wh_adverb_role_from_synset(synset_id),
            }),
            lmf::LmfPos::Preposition => {
                LexicalEntry::Preposition(Preposition { text: word.clone() })
            }
            lmf::LmfPos::Conjunction => LexicalEntry::Conjunction(Conjunction {
                text: word.clone(),
                olia_class: olia_class.clone(),
            }),
            lmf::LmfPos::Particle => LexicalEntry::Particle(Particle {
                text: word.clone(),
                olia_class: olia_class.clone(),
            }),
            lmf::LmfPos::Interjection => {
                // Interjection kind decoded ONCE from the loaded synset (the
                // codec lowering), not scattered `synset_id.contains(...)`.
                let kind = interjection_kind_from_synset(synset_id);
                let polarity = response_polarity_from_synset(synset_id);
                LexicalEntry::Interjection(Interjection {
                    text: word.clone(),
                    kind,
                    polarity,
                })
            }
            _ => continue, // Skip non-function-word POS
        };

        let _ = synset_ids; // used for future feature expansion
        map.entry(word).or_default().push(lexical_entry);
    }

    map
}

/// Decode a determiner's [`DeterminerKind`] from its loaded synset id — the ONE
/// codec lowering (wire → typed feature) on the determiner-feature axis, the
/// sibling of [`interjection_kind_from_synset`]. Replaces the scattered
/// `synset_id.contains(...)` dispatch. The synset is the loaded feature encoding
/// (from `function-words/english.xml`).
///
/// Definite/Indefinite is the core definiteness contrast (Lyons 1999,
/// DOI 10.1017/CBO9780511605789); Demonstrative/Quantifier are determiner
/// subclasses on a different axis (Abbott 2010) — see the PRAXIS-HONESTY FLAG on
/// [`DeterminerKind`]. An unknown synset fails to the unmarked default
/// (Indefinite), per Huddleston & Pullum 2002 Ch.5.
fn determiner_kind_from_synset(synset_id: &str) -> DeterminerKind {
    match synset_id {
        "fw-definite-det" => DeterminerKind::Definite,
        "fw-demonstrative-det" => DeterminerKind::Demonstrative,
        "fw-universal-det" | "fw-negative-det" => DeterminerKind::Quantifier,
        // fw-indefinite-det, fw-interrogative-det, and any unknown → Indefinite.
        _ => DeterminerKind::Indefinite,
    }
}

/// Decode an interjection's [`InterjectionKind`] from its loaded synset id — the
/// ONE codec lowering, replacing the scattered `synset_id.contains(...)`
/// dispatch. OLiA has only a single `Interjection` class (no functional
/// subclasses), so the communicative-function kind is a praxis feature decoded
/// from the loaded synset, grounded in Ameka 1992's expressive/conative/phatic
/// typology (DOI 10.1016/0378-2166(92)90048-G), not an OLiA fragment. An unknown
/// synset fails to the prototypical default (Expressive).
fn interjection_kind_from_synset(synset_id: &str) -> InterjectionKind {
    match synset_id {
        "fw-greeting" => InterjectionKind::Greeting,
        "fw-farewell" => InterjectionKind::Farewell,
        "fw-politeness" => InterjectionKind::Politeness,
        "fw-response-affirmative" | "fw-response-negative" => InterjectionKind::Response,
        "fw-conative" => InterjectionKind::Conative,
        // fw-expressive and any unknown → Expressive.
        _ => InterjectionKind::Expressive,
    }
}

/// Decode a pronoun's [`PronounKind`] from its loaded synset id / OLiA class —
/// the ONE codec lowering on the pronoun-feature axis, the sibling of
/// [`determiner_kind_from_synset`]. `fw-possessive-pron` is Huddleston &
/// Pullum 2002 Ch. 5 §10's genitive pronoun class (`PronounKind::Possessive`'s
/// own citation); `fw-relative-pron` is the same chapter's relative-pronoun
/// class. Interrogative-ness is the loaded `InterrogativePronoun` OLiA
/// fragment (checked first: "who"/"which" carry both an interrogative AND a
/// relative reading in the source, and the interrogative use is the one that
/// must never be mistaken for a content word). An unknown synset fails to the
/// unmarked default (Personal).
fn pronoun_kind_from_synset(synset_id: &str, olia_class: Option<&str>) -> PronounKind {
    if olia_class == Some("InterrogativePronoun") {
        return PronounKind::Interrogative;
    }
    match synset_id {
        "fw-possessive-pron" => PronounKind::Possessive,
        "fw-relative-pron" => PronounKind::Relative,
        "fw-demonstrative-pron" => PronounKind::Demonstrative,
        "fw-reflexive-pron" => PronounKind::Reflexive,
        "fw-indefinite-pron" => PronounKind::Indefinite,
        // fw-personal-pron and any unknown → Personal.
        _ => PronounKind::Personal,
    }
}

/// Decode a Response interjection's [`Polarity`] from its loaded synset id —
/// orthogonal to [`interjection_kind_from_synset`] (which classifies the
/// pragmatic FUNCTION; this classifies affirmative/negative). `None` for
/// every non-response synset.
fn response_polarity_from_synset(synset_id: &str) -> Option<Polarity> {
    match synset_id {
        "fw-response-affirmative" => Some(Polarity::Affirmative),
        "fw-response-negative" => Some(Polarity::Negative),
        _ => None,
    }
}

/// Decode an interrogative pronoun/determiner's [`WhReferentRole`] from its
/// loaded synset id — the codec lowering on the "expected answer type" axis,
/// the sibling of [`determiner_kind_from_synset`]/[`pronoun_kind_from_synset`].
/// Cysouw (2004) §3.2 table (9): who/whom/whose → PERSON, what → THING,
/// which → SELECTION — see [`WhReferentRole`]'s own doc for the full
/// citation. `None` for every non-interrogative synset (an ordinary
/// determiner/pronoun carries no expected-answer-type feature at all).
fn wh_referent_role_from_synset(synset_id: &str) -> Option<WhReferentRole> {
    match synset_id {
        "fw-interrogative-pron-person" | "fw-interrogative-det-person" => {
            Some(WhReferentRole::Person)
        }
        "fw-interrogative-pron-thing" | "fw-interrogative-det-thing" => Some(WhReferentRole::Thing),
        "fw-interrogative-pron-selection" | "fw-interrogative-det-selection" => {
            Some(WhReferentRole::Selection)
        }
        _ => None,
    }
}

/// Decode an interrogative adverb's [`WhAdverbRole`] from its loaded synset
/// id — the codec lowering on the semantic-role axis, the sibling of
/// [`wh_referent_role_from_synset`]. Cysouw (2004) §3.2 table (9): how →
/// MANNER, why → REASON, where → PLACE, when → TIME — see [`WhAdverbRole`]'s
/// own doc for the full citation. `None` for every non-interrogative synset
/// (an ordinary adverb carries no wh-role feature at all).
fn wh_adverb_role_from_synset(synset_id: &str) -> Option<WhAdverbRole> {
    match synset_id {
        "fw-interrogative-adv-manner" => Some(WhAdverbRole::Manner),
        "fw-interrogative-adv-reason" => Some(WhAdverbRole::Reason),
        "fw-interrogative-adv-place" => Some(WhAdverbRole::Place),
        "fw-interrogative-adv-time" => Some(WhAdverbRole::Time),
        _ => None,
    }
}

#[cfg(test)]
mod feature_decoders {
    use super::*;

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn definiteness_decodes_from_the_loaded_synset() {
        assert_eq!(
            determiner_kind_from_synset("fw-definite-det"),
            DeterminerKind::Definite
        );
        assert_eq!(
            determiner_kind_from_synset("fw-demonstrative-det"),
            DeterminerKind::Demonstrative
        );
        assert_eq!(
            determiner_kind_from_synset("fw-universal-det"),
            DeterminerKind::Quantifier
        );
        assert_eq!(
            determiner_kind_from_synset("fw-negative-det"),
            DeterminerKind::Quantifier
        );
        assert_eq!(
            determiner_kind_from_synset("fw-indefinite-det"),
            DeterminerKind::Indefinite
        );
        // Unknown / interrogative-det → the open-class default.
        assert_eq!(
            determiner_kind_from_synset("fw-interrogative-det"),
            DeterminerKind::Indefinite
        );
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn interjection_kind_decodes_from_the_loaded_synset() {
        assert_eq!(
            interjection_kind_from_synset("fw-greeting"),
            InterjectionKind::Greeting
        );
        assert_eq!(
            interjection_kind_from_synset("fw-farewell"),
            InterjectionKind::Farewell
        );
        assert_eq!(
            interjection_kind_from_synset("fw-politeness"),
            InterjectionKind::Politeness
        );
        assert_eq!(
            interjection_kind_from_synset("fw-response-affirmative"),
            InterjectionKind::Response
        );
        assert_eq!(
            interjection_kind_from_synset("fw-response-negative"),
            InterjectionKind::Response
        );
        assert_eq!(
            interjection_kind_from_synset("fw-conative"),
            InterjectionKind::Conative
        );
        assert_eq!(
            interjection_kind_from_synset("fw-expressive"),
            InterjectionKind::Expressive
        );
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn response_polarity_decodes_from_the_loaded_synset() {
        assert_eq!(
            response_polarity_from_synset("fw-response-affirmative"),
            Some(Polarity::Affirmative)
        );
        assert_eq!(
            response_polarity_from_synset("fw-response-negative"),
            Some(Polarity::Negative)
        );
        // Every non-response synset — including other interjection kinds —
        // carries no polarity.
        for synset in [
            "fw-greeting",
            "fw-farewell",
            "fw-politeness",
            "fw-conative",
            "fw-expressive",
            "unknown-synset",
        ] {
            assert_eq!(response_polarity_from_synset(synset), None);
        }
    }

    /// End-to-end over the REAL loaded `english_function_words` source
    /// (never a hand-picked synset string): every response interjection's
    /// `Interjection::polarity` must be `Some`, matching its real-world
    /// affirmative/negative reading; every other loaded interjection must
    /// carry `None`.
    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn every_loaded_response_interjection_carries_a_real_polarity() {
        let words = build_english_function_words();
        let mut affirmative_probed = 0usize;
        let mut negative_probed = 0usize;
        let mut non_response_probed = 0usize;

        for (surface, entries) in &words {
            for entry in entries {
                let LexicalEntry::Interjection(i) = entry else {
                    continue;
                };
                match i.kind {
                    InterjectionKind::Response => match i.polarity {
                        Some(Polarity::Affirmative) => affirmative_probed += 1,
                        Some(Polarity::Negative) => negative_probed += 1,
                        None => {
                            panic!("loaded response interjection {surface:?} must carry a polarity")
                        }
                    },
                    _ => {
                        non_response_probed += 1;
                        assert_eq!(
                            i.polarity, None,
                            "non-response interjection {surface:?} must not carry a polarity"
                        );
                    }
                }
            }
        }

        assert!(affirmative_probed > 0, "no affirmative response probed");
        assert!(negative_probed > 0, "no negative response probed");
        assert!(
            non_response_probed > 0,
            "no non-response interjection probed"
        );
    }
}

// =========================================================================
// Codegen → Language functor
// =========================================================================
//
// Three deployment functors (roadmap.md):
//   Codegen (0s, static), Mmap (2ms, file), Async (1.25s, heap)
//   All produce the same Language. Equivalence proven.
//
// This is the codegen functor: CodegenData → Language.
// Language-agnostic: maps static arrays to runtime ontology structures.
// No knowledge of any specific language — only the Language interface.

/// Codegen → Language functor.
///
/// Maps language-agnostic static arrays (produced at build time)
/// to a live Language instance. Zero XML parsing.
pub fn from_codegen(
    data: &pr4xis::codegen_data::CodegenData<super::english::Lexicon>,
) -> super::english::Lexicon {
    use super::english::{Concept, ConceptId, SenseId};

    // Delegate to the canonical WN-LMF tag parser so the codegen→Language
    // path agrees with the from_wordnet path on every tag — including the
    // satellite adjective `s`, which now round-trips as its own
    // [`LmfPos::SatelliteAdjective`] variant rather than collapsing to
    // `Adjective` (the byte-loss this slice closes).
    let pos_from_str = lmf::LmfPos::parse;

    // Phase 1: Concepts from static arrays
    let mut concepts = Vec::with_capacity(data.entity_count);
    let mut synset_to_concept = HashMap::new();
    for idx in 0..data.entity_count {
        let concept_id = ConceptId::new(idx as u64);
        let original_id = data.entity_ids[idx].to_string();
        synset_to_concept.insert(original_id.clone(), concept_id);
        let def = data.entity_defs[idx];
        concepts.push(Concept {
            id: concept_id,
            original_id,
            pos: pos_from_str(data.entity_kind[idx]),
            lemmas: Vec::new(),
            definitions: if def.is_empty() {
                vec![]
            } else {
                vec![def.into()]
            },
            examples: vec![],
            // The generated static arrays carry no interlingual index, so there
            // is no ILI to report — absent, not invented.
            ili: None,
        });
    }

    // Phase 2: Word index + fill concept lemmas
    let mut word_index: HashMap<String, Vec<ConceptId>> = HashMap::new();
    for &(word, ids) in data.word_index {
        let cids: Vec<ConceptId> = ids.iter().map(|h| ConceptId::new(h.value())).collect();
        for h in ids {
            if let Some(c) = concepts.get_mut(h.value() as usize) {
                c.lemmas.push(word.to_string());
            }
        }
        word_index.insert(word.to_string(), cids);
    }

    // Phase 3: Taxonomy adjacency
    let mut taxonomy_parents: HashMap<ConceptId, Vec<ConceptId>> = HashMap::new();
    let mut taxonomy_children: HashMap<ConceptId, Vec<ConceptId>> = HashMap::new();
    for &(child, parent) in data.taxonomy {
        let c = ConceptId::new(child.value());
        let p = ConceptId::new(parent.value());
        taxonomy_parents.entry(c).or_default().push(p);
        taxonomy_children.entry(p).or_default().push(c);
    }

    // Phase 4: Mereology
    let mut mereology_parts: HashMap<ConceptId, Vec<ConceptId>> = HashMap::new();
    for &(whole, part) in data.mereology {
        let w = ConceptId::new(whole.value());
        let p = ConceptId::new(part.value());
        mereology_parts.entry(w).or_default().push(p);
    }

    // Phase 4b: WordNet relation web. Codegen carries only the skos:related
    // (WordNet `also`) edges — wired into the `also_synset` slot of
    // `WordnetRelations`, which `English::new` folds into its labelled
    // `RelationStore` at construction (replacing the removed post-construction
    // `set_also_synset_references` mutator, incompatible with the immutable
    // archived store). Miles & Bechhofer (2009) W3C SKOS §8.
    let mut relations = super::english::WordnetRelations::default();
    for &(from, to) in data.references {
        relations
            .also_synset
            .entry(ConceptId::new(from.value()))
            .or_default()
            .push(ConceptId::new(to.value()));
    }

    // Language-specific data (function words, writing system, morphology)
    let function_words = build_english_function_words();
    let writing = super::orthography::english_writing_system();
    let morphology = super::morphology::english::english_rules();

    super::english::Lexicon::new(
        english_identity(),
        concepts,
        word_index,
        taxonomy_children,
        taxonomy_parents,
        HashMap::<SenseId, Vec<SenseId>>::new(), // opposition (sense-level needs full LMF)
        mereology_parts,
        relations,
        0, // sense_count: codegen assigns no senses (all sense-level relations empty)
        HashMap::<SenseId, ConceptId>::new(), // sense_concept: no senses assigned, see above
        synset_to_concept,
        function_words,
        HashMap::new(), // verb_transitivity (chart parser resolves in context)
        writing,
        morphology,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cognitive::linguistics::symbols::character::Direction;

    fn sample_wn() -> crate::social::software::markup::xml::lmf::ontology::WordNet {
        let sample = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="test" label="Test" language="en" email="" license="" version="1.0" url="">
    <LexicalEntry id="e-dog-n">
      <Lemma writtenForm="dog" partOfSpeech="n"/>
      <Sense id="dog-n-01" synset="s-dog"/>
    </LexicalEntry>
    <LexicalEntry id="e-run-v">
      <Lemma writtenForm="run" partOfSpeech="v"/>
      <Sense id="run-v-01" synset="s-run"/>
    </LexicalEntry>
    <LexicalEntry id="e-runs-v">
      <Lemma writtenForm="runs" partOfSpeech="v"/>
      <Sense id="runs-v-01" subcat="via vtai" synset="s-run"/>
    </LexicalEntry>
    <LexicalEntry id="e-sees-v">
      <Lemma writtenForm="sees" partOfSpeech="v"/>
      <Sense id="sees-v-01" subcat="vtai vtaa" synset="s-see"/>
    </LexicalEntry>
    <Synset id="s-dog" ili="i1" partOfSpeech="n" members="e-dog-n">
      <Definition>a domesticated carnivore</Definition>
    </Synset>
    <Synset id="s-run" ili="i2" partOfSpeech="v" members="e-run-v e-runs-v">
      <Definition>move fast</Definition>
    </Synset>
    <Synset id="s-see" ili="i3" partOfSpeech="v" members="e-sees-v">
      <Definition>perceive with eyes</Definition>
    </Synset>
  </Lexicon>
</LexicalResource>"#;
        crate::social::software::markup::xml::lmf::reader::read_wordnet(sample).unwrap()
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn english_language_trait() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        assert_eq!(en.name(), "English");
        assert_eq!(en.code(), "en");
        assert_eq!(en.writing_system().direction, Direction::LeftToRight);
        assert!(!en.morphological_rules().is_empty());
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn lexical_lookup_function_word() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let the = en.lexical_lookup("the").unwrap();
        assert_eq!(the.pos_tag(), PosTag::Determiner);
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn lexical_lookup_content_word() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let dog = en.lexical_lookup("dog").unwrap();
        assert_eq!(dog.pos_tag(), PosTag::Noun);
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn lexical_lookup_copula() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let is = en.lexical_lookup("is").unwrap();
        assert_eq!(is.pos_tag(), PosTag::Copula);
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn lexical_lookup_interrogative_pronoun() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let what = en.lexical_lookup("what").unwrap();
        assert!(what.is_interrogative());
        assert!(!what.is_anaphoric());
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn lexical_lookup_personal_pronoun() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let it = en.lexical_lookup("it").unwrap();
        assert!(it.is_anaphoric());
        assert!(!it.is_interrogative());
    }

    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn lexical_lookup_unknown() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        assert!(en.lexical_lookup("xyzzy").is_none());
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn known_words_includes_both() {
        let wn = sample_wn();
        let en = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        let words = en.known_words();
        assert!(words.contains(&"the")); // function word
        assert!(words.contains(&"dog")); // content word
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn writing_system_complete() {
        let ws = super::super::orthography::english_writing_system();
        assert!(ws.recognizes('a'));
        assert!(ws.recognizes('Z'));
        assert!(ws.recognizes('5'));
        assert!(ws.recognizes('.'));
    }

    // =========================================================================
    // Pregroup pipeline tests — end-to-end through Language trait
    // =========================================================================

    use crate::cognitive::linguistics::lambek::pregroup;

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn pregroup_the_dog_runs() {
        let wn = sample_wn();
        let lang = crate::cognitive::linguistics::english::english_from_wordnet(&wn);

        let words = ["the", "dog", "runs"];
        let types: Vec<pregroup::PregroupType> = words
            .iter()
            .map(|w| {
                let pts = lang.pregroup_types(w);
                assert!(!pts.is_empty(), "'{}' should have pregroup types", w);
                pts.into_iter().next().unwrap()
            })
            .collect();

        assert!(
            pregroup::parse(&types),
            "the dog runs should parse: {}",
            types
                .iter()
                .map(|t| t.notation())
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn pregroup_she_sees_the_dog() {
        let wn = sample_wn();
        let lang = crate::cognitive::linguistics::english::english_from_wordnet(&wn);

        let words = ["she", "sees", "the", "dog"];
        let types: Vec<pregroup::PregroupType> = words
            .iter()
            .map(|w| {
                let pts = lang.pregroup_types(w);
                assert!(!pts.is_empty(), "'{}' should have pregroup types", w);
                // For verbs with multiple types, prefer transitive (3 elements)
                pts.iter()
                    .find(|t| t.elements.len() == 3)
                    .cloned()
                    .unwrap_or_else(|| pts.into_iter().next().unwrap())
            })
            .collect();

        assert!(
            pregroup::parse(&types),
            "she sees the dog should parse: {}",
            types
                .iter()
                .map(|t| t.notation())
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn every_function_word_has_pregroup_type() {
        let wn = sample_wn();
        let lang = crate::cognitive::linguistics::english::english_from_wordnet(&wn);
        for word in ["the", "a", "is", "she", "it", "what", "and", "in", "not"] {
            let pts = lang.pregroup_types(word);
            assert!(
                !pts.is_empty(),
                "function word '{}' should have pregroup types",
                word
            );
        }
    }
}

/// The function-words committed-`.prx` load (audit 2026-06-12 FW-A; phase 2d) —
/// the `ClosedClassLexicon` analogue of the `raw_source_prx` staleness guards.
/// Feature-light: the function-word lexicon now rides the generalized RAW-bytes
/// `.prx` path (`raw_source_prx`), which works in the default `std`-only build,
/// so these tests are NOT `feature = "prx"`-gated.
#[cfg(test)]
mod function_words_prx {
    use super::*;

    /// STRUCTURAL staleness guard (normal suite) — HARD-FAILS, never skips: the
    /// FULL function-word map loaded from the committed `.prx` (through the
    /// generalized fail-closed gate) must equal the map parsed straight from the
    /// git-tracked source-of-truth `english.xml`. Any drift (a changed lemma /
    /// POS / subcat / definiteness / interjection kind) fails, not just a changed
    /// count. If `english.xml` was edited without re-running
    /// `pr4xis compile --compact --lock`, this is the test that catches it.
    #[pr4xis::praxis_value(Deterministic)]
    #[test]
    fn committed_function_words_prx_matches_the_xml() {
        // Loaded through the generalized committed-`.prx` gate (the SAME path
        // `build_english_function_words` uses at runtime).
        let from_prx = build_english_function_words();

        // The git-tracked source-of-truth `english.xml` — present (it is the
        // authored input the `.prx` is emitted from, EXCLUDED from the crate but
        // never gitignored). HARD-FAIL if absent: a committed `.prx` with no raw
        // to cross-check against is the staleness blind-spot this guard forbids.
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let xml_path = root.join("data/function-words/english.xml");
        let xml = std::fs::read_to_string(&xml_path).unwrap_or_else(|e| {
            panic!(
                "english_function_words: source-of-truth `{}` is absent ({e}) — it is \
                 git-tracked (regenerate the `.prx` from it via `pr4xis compile --compact \
                 --lock`); the committed `.prx` cannot be staleness-checked without it",
                xml_path.display()
            )
        });
        let from_xml = function_words_from_lmf(
            &crate::social::software::markup::xml::lmf::reader::read_wordnet(&xml)
                .expect("parse english.xml"),
        );
        assert_eq!(
            from_prx, from_xml,
            "committed english.prx is STALE relative to english.xml — re-run \
             `pr4xis compile --compact --lock`"
        );
    }

    /// The guardrail documenting the exact decoder outputs the lexicon must
    /// preserve (determiner kinds, interjection kinds — the human-meaningful
    /// `fw-*` synset ids survive the `.prx` round-trip), loaded through
    /// `build_english_function_words` (the committed-`.prx` path).
    #[pr4xis::praxis_value(Verifiable, Deterministic)]
    #[test]
    fn decoders_survive_the_prx_roundtrip() {
        let map = build_english_function_words();
        let det_kind = |w: &str| match map.get(w).and_then(|v| v.first()) {
            Some(LexicalEntry::Determiner(d)) => Some(d.kind),
            _ => None,
        };
        assert_eq!(det_kind("the"), Some(DeterminerKind::Definite));
        assert_eq!(det_kind("this"), Some(DeterminerKind::Demonstrative));
        assert_eq!(det_kind("every"), Some(DeterminerKind::Quantifier));
        assert_eq!(det_kind("no"), Some(DeterminerKind::Quantifier));
        assert_eq!(det_kind("a"), Some(DeterminerKind::Indefinite));

        let kind = |w: &str| match map.get(w).and_then(|v| v.first()) {
            Some(LexicalEntry::Interjection(i)) => Some(i.kind),
            _ => None,
        };
        assert_eq!(kind("hello"), Some(InterjectionKind::Greeting));
        assert_eq!(kind("goodbye"), Some(InterjectionKind::Farewell));
    }
}
