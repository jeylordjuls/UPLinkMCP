# UP Baguio — AMIS (`amis.upb.edu.ph`)

- **Campus website**: [upb.edu.ph](http://www.upb.edu.ph/)
- **Primary system**: UPB Academic Management Information System (AMIS) — [amis.upb.edu.ph](https://amis.upb.edu.ph/)
- **Frontend stack**: Nuxt.js SPA behind Nginx
- **REST API base URL**: `https://api.amis.upb.edu.ph/api`

## Live Probe Status (Unauthenticated)

| Method | Endpoint | Status | Content-Type |
|---|---|---|---|
| `GET` | `/api` | `404 Not Found` | `application/json` |
| `GET` | `/api/contents` | `200 OK` | `application/json` |
| `GET` | `/api/auth/user` | `401 Unauthorized` | `application/json` |

## Authentication Endpoints (From Public Nuxt Bundle)

| Method | Path | Notes |
|---|---|---|
| `POST` | `/api/auth/login` | Login |
| `POST` | `/api/auth/logout` | Logout |
| `GET` | `/api/auth/user` | Current authenticated user (`401` unauthenticated) |

## Public & Shared Academic REST Endpoints (From Public Nuxt Bundle)

> [!NOTE]
> Paths below were extracted statically from the public Nuxt entry bundle.
> Authenticated and mutating routes were **not** invoked.

| Method | Path | Category |
|---|---|---|
| `GET` | `/api/contents` | Public announcements/content (`200 OK` verified) |
| `GET` | `/api/course-offerings` | Class/course offerings |
| `GET` | `/api/courses` | Course catalog |
| `GET` | `/api/curriculums` | Degree curriculums |
| `GET` | `/api/degree` | Degrees |
| `GET` | `/api/programs` | Academic programs |
| `GET` | `/api/scheduled-features` | Feature window flags |
| `GET` | `/api/scheduled-features/<feature_name>` | Single feature window |
| `GET` | `/api/scheduled-feature-dates` | Feature window schedule dates |
| `GET` | `/api/student-info` | Authenticated student info |
| `GET` | `/api/student-terms` | Enrolled terms for student |
| `GET` | `/api/faculties` | Faculty listing |
| `POST` | `/api/vee-validate` | Form validation endpoint |

## Student Endpoints (From Public Nuxt Bundle)

| Method | Path |
|---|---|
| `GET` | `/api/students/student-details` |
| `GET` | `/api/students/courses` |
| `GET` | `/api/students/programs/<id>` |
| `GET` | `/api/students/grades` |
| `GET` | `/api/students/consent-of-instructors` |
| `GET` | `/api/students/departmental-consent` |
| `GET` | `/api/students/ocs-consent` |
| `GET` | `/api/students/student-ocs-proof/pdf/<id>` |
| `GET` | `/api/students/prerogative-enrollments` |
| `GET` | `/api/students/coursework-list` |
| `GET` | `/api/students/plan-of-courseworks` |
| `GET` | `/api/students/plan-of-coursework-requests` |
| `GET` | `/api/students/student-coursework-related-data` |
| `GET` | `/api/students/masrequest` |
| `GET` | `/api/students/mastxns` |

## Differences vs UPLB AMIS

- Slightly older/smaller bundle (83 axios call sites vs 102 on UPLB): no `/api/get-active-term`, `/api/grade-types`, `/api/teaching-models`, `/api/students/overall-gwa`, `/api/students/billing-summary`, `/api/students/enlistments`, or `/api/students/generate-form-5/` observed in the entry bundle.
- Also includes `GET /api/students/programs/<id>`.
- Admin/super-admin routes (`/api/admins/*`, `/api/super_admins/*`) omitted as out of scope.

## Notes for UPLinkMCP Adapter

- Use the shared `adapters/amis/` crate with campus capability flags so optional endpoints (e.g. `overall-gwa`, `billing-summary`) are gated per campus.
