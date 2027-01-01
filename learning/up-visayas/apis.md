# UP Visayas — CRSIS (`crs.upv.edu.ph`)

- **Campus website**: [upv.edu.ph](https://www.upv.edu.ph/)
- **Primary system**: UPV Computerized Registration and Student Information System (CRSIS) — [crs.upv.edu.ph](https://crs.upv.edu.ph/)
- **Registrar site**: [our.upv.edu.ph](https://our.upv.edu.ph/) (`200 OK`)
- **LMS**: [lms.upvisayas.net](https://lms.upvisayas.net/login.php)
- **Stack observed**: Java Server Pages (`.jsp`) server-rendered web application (`ISO-8859-1` on homepage, `UTF-8` on login/document request pages)
- **Public JSON REST API?**: **None observed.**

## Public HTTP Endpoints Observed

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/` (or `/index.jsp`) | `200 OK` | `text/html;charset=ISO-8859-1` | Portal homepage with login links |
| `GET` | `/student/login.jsp` | `200 OK` | `text/html;charset=UTF-8` | Student portal login |
| `GET` | `/faculty/login.jsp` | — | — | Faculty portal login (linked from homepage) |
| `GET` | `/menuAdminFunctions.jsp` | — | — | Admin link on homepage (not probed) |
| `GET` | `/documentrequest/` | `200 OK` | `text/html;charset=UTF-8` | Document request module |
| `GET` | `/views/FAQ/faq-i.html` | — | — | FAQ (linked from homepage) |
| `GET` | `/aup.jsp`, `/privacy.jsp`, `/disclaimer.jsp`, `/copyright.jsp` | — | — | Policy pages linked from homepage |

## Status & Next Steps

- No unauthenticated schedule/course-catalog REST endpoints were found on the homepage.
- Requires deeper inspection of public links on `our.upv.edu.ph` and authenticated student session flows before designing an `adapters/upv-crsis/` adapter.
