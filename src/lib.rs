#![forbid(unsafe_code)]
//! DORA, Regulation (EU) 2022/2554 on digital operational resilience for
//! the financial sector, in application since 2025-01-17, with its
//! Implementing Regulation (EU) 2024/2956 on the register of information
//! and Delegated Regulation (EU) 2025/301 on incident reports (ADR-0072,
//! amendment 2026-12-09).
//!
//! A financial entity keeps its data available, authentic, intact and
//! confidential at rest, in use and in transit (Article 9(2)), limits access
//! to what approved functions need (Article 9(4)(c)), authenticates
//! strongly and protects its cryptographic keys (Article 9(4)(d)), patches
//! and updates (Article 9(4)(f)), detects anomalous activity (Article
//! 10(1)), backs up and restores apart from the source (Article 12(1)(a)
//! and (3)), reports a major ICT-related incident (Article 19), tests its
//! resilience (Articles 24 to 26), and keeps a register of information on
//! every contractual arrangement for an ICT service (Article 28(3)) whose
//! contract says what Article 30 lists. Whether Xmip is such a service is
//! the entity's to assess: Article 3(21) speaks of services provided on an
//! ongoing basis, which a license of software the entity runs itself may
//! not be, and the European Supervisory Authorities read the definition
//! broadly (question DORA030).
//!
//! What a node's configuration shows is probed; the entity's duties are
//! gaps closed outside Xmip, never guessed.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};
use report_safeguard::{Audited, Backup, Duty, Identified, Patched, Roles, SecondFactor};

/// DORA.
#[derive(Clone, Copy, Debug)]
pub struct Dora;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Duty {
        name: "Register of information",
        citation: "Articles 3(21) and 28(3); Implementing Regulation (EU) 2024/2956",
        says: "Where Xmip, or anyone supporting it, provides the financial entity an ICT \
               service on an ongoing basis, the arrangement belongs in the entity's register of \
               information; whether a license of software the entity runs itself is such a \
               service is the entity's to assess.",
        action: "Enter each contractual arrangement for Xmip and for anyone supporting it in \
                 the register of information, in the templates of Implementing Regulation (EU) \
                 2024/2956, and report the register yearly.",
    },
    &Duty {
        name: "Contractual provisions",
        citation: "Article 30(2) and (3)",
        says: "What a contract for an ICT service must say — where data is processed, its \
               availability and security, its return, the support and the exit — is agreed \
               between the entity and its provider, outside Xmip.",
        action: "Agree with each provider of an ICT service the provisions Article 30(2) lists, \
                 and those of Article 30(3) where it supports a critical or important function.",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Article 9(2) and (4)(d)",
    },
    &EncryptionInTransit {
        citation: "Article 9(2)",
    },
    &Roles {
        citation: "Article 9(4)(c)",
    },
    &Identified {
        citation: "Article 9(4)(c) and (d)",
    },
    &SecondFactor {
        citation: "Article 9(4)(d)",
    },
    &Patched {
        citation: "Article 9(4)(f)",
    },
    &Audited {
        name: "Anomalous activity detected",
        citation: "Article 10(1)",
    },
    &Backup {
        citation: "Article 12(1)(a) and (3)",
    },
    &Duty {
        name: "Major incidents reported",
        citation: "Article 19(1) and (4); Delegated Regulation (EU) 2025/301",
        says: "Reporting a major ICT-related incident to the competent authority — an initial \
               notification within 4 hours of classifying it and 24 hours of becoming aware of \
               it, an intermediate report within 72 hours and a final report within a month — \
               is the entity's, outside Xmip.",
        action: "Report each major ICT-related incident to the competent authority in the \
                 stages and times Article 19(4) and Delegated Regulation (EU) 2025/301 set.",
    },
    &Duty {
        name: "Resilience tested",
        citation: "Articles 24 to 26",
        says: "Xmip's own tests test Xmip, not the entity's installation. Testing the ICT \
               systems that support critical or important functions at least yearly, and a \
               threat-led penetration test every three years where the competent authority \
               identifies the entity, is the entity's, outside Xmip.",
        action: "Test the installation as part of the entity's digital operational resilience \
                 testing program, and in its threat-led penetration test where Article 26 \
                 asks one.",
    },
];

impl Regulation for Dora {
    fn name(&self) -> &'static str {
        "DORA"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2022/2554 on digital operational resilience for the financial sector, \
         DORA"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
