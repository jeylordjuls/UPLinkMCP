# UP Los Baños — AMIS (`amis.uplb.edu.ph`)

- **Campus website**: [uplb.edu.ph](http://www.uplb.edu.ph/)
- **Primary system**: UPLB Academic Management Information System (AMIS) v`5.5.6` — [amis.uplb.edu.ph](https://amis.uplb.edu.ph/)
- **Frontend stack**: Nuxt.js SPA behind Cloudflare
- **REST API base URL**: `https://api-amis.uplb.edu.ph/api`
- **External reference APIs used by frontend**: Philippine Standard Geographic Code (`https://psgc.gitlab.io/api/{provinces,cities-municipalities,barangays}`)

## Live Probe Status (Unauthenticated)

| Method | Endpoint | Status | Content-Type |
|---|---|---|---|
| `GET` | `/api/contents` | `200 OK` | `application/json` |
| `GET` | `/api/get-active-term` | `401 Unauthorized` | `application/json` |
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
| `GET` | `/api/get-active-term` | Active academic term (`401` unauthenticated) |
| `GET` | `/api/course-offerings` | Class/course offerings |
| `GET` | `/api/courses` | Course catalog |
| `GET` | `/api/curriculums` | Degree curriculums |
| `GET` | `/api/degree` | Degrees |
| `GET` | `/api/programs` | Academic programs |
| `GET` | `/api/grade-types` | Grade scale/types |
| `GET` | `/api/teaching-models` | Delivery/teaching modes |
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
| `GET` | `/api/students/enlistments` |
| `GET` | `/api/students/grades` |
| `GET` | `/api/students/overall-gwa` |
| `GET` | `/api/students/billing-summary` |
| `GET` | `/api/students/preview-unofficial-fees/<id>` |
| `GET` | `/api/students/generate-form-5/<term_id>` |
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
| `GET` | `/api/students/requested-mentors` |

## Faculty & User Endpoints (From Public Nuxt Bundle)

- **Faculty**: `GET /api/faculties/get-classes`, `GET /api/faculties/complete-set-results`, `GET|PUT /api/faculties/consent-of-instructors`, `GET|PUT /api/faculties/enlistment-requests`, `GET|PUT /api/faculties/plan-of-coursework-requests`, `GET|PUT /api/faculties/prerogative-enrollments`, `GET /api/faculties/mas-approved`, `GET /api/faculties/masrequest`, `GET|POST /api/faculties/mastxns`, `GET /api/faculties/requested-mentors`
- **User profile**: `GET /api/users/<id>`, `PUT /api/users/update-profile-info/<id>`, `PUT /api/users/update-additional-info/<id>`, `PUT /api/users/update-address-contact/<id>`, `PUT /api/users/update-student-id-info/<id>`
- **Admin/super-admin**: 41+ additional `/api/admins/*` and `/api/super_admins/*` routes exist in the bundle (omitted here; out of scope for student-facing MCP tools).

## Notes for UPLinkMCP Adapter

- Shares the AMIS REST contract with **UP Baguio**, **UP Cebu**, and **UP Tacloban** — implement once in a reusable `adapters/amis/` crate parameterized by `base_url`.
- `read_only` mode must disable all `POST`/`PUT`/`DELETE` routes (enlistment, consent, profile updates, etc.).
