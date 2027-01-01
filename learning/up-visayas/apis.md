# UP Visayas — CRSIS (`crs.upv.edu.ph`) & Public WP REST

- **Campus website**: [upv.edu.ph](https://www.upv.edu.ph/) (WordPress REST API live — 218 routes)
- **Primary system**: UPV Computerized Registration and Student Information System (CRSIS) — [crs.upv.edu.ph](https://crs.upv.edu.ph/)
- **Document request system**: [oadrts.upv.edu.ph](https://oadrts.upv.edu.ph/) (mirrored at `crs.upv.edu.ph/documentrequest/`)
- **Registrar site**: [our.upv.edu.ph](https://our.upv.edu.ph/) (`200 OK`, no `/wp-json/`)
- **LMS**: [lms.upvisayas.net](https://lms.upvisayas.net/login.php) (Moodle-style login form `login/index.php`)

## Live Probe Status

### UPV CRSIS (`crs.upv.edu.ph`, JSP Server-Rendered)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/` (or `/index.jsp`) | `200 OK` | `text/html;charset=ISO-8859-1` | Portal homepage |
| `GET` | `/student/login.jsp` | `200 OK` | `text/html;charset=UTF-8` | Student login form → `POST ./loginAuthenticate.jsp` |
| `GET` | `/faculty/login.jsp` | `200 OK` | `text/html;charset=ISO-8859-1` | Faculty login form → `POST ./loginAuthenticate.jsp` |
| `GET` | `/documentrequest/` | `200 OK` | `text/html;charset=UTF-8` | Document request module (same at `oadrts.upv.edu.ph/`) |
| `GET` | `/documentrequest/documentRequest.jsp` | Linked | `text/html` | Submit document request |
| `GET` | `/documentrequest/trackDocument.jsp` | Linked | `text/html` | Track document request |
| `GET` | `/views/FAQ/faq-i.html` | `200 OK` | `text/html` | CRSIS FAQ |

### Public JSON REST API (`www.upv.edu.ph/wp-json/`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/wp-json/` | `200 OK` | `application/json` | 218 routes (`wp/v2`, `tribe/events/v1`, `oembed/1.0`, etc.) |
| `GET` | `/wp-json/wp/v2/posts` | `200 OK` | `application/json` | Public university announcements & news |
| `GET` | `/wp-json/tribe/events/v1/events` | Exposed | `application/json` | The Events Calendar structured events namespace |

### LMS (`lms.upvisayas.net`)

| Method | Path | Status | Notes |
|---|---|---|---|
| `GET` | `/login.php` | `200 OK` | Login form action `login/index.php` |

## Notes for UPLink Adapter

- CRSIS itself has no public JSON REST API; authenticated flows use JSP form login (`./loginAuthenticate.jsp`).
- Public news and campus events are already accessible as structured JSON via `www.upv.edu.ph/wp-json/`.
