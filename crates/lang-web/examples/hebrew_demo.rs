//! `hebrew_demo` — Hebrew, end to end, on the LOADED corpus.
//!
//! Phase 4's second surface (the plan's Appendix A.8). It exists to prove one
//! claim that no unit test in the tree makes: that `hebrew_loaded()` — the
//! shipped store bundle, not the hand-built `aligned_fixture()` every Hebrew
//! test uses — parses, reasons and answers in Hebrew.
//!
//! It lives in `pr4xis-lang-web` rather than in `pr4xis-domains/examples`
//! because it drives the CHAT pipeline, and `pr4xis-chat` depends on
//! `pr4xis-domains`; an example under the depended-upon crate could not reach
//! it. This crate already depends on both.
//!
//! Run: `cargo run -p pr4xis-lang-web --example hebrew_demo`
//!
//! Every turn below was verified against the loaded corpus. Where the corpus
//! cannot answer, the demo SHOWS that rather than hiding it — an honest gap is
//! the point of a demo built on real data.

use pr4xis_domains::cognitive::linguistics::english::english_loaded;
use pr4xis_domains::cognitive::linguistics::hebrew::hebrew_loaded;
use pr4xis_domains::cognitive::linguistics::lambek::tokenize;
use pr4xis_domains::cognitive::linguistics::language::{Language, translate};

fn main() {
    let he = hebrew_loaded();
    let en = english_loaded();

    rule("THE LEXICON");
    println!(
        "  {} ({}) — {} words, {} concepts, script {} ({:?})",
        he.name(),
        he.code(),
        he.word_count().value as u64,
        he.concept_count().value as u64,
        he.writing_system().name,
        he.writing_system().direction,
    );
    println!(
        "  {} ({}) — {} words, {} concepts",
        en.name(),
        en.code(),
        en.word_count().value as u64,
        en.concept_count().value as u64,
    );

    rule("THE GRAMMAR — read off the language, not branched on");
    // These four are `GrammarProfile` fields. English answers the same calls
    // with its own values; nothing here asks which language it is holding.
    println!("  copula                     {:?}", he.copula());
    println!("  negator                    {:?}", he.negator());
    println!(
        "  affirmation / denial       {:?} / {:?}",
        he.affirmation_marker(),
        he.denial_marker()
    );
    println!(
        "  adjective type             {}",
        he.adjective_type().notation()
    );
    println!(
        "  verbless copular clause    {}",
        he.has_verbless_copular_clause()
    );
    println!(
        "  capitalization ⇒ propriety {}   (derived: the script is unicameral)",
        he.capitalization_marks_propriety()
    );
    println!(
        "  polar question             {:?}",
        he.realize_copula_question("חתול", "חיה")
    );

    rule("THE TOKENIZER — Lambek types over Hebrew surfaces");
    for input in ["חתול חיה", "האם חתול חיה"] {
        println!("  {input}");
        for t in tokenize::tokenize(input, he) {
            let pos = he
                .lexical_lookup(&t.word)
                .map(|e| format!("{:?}", e.pos_tag()))
                .unwrap_or_else(|| "—".into());
            println!(
                "      {:<10} {:<10} {}",
                t.word,
                pos,
                t.lambek_type.notation()
            );
        }
    }

    rule("THE PIPELINE — real turns on the loaded corpus");
    for input in ["חתול", "מה זה חתול", "האם חתול חיה", "האם כלבה חיה"]
    {
        let r = pr4xis_chat::process_with_metadata(he, input);
        println!("  ▸ {input}");
        for line in r.response.lines() {
            println!("      {line}");
        }
        println!(
            "      [{:?} → {:?} · parsed {} · from ontology {} · {} µs]",
            r.user_act, r.system_act, r.parsed, r.from_ontology, r.duration_us
        );
        println!();
    }

    rule("TRANSLATION — over the language-neutral CILI `ili`");
    // `translate` is symmetric in its arguments: both directions below are the
    // same function with the languages swapped. This is Phase 0's `ili` on
    // `Concept` paying for itself — neither lexicon knows the other exists.
    // Printed with `Display`, not `Debug`: `{:?}` escapes every combining mark
    // to `\u{5b8}`, which would hide the ONE thing the next paragraph is about.
    for w in ["חתול", "חיה", "כלבה"] {
        println!("  {w:<8} → en   {}", translate(w, he, en).join(", "));
    }
    for w in ["cat", "animal", "bitch"] {
        println!("  {w:<8} → he   {}", translate(w, en, he).join(", "));
    }
    println!();
    println!("  NOTE — the he→en column round-trips; the en→he column does not.");
    println!("  `words_for_ili` returns `Concept::lemmas`, which for Hebrew is the");
    println!("  VOCALIZED citation form (חָתוּל), while the lexicon is ALSO indexed by");
    println!("  the niqqud-stripped surface (חתול) and `lexical_lookup` accepts only");
    println!("  what the index holds. So a translation into Hebrew cannot be fed back");
    println!("  in — and the same asymmetry shows up inside answers above, where the");
    println!("  queried word is bare but its taxonomy parents are vocalized.");

    rule("WHAT THE LOADED CORPUS DOES NOT HAVE");
    // Named, not hidden. The plan's own examples were written against
    // `aligned_fixture()`, whose ilis were chosen by hand; the shipped OMW
    // Hebrew WordNet is a different, sparser thing.
    for w in ["כלב", "יונק", "גדול", "ספר"] {
        let known = he.lexical_lookup(w).is_some();
        println!(
            "  {w:<8} {}",
            if known { "in the lexicon" } else { "ABSENT" }
        );
    }
}

fn rule(title: &str) {
    println!();
    println!(
        "── {title} {}",
        "─".repeat(64usize.saturating_sub(title.len()))
    );
}
