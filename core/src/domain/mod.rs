//! Pure domain models, strong validated input types, and typed errors.

pub mod academic;
pub mod campus;
pub mod error;
pub mod validation;

pub use academic::{AcademicEvent, CampusNotice, ClassOffering, CourseSummary};
pub use campus::CampusId;
pub use error::{ErrorClass, ErrorEnvelope, PortError};
pub use validation::{CourseQuery, NoticeLimit, TermId};
