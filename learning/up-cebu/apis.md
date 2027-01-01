# UP Cebu — AMIS (`amis.upcebu.edu.ph`)

- **Campus website**: [upcebu.edu.ph](http://upcebu.edu.ph/)
- **Primary system**: UP Cebu Academic Management Information System (AMIS) v`2.1.1` — [amis.upcebu.edu.ph](https://amis.upcebu.edu.ph/)
- **Registrar site**: [our.upcebu.edu.ph](https://our.upcebu.edu.ph/) (`200 OK`)
- **Frontend stack**: Nuxt.js SPA behind Cloudflare
- **REST API base URL**: `https://api-amis.upcebu.edu.ph/api`
- **External reference APIs used by frontend**: Philippine Standard Geographic Code (`https://psgc.gitlab.io/api/{provinces,cities-municipalities,barangays}`)

## Live Probe Status (Unauthenticated)

| Method | Endpoint | Status | Content-Type |
|---|---|---|---|
| `GET` | `/api` | `403 Forbidden` | `application/json` |
| `GET` | `/api/contents` | `403 Forbidden` | `application/json` |
| `GET` | `/api/get-active-term` | `403 Forbidden` | `application/json` |
| `GET` | `/api/auth/user` | `403 Forbidden` | `application/json` |

(All unauthenticated API probes returned `403` JSON — stricter origin/Cloudflare/auth gating than UPLB and UPB.)

## Authentication Endpoints (From Public Nuxt Bundle)

| Method | Path | Notes |
|---|---|---|
| `POST` | `/api/auth/login` | Login |
| `POST` | `/api/auth/logout` | Logout |
| `GET` | `/api/auth/user` | Current authenticated user |

## Public & Shared Academic REST Endpoints (From Public Nuxt Bundle)

> [!NOTE]
> Paths below were extracted statically from the public Nuxt entry bundle.
> Authenticated and mutating routes were **not** invoked.

| Method | Path | Category |
|---|---|---|
| `GET` | `/api/contents` | Announcements/content |
| `GET` | `/api/get-active-term` | Active academic term |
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
| `GET` | `/api/students/upscee/courses` |
| `GET` | `/api/students/upscee/questions` |

## Campus-Specific Notes

- Includes **UPSCEE** endpoints (`/api/students/upscee/*`, `/api/admins/upscee/*`) not seen in UPLB/UPB.
- Shares the core AMIS REST contract with UPLB, UPB, and UP Tacloban; admin/super-admin routes (42+) omitted as out of scope.
- `our.upcebu.edu.ph` also links to UP Visayas CRSIS PDF forms for cross-registration.
