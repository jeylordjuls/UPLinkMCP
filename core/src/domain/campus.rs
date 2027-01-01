//! Canonical University of the Philippines campus identifiers.

use serde::{Deserialize, Serialize};

/// Every UP campus mapped by UPLink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CampusId {
    UpDiliman,
    UpLosBanos,
    UpBaguio,
    UpCebu,
    UpTacloban,
    UpVisayas,
    UpManila,
    UpOpenUniversity,
    UpMindanao,
}

impl CampusId {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::UpDiliman => "up-diliman",
            Self::UpLosBanos => "up-los-banos",
            Self::UpBaguio => "up-baguio",
            Self::UpCebu => "up-cebu",
            Self::UpTacloban => "up-tacloban",
            Self::UpVisayas => "up-visayas",
            Self::UpManila => "up-manila",
            Self::UpOpenUniversity => "up-open-university",
            Self::UpMindanao => "up-mindanao",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::UpDiliman => "UP Diliman",
            Self::UpLosBanos => "UP Los Baños",
            Self::UpBaguio => "UP Baguio",
            Self::UpCebu => "UP Cebu",
            Self::UpTacloban => "UP Tacloban",
            Self::UpVisayas => "UP Visayas",
            Self::UpManila => "UP Manila",
            Self::UpOpenUniversity => "UP Open University",
            Self::UpMindanao => "UP Mindanao",
        }
    }
}
