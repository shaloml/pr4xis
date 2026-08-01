//! Hebrew morphological rules — the CONCATENATIVE inflectional first cut:
//! the plural suffixes ־ים (masculine) / ־ות (feminine) and the dual ־יים,
//! as `Noun→Noun` / `Adjective→Adjective` number changes (Glinert 1989
//! *The Grammar of Modern Hebrew* ch. 5–6; Coffin & Bolozky 2005 *A
//! Reference Grammar of Modern Hebrew* §4).
//!
//! Hebrew's distinctive templatic (root-and-pattern / binyan-mishkal)
//! morphology and the proclitic prefixes (ה/ו/ב/כ/ל/מ/ש) are separate,
//! later layers: [`super::Affix`] is `Prefix|Suffix` only — root-and-pattern
//! has no carrier yet — and `MorphologyStore::suffix_texts()` (the warm
//! stemming loop) reads suffixes alone. Listing only what the machinery can
//! honestly apply is deliberate: inflection by concatenative suffix is real
//! and tested; anything deeper would be a guess wearing a rule's clothes.

#[allow(unused_imports)]
use alloc::{vec, vec::Vec};

use super::{Affix, MorphologicalRule, SemanticEffect, Suffix};
use crate::cognitive::linguistics::lexicon::pos::PosTag;

/// The Hebrew morphological-rule set. Returned by value so callers can
/// iterate without reaching into module state — the [`hebrew`](self) sibling
/// of [`english_rules`](super::english::english_rules).
///
/// ORDER MATTERS: the dual ־יים precedes the plural ־ים. A suffix stripper
/// that tries ־ים first would mis-stem a dual (יומיים → יומי instead of יום),
/// so the longer, more specific affix is listed — and must be tried — first.
pub fn hebrew_rules() -> Vec<MorphologicalRule> {
    let suffix = |text: &str, pos: PosTag| MorphologicalRule {
        affix: Affix::Suffix(Suffix {
            text: text.into(),
            effect: SemanticEffect::NumberChange,
        }),
        input_pos: pos,
        output_pos: pos,
        effect: SemanticEffect::NumberChange,
    };
    vec![
        // Dual ־יים — BEFORE the plural ־ים (see the order note above).
        suffix("יים", PosTag::Noun),
        // Masculine plural ־ים.
        suffix("ים", PosTag::Noun),
        // Feminine plural ־ות.
        suffix("ות", PosTag::Noun),
        // Adjectives agree in number with the same suffixes.
        suffix("ים", PosTag::Adjective),
        suffix("ות", PosTag::Adjective),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dual ־יים must be listed before the plural ־ים — a stripper that
    /// consults the rules in order and tries ־ים first would leave a stray
    /// yod on every dual.
    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn dual_precedes_plural_in_rule_order() {
        let rules = hebrew_rules();
        let suffix_texts: Vec<&str> = rules
            .iter()
            .filter_map(|r| match &r.affix {
                Affix::Suffix(s) => Some(s.text.as_str()),
                _ => None,
            })
            .collect();
        let dual = suffix_texts
            .iter()
            .position(|&t| t == "יים")
            .expect("the dual suffix must be present");
        let plural = suffix_texts
            .iter()
            .position(|&t| t == "ים")
            .expect("the masculine-plural suffix must be present");
        assert!(
            dual < plural,
            "the dual ־יים must precede the plural ־ים in the rule order"
        );
    }

    /// Every Hebrew rule is a concatenative SUFFIX number change — no
    /// prefix/templatic rule is smuggled in ahead of the proclitic /
    /// binyan-mishkal layers this module's doc defers.
    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn rules_are_suffix_number_changes_only() {
        for rule in hebrew_rules() {
            assert!(
                matches!(rule.affix, Affix::Suffix(_)),
                "hebrew_rules must carry suffixes only (templatic morphology is a later layer)"
            );
            assert_eq!(rule.effect, SemanticEffect::NumberChange);
            assert_eq!(rule.input_pos, rule.output_pos);
        }
    }
}
