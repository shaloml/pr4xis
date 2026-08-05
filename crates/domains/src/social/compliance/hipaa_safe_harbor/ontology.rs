//! HIPAA Safe Harbor — the 18 identifier categories of the de-identification
//! standard, classified by *detection tractability*.
//!
//! This ontology does **not** claim to de-identify text. It encodes a more
//! honest and more useful thing: for each of the 18 Safe Harbor identifier
//! categories, *what kind of problem detecting it is*, and therefore *where the
//! residual re-identification risk lives*. That classification is the whole
//! point — it is what a black-box de-identification engine cannot tell you.
//!
//! The trichotomy the axioms below witness:
//!
//! - **Format-bound** (SSN, phone, email, URL, IP, account/record numbers, …) —
//!   defined by structure. A deterministic grammar recognises 100% of what
//!   matches the format, with a proof. Residual risk within the format scope is
//!   none. This is where an axiomatic engine is genuinely strong.
//! - **Open-class** (names, geographic subdivisions) — defined by open-ended
//!   world vocabulary, not by structure. Layered detection plus a fail-closed
//!   fallback narrows the gap; it does not close it. Residual risk is *bounded*,
//!   not eliminated.
//! - **Statistical / contextual** (category R, "any other unique identifying
//!   characteristic") — the regulator left this category open on purpose.
//!   Uniqueness is a property of a *population*, not of a sentence, so it is
//!   inductive, not deductive. Residual risk here is *irreducible* by any finite
//!   ontology; it belongs to the Expert Determination method, where the residual
//!   risk is *quantified*, not proven away.
//!
//! # Literature
//!
//! - **US HHS (2013)** *HIPAA Privacy Rule*, 45 CFR 164.514(b)(2) — the Safe
//!   Harbor de-identification standard and its 18 identifier categories.
//! - **US HHS (2012)** *Guidance Regarding Methods for De-identification of
//!   Protected Health Information* — Safe Harbor vs Expert Determination.
//! - **Sweeney (2002)** "k-anonymity: a model for protecting privacy",
//!   *IJUFKS* 10(5):557-570 — why unique combinations of quasi-identifiers
//!   re-identify; the statistical nature of category R.
//! - **El Emam & Malin (2015)** "Concepts and Methods for De-identifying
//!   Clinical Trial Data" — residual re-identification risk as a measured,
//!   population-relative quantity.

use pr4xis::ontology::{Axiom, Ontology, Quality};

pr4xis::ontology! {
    name: "HipaaSafeHarbor",
    source: "US HHS (2013) HIPAA Privacy Rule, 45 CFR 164.514(b)(2) — Safe Harbor de-identification standard, 18 identifier categories; US HHS (2012) Guidance Regarding Methods for De-identification of Protected Health Information; Sweeney (2002) k-anonymity, IJUFKS 10(5):557-570",

    concepts: [
        // === The 18 Safe Harbor identifier categories (45 CFR 164.514(b)(2)(i) A–R) ===
        Name,                          // A
        GeographicSubdivision,         // B — smaller than a state
        Date,                          // C — dates tied to the individual; ages > 89
        TelephoneNumber,               // D
        FaxNumber,                     // E
        EmailAddress,                  // F
        SocialSecurityNumber,          // G
        MedicalRecordNumber,           // H
        HealthPlanBeneficiaryNumber,   // I
        AccountNumber,                 // J
        CertificateLicenseNumber,      // K
        VehicleIdentifier,             // L — incl. license plate
        DeviceIdentifier,              // M — incl. serial numbers
        WebUrl,                        // N
        IpAddress,                     // O
        BiometricIdentifier,           // P — finger / voice prints
        FullFacePhoto,                 // Q — and comparable images
        OtherUniqueIdentifier,         // R — the open catch-all

        // === Detection-tractability classes (the analytic core) ===
        DetectionTractability,
        FormatBound,
        OpenClass,
        Perceptual,
        Contextual,

        // === Grouping ===
        SafeHarborIdentifier,

        // === Filter pipeline stages (the architecture spine) ===
        IngestText,
        LayeredDetection,
        TypeClassification,
        GapDetection,
        FailClosedDecision,
        ContextualRiskQuantification,
        Redaction,
        AuditProof,
    ],

    labels: {
        Name: ("en", "Name",
            "45 CFR 164.514(b)(2)(i)(A): names of the individual, relatives, employers, household members. Open-class."),
        GeographicSubdivision: ("en", "Geographic subdivision",
            "(B): all geographic subdivisions smaller than a state — street, city, county, precinct, ZIP (except the first three digits under conditions). Open-class."),
        Date: ("en", "Date",
            "(C): all date elements (except year) tied to the individual, and all ages over 89. Largely format-bound."),
        TelephoneNumber: ("en", "Telephone number", "(D): telephone numbers. Format-bound."),
        FaxNumber: ("en", "Fax number", "(E): fax numbers. Format-bound."),
        EmailAddress: ("en", "Email address", "(F): electronic mail addresses. Format-bound."),
        SocialSecurityNumber: ("en", "Social security number", "(G): social security numbers. Format-bound."),
        MedicalRecordNumber: ("en", "Medical record number", "(H): medical record numbers. Format-bound (institution-specific)."),
        HealthPlanBeneficiaryNumber: ("en", "Health plan beneficiary number", "(I): health plan beneficiary numbers. Format-bound."),
        AccountNumber: ("en", "Account number", "(J): account numbers. Format-bound."),
        CertificateLicenseNumber: ("en", "Certificate or license number", "(K): certificate and license numbers. Format-bound."),
        VehicleIdentifier: ("en", "Vehicle identifier", "(L): vehicle identifiers and serial numbers, including license plate numbers. Format-bound."),
        DeviceIdentifier: ("en", "Device identifier", "(M): device identifiers and serial numbers. Format-bound."),
        WebUrl: ("en", "Web URL", "(N): web universal resource locators. Format-bound."),
        IpAddress: ("en", "IP address", "(O): internet protocol addresses. Format-bound."),
        BiometricIdentifier: ("en", "Biometric identifier", "(P): biometric identifiers, including finger and voice prints. Perceptual — not present in text."),
        FullFacePhoto: ("en", "Full-face photograph", "(Q): full-face photographs and comparable images. Perceptual — not present in text."),
        OtherUniqueIdentifier: ("en", "Other unique identifier",
            "(R): any other unique identifying number, characteristic, or code. Deliberately open; statistical / contextual."),

        DetectionTractability: ("en", "Detection tractability",
            "Abstract category: what kind of problem detecting an identifier is."),
        FormatBound: ("en", "Format-bound",
            "Defined by structure; a deterministic grammar recognises it with a proof. Residual risk within scope: none."),
        OpenClass: ("en", "Open-class",
            "Defined by open-ended world vocabulary. Layered detection plus fail-closed fallback bounds the gap but does not close it."),
        Perceptual: ("en", "Perceptual",
            "Carried by an image or signal, not by text. A text pipeline handles it only by blocking the whole non-text payload."),
        Contextual: ("en", "Contextual / statistical",
            "Uniqueness is a property of a population, not of a sentence. Inductive, not deductive. Residual risk is irreducible by a finite ontology."),

        SafeHarborIdentifier: ("en", "Safe Harbor identifier",
            "One of the 18 identifier categories that Safe Harbor requires removed (45 CFR 164.514(b)(2)(i))."),

        IngestText: ("en", "Ingest text", "Stage 1: receive the candidate text or payload."),
        LayeredDetection: ("en", "Layered detection", "Stage 2: an ensemble of detectors (format grammars, gazetteers, NER) marks candidate spans. Recall-maximising union."),
        TypeClassification: ("en", "Type classification", "Stage 3: a law-checked functor maps each marked span to one of the 18 categories."),
        GapDetection: ("en", "Gap detection", "Stage 4: the adjunction unit/counit surfaces spans that do not map cleanly to any category — the fail-closed signal."),
        FailClosedDecision: ("en", "Fail-closed decision", "Stage 5: grounded identifier -> redact; abstained or unmapped -> block. Honest abstention inverted from pass to block."),
        ContextualRiskQuantification: ("en", "Contextual risk quantification", "Stage 6: for category R, a statistical component estimates population uniqueness and quantifies residual risk (Expert Determination territory)."),
        Redaction: ("en", "Redaction", "Stage 7: remove or mask the confirmed identifiers."),
        AuditProof: ("en", "Audit proof", "Stage 8: emit the per-decision proof path and the residual-risk map."),
    },

    is_a: [
        // All 18 are Safe Harbor identifiers.
        (Name, SafeHarborIdentifier),
        (GeographicSubdivision, SafeHarborIdentifier),
        (Date, SafeHarborIdentifier),
        (TelephoneNumber, SafeHarborIdentifier),
        (FaxNumber, SafeHarborIdentifier),
        (EmailAddress, SafeHarborIdentifier),
        (SocialSecurityNumber, SafeHarborIdentifier),
        (MedicalRecordNumber, SafeHarborIdentifier),
        (HealthPlanBeneficiaryNumber, SafeHarborIdentifier),
        (AccountNumber, SafeHarborIdentifier),
        (CertificateLicenseNumber, SafeHarborIdentifier),
        (VehicleIdentifier, SafeHarborIdentifier),
        (DeviceIdentifier, SafeHarborIdentifier),
        (WebUrl, SafeHarborIdentifier),
        (IpAddress, SafeHarborIdentifier),
        (BiometricIdentifier, SafeHarborIdentifier),
        (FullFacePhoto, SafeHarborIdentifier),
        (OtherUniqueIdentifier, SafeHarborIdentifier),

        // Tractability classes.
        (FormatBound, DetectionTractability),
        (OpenClass, DetectionTractability),
        (Perceptual, DetectionTractability),
        (Contextual, DetectionTractability),

        // Each identifier's tractability class.
        (Date, FormatBound),
        (TelephoneNumber, FormatBound),
        (FaxNumber, FormatBound),
        (EmailAddress, FormatBound),
        (SocialSecurityNumber, FormatBound),
        (MedicalRecordNumber, FormatBound),
        (HealthPlanBeneficiaryNumber, FormatBound),
        (AccountNumber, FormatBound),
        (CertificateLicenseNumber, FormatBound),
        (VehicleIdentifier, FormatBound),
        (DeviceIdentifier, FormatBound),
        (WebUrl, FormatBound),
        (IpAddress, FormatBound),
        (Name, OpenClass),
        (GeographicSubdivision, OpenClass),
        (BiometricIdentifier, Perceptual),
        (FullFacePhoto, Perceptual),
        (OtherUniqueIdentifier, Contextual),
    ],

    causes: [
        // The filter pipeline, as a causal chain of stages.
        (IngestText, LayeredDetection),
        (LayeredDetection, TypeClassification),
        (TypeClassification, GapDetection),
        (GapDetection, FailClosedDecision),
        (FailClosedDecision, ContextualRiskQuantification),
        (ContextualRiskQuantification, Redaction),
        (Redaction, AuditProof),
    ],

    opposes: [
        // The central tension: deterministic/closed vs statistical/open.
        // An axiomatic engine owns the first pole and cannot own the second.
        (FormatBound, Contextual),
        (Contextual, FormatBound),
    ],
}

/// How tractable is *detecting* this identifier in text?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TractabilityClass {
    /// Recognised by a deterministic grammar, with a proof. Format-bound.
    Deterministic,
    /// Open-class; a fail-closed over-approximation bounds the miss rate.
    Heuristic,
    /// Carried by image/signal, not text; handled by blocking the payload.
    Perceptual,
    /// Population-relative uniqueness; inductive, not deductive.
    Statistical,
}

/// Where does the residual re-identification risk live for this identifier?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiskLevel {
    /// No residual within the format's scope (the pattern is well-specified).
    NoneWithinScope,
    /// Narrowed by layering and fail-closed, but not eliminated.
    Bounded,
    /// Not closable by any finite ontology; belongs to Expert Determination.
    Irreducible,
}

/// Quality: the detection-tractability class of each identifier category.
#[derive(Debug, Clone)]
pub struct Tractability;

impl Quality for Tractability {
    type Individual = HipaaSafeHarborConcept;
    type Value = TractabilityClass;

    fn get(&self, c: &HipaaSafeHarborConcept) -> Option<TractabilityClass> {
        use HipaaSafeHarborConcept as C;
        use TractabilityClass as T;
        match c {
            C::Date
            | C::TelephoneNumber
            | C::FaxNumber
            | C::EmailAddress
            | C::SocialSecurityNumber
            | C::MedicalRecordNumber
            | C::HealthPlanBeneficiaryNumber
            | C::AccountNumber
            | C::CertificateLicenseNumber
            | C::VehicleIdentifier
            | C::DeviceIdentifier
            | C::WebUrl
            | C::IpAddress => Some(T::Deterministic),
            C::Name | C::GeographicSubdivision => Some(T::Heuristic),
            C::BiometricIdentifier | C::FullFacePhoto => Some(T::Perceptual),
            C::OtherUniqueIdentifier => Some(T::Statistical),
            _ => None,
        }
    }
}

/// Quality: where the residual risk lives for each identifier category.
#[derive(Debug, Clone)]
pub struct ResidualRisk;

impl Quality for ResidualRisk {
    type Individual = HipaaSafeHarborConcept;
    type Value = RiskLevel;

    fn get(&self, c: &HipaaSafeHarborConcept) -> Option<RiskLevel> {
        use HipaaSafeHarborConcept as C;
        use RiskLevel as R;
        match c {
            C::Date
            | C::TelephoneNumber
            | C::FaxNumber
            | C::EmailAddress
            | C::SocialSecurityNumber
            | C::MedicalRecordNumber
            | C::HealthPlanBeneficiaryNumber
            | C::AccountNumber
            | C::CertificateLicenseNumber
            | C::VehicleIdentifier
            | C::DeviceIdentifier
            | C::WebUrl
            | C::IpAddress => Some(R::NoneWithinScope),
            C::Name | C::GeographicSubdivision | C::BiometricIdentifier | C::FullFacePhoto => {
                Some(R::Bounded)
            }
            C::OtherUniqueIdentifier => Some(R::Irreducible),
            _ => None,
        }
    }
}

impl Ontology for HipaaSafeHarborOntology {
    type Cat = HipaaSafeHarborCategory;
    type Qual = Tractability;

    fn axioms() -> Vec<Box<dyn Axiom>> {
        let mut axioms = pr4xis::ontology::reasoning::structural_axioms_for::<Self::Cat>();
        axioms.push(Box::new(FormatBoundIdentifiersAreDeterministic));
        axioms.push(Box::new(OpenClassIsHeuristicBounded));
        axioms.push(Box::new(CatchAllIsStatisticalIrreducible));
        axioms
    }
}

// ---------------------------------------------------------------------------
// Domain axioms — the honest trichotomy, machine-checked.
// ---------------------------------------------------------------------------

/// Format-bound identifiers are deterministically detectable with no residual
/// risk within their format scope. This is the part an axiomatic engine owns.
pub struct FormatBoundIdentifiersAreDeterministic;

impl Axiom for FormatBoundIdentifiersAreDeterministic {
    fn verify(&self) -> pr4xis::logic::proof::Verdict {
        use HipaaSafeHarborConcept as C;
        use pr4xis::logic::proof::{SimpleCounterexample, SimpleProof};
        if Tractability.get(&C::SocialSecurityNumber) == Some(TractabilityClass::Deterministic)
            && ResidualRisk.get(&C::SocialSecurityNumber) == Some(RiskLevel::NoneWithinScope)
        {
            Ok(Box::new(SimpleProof::new(self.meta())))
        } else {
            Err(Box::new(SimpleCounterexample::new(self.meta())))
        }
    }

    pr4xis::axiom_meta!(
        "FormatBoundIdentifiersAreDeterministic",
        "Format-bound identifiers (e.g. SSN) are deterministically detectable with no residual risk within format scope",
        "US HHS (2013) HIPAA Privacy Rule, 45 CFR 164.514(b)(2)(i)"
    );
}

pr4xis::register_axiom!(
    FormatBoundIdentifiersAreDeterministic,
    "US HHS (2013) HIPAA Privacy Rule, 45 CFR 164.514(b)(2)(i)"
);

/// Open-class identifiers (names, places) are only heuristically detectable;
/// fail-closed over-approximation bounds the residual risk without eliminating it.
pub struct OpenClassIsHeuristicBounded;

impl Axiom for OpenClassIsHeuristicBounded {
    fn verify(&self) -> pr4xis::logic::proof::Verdict {
        use HipaaSafeHarborConcept as C;
        use pr4xis::logic::proof::{SimpleCounterexample, SimpleProof};
        if Tractability.get(&C::Name) == Some(TractabilityClass::Heuristic)
            && ResidualRisk.get(&C::Name) == Some(RiskLevel::Bounded)
        {
            Ok(Box::new(SimpleProof::new(self.meta())))
        } else {
            Err(Box::new(SimpleCounterexample::new(self.meta())))
        }
    }

    pr4xis::axiom_meta!(
        "OpenClassIsHeuristicBounded",
        "Open-class identifiers (names, places) are heuristically detectable; fail-closed bounds but does not eliminate residual risk",
        "Sweeney (2002) k-anonymity, IJUFKS 10(5):557-570"
    );
}

pr4xis::register_axiom!(
    OpenClassIsHeuristicBounded,
    "Sweeney (2002) k-anonymity, IJUFKS 10(5):557-570"
);

/// Category R ("any other unique identifying characteristic") is statistical and
/// its residual risk is irreducible by any finite ontology. This is the honest
/// core: no amount of ontology authoring closes an intentionally open category.
pub struct CatchAllIsStatisticalIrreducible;

impl Axiom for CatchAllIsStatisticalIrreducible {
    fn verify(&self) -> pr4xis::logic::proof::Verdict {
        use HipaaSafeHarborConcept as C;
        use pr4xis::logic::proof::{SimpleCounterexample, SimpleProof};
        if Tractability.get(&C::OtherUniqueIdentifier) == Some(TractabilityClass::Statistical)
            && ResidualRisk.get(&C::OtherUniqueIdentifier) == Some(RiskLevel::Irreducible)
        {
            Ok(Box::new(SimpleProof::new(self.meta())))
        } else {
            Err(Box::new(SimpleCounterexample::new(self.meta())))
        }
    }

    pr4xis::axiom_meta!(
        "CatchAllIsStatisticalIrreducible",
        "Category R is statistical and population-relative; its residual risk is irreducible by a finite ontology and belongs to Expert Determination",
        "US HHS (2012) Guidance Regarding Methods for De-identification of Protected Health Information"
    );
}

pr4xis::register_axiom!(
    CatchAllIsStatisticalIrreducible,
    "US HHS (2012) Guidance Regarding Methods for De-identification of Protected Health Information"
);

#[cfg(test)]
mod tests {
    use super::*;
    use pr4xis::category::laws::assert_category_laws;
    use pr4xis::category::{Arrow, Category, FinitelyGenerated};
    use proptest::prelude::*;

    #[pr4xis::praxis_value(Deterministic)]
    #[test]
    fn category_laws() {
        assert_category_laws::<HipaaSafeHarborCategory>();
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn ontology_validates() {
        HipaaSafeHarborOntology::validate()
            .unwrap_or_else(|c| panic!("validation failed: {}", c.meta().description.as_str()));
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn all_eighteen_are_safe_harbor_identifiers() {
        use HipaaSafeHarborConcept as C;
        let sub: Vec<_> = HipaaSafeHarborCategory::morphisms()
            .iter()
            .filter(|m| m.kind() == HipaaSafeHarborRelationKind::Subsumption)
            .map(|m| (m.source(), m.target()))
            .collect();
        for id in [
            C::Name,
            C::GeographicSubdivision,
            C::Date,
            C::TelephoneNumber,
            C::FaxNumber,
            C::EmailAddress,
            C::SocialSecurityNumber,
            C::MedicalRecordNumber,
            C::HealthPlanBeneficiaryNumber,
            C::AccountNumber,
            C::CertificateLicenseNumber,
            C::VehicleIdentifier,
            C::DeviceIdentifier,
            C::WebUrl,
            C::IpAddress,
            C::BiometricIdentifier,
            C::FullFacePhoto,
            C::OtherUniqueIdentifier,
        ] {
            assert!(
                sub.contains(&(id, C::SafeHarborIdentifier)),
                "{id:?} is not classified as a Safe Harbor identifier"
            );
        }
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn pipeline_runs_ingest_to_audit() {
        use HipaaSafeHarborConcept as C;
        let caus: Vec<_> = HipaaSafeHarborCategory::morphisms()
            .iter()
            .filter(|m| m.kind() == HipaaSafeHarborRelationKind::Causation)
            .map(|m| (m.source(), m.target()))
            .collect();
        assert!(caus.contains(&(C::IngestText, C::LayeredDetection)));
        assert!(caus.contains(&(C::FailClosedDecision, C::ContextualRiskQuantification)));
        assert!(caus.contains(&(C::Redaction, C::AuditProof)));
    }

    #[pr4xis::praxis_value(Honest)]
    #[test]
    fn catch_all_residual_is_irreducible() {
        // The honest core: category R cannot be closed by a finite ontology.
        assert_eq!(
            ResidualRisk.get(&HipaaSafeHarborConcept::OtherUniqueIdentifier),
            Some(RiskLevel::Irreducible)
        );
    }

    #[pr4xis::praxis_value(Verifiable)]
    #[test]
    fn all_axioms_hold() {
        for axiom in HipaaSafeHarborOntology::axioms() {
            if let Err(c) = axiom.verify() {
                panic!(
                    "axiom failed: {} - {}",
                    c.meta().name.as_str(),
                    c.meta().description.as_str()
                );
            }
        }
    }

    fn arb_concept() -> impl Strategy<Value = HipaaSafeHarborConcept> {
        proptest::sample::select(HipaaSafeHarborConcept::variants())
    }

    proptest! {
        #[test]
        fn prop_tractability_total_on_identifiers(c in arb_concept()) {
            use HipaaSafeHarborConcept as C;
            let is_identifier = matches!(c,
                C::Name | C::GeographicSubdivision | C::Date | C::TelephoneNumber
                | C::FaxNumber | C::EmailAddress | C::SocialSecurityNumber
                | C::MedicalRecordNumber | C::HealthPlanBeneficiaryNumber
                | C::AccountNumber | C::CertificateLicenseNumber | C::VehicleIdentifier
                | C::DeviceIdentifier | C::WebUrl | C::IpAddress
                | C::BiometricIdentifier | C::FullFacePhoto | C::OtherUniqueIdentifier);
            // Every one of the 18 has a tractability class; nothing else does.
            prop_assert_eq!(Tractability.get(&c).is_some(), is_identifier);
            // Tractability and residual risk are defined on exactly the same set.
            prop_assert_eq!(Tractability.get(&c).is_some(), ResidualRisk.get(&c).is_some());
        }

        #[test]
        fn prop_structural_axioms_hold(_seed in any::<u32>()) {
            for axiom in HipaaSafeHarborOntology::axioms() {
                if let Err(c) = axiom.verify() {
                    prop_assert!(false, "axiom failed: {}", c.meta().name.as_str());
                }
            }
        }
    }

    pr4xis::register_praxis_value!(prop_tractability_total_on_identifiers, Verifiable);
    pr4xis::register_praxis_value!(prop_structural_axioms_hold, Verifiable);
}
