# UP Tacloban — AMIS (`amis.uptacloban.edu.ph`) & Moodle LMS

- **Campus website**: [uptacloban.edu.ph](https://www.uptacloban.edu.ph/)
- **Primary system**: AMIS (Nuxt 3 SPA) — [amis.uptacloban.edu.ph/auth/login](https://amis.uptacloban.edu.ph/auth/login)
- **REST API base URL**: `https://api.amis.uptacloban.edu.ph/api`
- **LMS**: [lms.uptacloban.edu.ph](https://lms.uptacloban.edu.ph/login/index.php) (Moodle — Web Services REST active)
- **Secondary link**: [UPV CRSIS](https://crs.upv.edu.ph/) (linked from `uptacloban.edu.ph`)

## Live Probe Status (Unauthenticated)

| Method | Endpoint | Status | Content-Type |
|---|---|---|---|
| `GET` | `https://amis.uptacloban.edu.ph/` | `200 OK` | `text/html` |
| `GET` | `https://api.amis.uptacloban.edu.ph/api` | `403 Forbidden` | `text/html` |
| `GET` | `https://api.amis.uptacloban.edu.ph/api/contents` | `404 Not Found` | `application/json` |
| `GET` | `https://api.amis.uptacloban.edu.ph/api/auth/user` | `401 Unauthorized` | `application/json` |
| `GET` | `https://lms.uptacloban.edu.ph/login/index.php` | `200 OK` | `text/html; charset=utf-8` |
| `GET` | `https://lms.uptacloban.edu.ph/webservice/rest/server.php` | `200 OK` | `application/xml; charset=utf-8` |

## Extracted AMIS Routes (From Public Nuxt 3 Sub-Chunks)

> [!NOTE]
> Extracted statically from 189 public Nuxt 3 chunks referenced by
> `/_nuxt/CySYlwu4.js`. Authenticated and mutating routes were **not** invoked.
> UP Tacloban uses a **newer AMIS v2 route layout** (`/student/*` singular)
> compared to UPLB/UPB/UP Cebu (`/api/students/*`).

### Auth & Catalog

| Path | Category |
|---|---|
| `/auth/login` | Authentication |
| `/user/profile` | Current user profile |
| `/users/<id>/photo` | User photo |
| `/academic-catalog/curriculum-list` | Academic catalog |
| `/courses` | Courses |
| `/course-types` | Course types |
| `/curriculums` | Curriculums |
| `/curriculums/download/<id>` | Curriculum download |
| `/programs` | Academic programs |
| `/student-types` | Student types |
| `/term-modes` | Term modes |
| `/term-types` | Term types |

### Student Endpoints

| Path | Category |
|---|---|
| `/student/terms` | Enrolled terms |
| `/student/student-information` | Student profile |
| `/student/<id>/update-first-login` | First-login onboarding (mutating) |
| `/student/classes` | Class listing |
| `/student/my-classes` | Enrolled classes |
| `/student/enrollments` | Enrollments |
| `/student/enrollment/enlistment` | Enlistment (mutating) |
| `/student/enrollments/assessment` | Fee assessment |
| `/student/enrollments/form5` | Form 5 |
| `/student/grades-summary` | Grades summary |
| `/student/my-accountabilities` | Accountabilities |
| `/student/student-accountabilities` | Accountability records |
| `/student/student-loans` | Student loans |
| `/student/evaluation/scee` | SCEE evaluation |
| `/student/evaluation/set` | SET evaluation |
| `/student/scee-answers` | SCEE responses |
| `/student/set-answers` | SET responses |

### Faculty Endpoints (Sample)

- `/faculty/students/<id>` and `/faculty/students/<id>/{advisers,class-offerings,classes,enlistments,enrollment}`
- Mutating advising routes (excluded from `read_only` mode): `add-enlistment`, `change-enlistment`, `remove-enlistment`, `confirm-enlistment`, `unconfirm-enlistment`, `force-confirm-enlistment`, `cancel-force-confirm-enlistment`, `validate-enlistment`, `validate-enlistments`, `invalidate-enlistment`, `send-coi-request`.

## Notes for UPLink Adapter

- Confirmed JSON REST API (`401 application/json` on `/api/auth/user`), **plus** Moodle Web Services on `lms.uptacloban.edu.ph`.
- Note the path convention difference vs UPLB/UPB/UP Cebu (`/student/*` vs `/api/students/*`) — model it as an AMIS API version flag inside `adapters/amis/`.
