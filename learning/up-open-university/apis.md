# UP Open University — MyPortal & OUR (`upou.edu.ph`)

- **Campus website**: [upou.edu.ph](https://www.upou.edu.ph/home/)
- **LMS / Student Portal**: MyPortal — [myportal.upou.edu.ph](https://myportal.upou.edu.ph/login/index.php) (Moodle)
- **Registrar site**: [registrar.upou.edu.ph](https://registrar.upou.edu.ph/) (`200 OK`, WordPress)
- **Online Application System (linked from `upou.edu.ph`)**: `http://our.upou.edu.ph/oas/`
- **Student portal link (from `registrar.upou.edu.ph`)**: `http://our.upou.edu.ph/student`
- **Public JSON REST API?**: **None observed unauthenticated.** (Moodle instances typically expose `/webservice/rest/server.php` only when Web Services + token auth are enabled by site admins.)

## Live Probe Status (Unauthenticated)

| URL | Status | Notes |
|---|---|---|
| `https://myportal.upou.edu.ph/` | `200 OK` (redirects to `/login/index.php`) | Moodle LMS |
| `https://our.upou.edu.ph/` | `200 OK` (redirects to `https://registrar.upou.edu.ph/`) | Registrar WordPress site |
| `https://registrar.upou.edu.ph/the-academic-calendar/` | Linked | Academic calendar page |
| `https://registrar.upou.edu.ph/enrollment-schedule-by-program/` | Linked | Enrollment schedule |
| `https://registrar.upou.edu.ph/course-plan-and-enrollment-guide/` | Linked | Course plan guide |

## Status & Next Steps

- Verify whether `myportal.upou.edu.ph` permits personal Moodle mobile/REST tokens or whether public WordPress REST endpoints (`/wp-json/wp/v2/*`) are enabled on `registrar.upou.edu.ph` for read-only calendars and announcements.
