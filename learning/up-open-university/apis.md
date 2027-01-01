# UP Open University — MyPortal Moodle & Registrar WP REST

- **Campus website**: [upou.edu.ph](https://www.upou.edu.ph/home/) (WordPress REST API live)
- **LMS / Student Portal**: MyPortal — [myportal.upou.edu.ph](https://myportal.upou.edu.ph/login/index.php) (Moodle — Web Services REST active)
- **Registrar site**: [registrar.upou.edu.ph](https://registrar.upou.edu.ph/) (WordPress REST API live — 190 routes)
- **Online Application System**: `https://our.upou.edu.ph/oas/` (`302` → `/oas`, `200 OK`)
- **Student portal link**: `https://our.upou.edu.ph/student` (`200 OK`)

## Live Probe Status

### MyPortal Moodle REST & AJAX (`myportal.upou.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/login/index.php` | `200 OK` | `text/html; charset=utf-8` | Moodle web login |
| `GET`/`POST` | `/webservice/rest/server.php` | `200 OK` | `application/xml; charset=utf-8` | Active Moodle WS (`invalidtoken` without `wstoken`) |
| `POST` | `/login/token.php` | `200 OK` | `application/json; charset=utf-8` | Moodle token acquisition endpoint |
| `POST` | `/lib/ajax/service.php` | `200 OK` | `application/json; charset=utf-8` | Moodle AJAX service endpoint |

### Registrar WordPress REST API (`registrar.upou.edu.ph/wp-json/`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/wp-json/` | `200 OK` | `application/json; charset=UTF-8` | 190 routes (`wp/v2`, `oembed/1.0`, `redirection/v1`, `awb`) |
| `GET` | `/wp-json/wp/v2/posts` | `200 OK` | `application/json; charset=UTF-8` | Registrar announcements & enrollment notices |
| `GET` | `/wp-json/wp/v2/pages` | `200 OK` | `application/json; charset=UTF-8` | Academic calendar, enrollment schedules, guides |
| `GET` | `/wp-json/wp/v2/categories` | `200 OK` | `application/json; charset=UTF-8` | Taxonomy categories |

### Main Website WordPress REST API (`www.upou.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/wp-json/wp/v2/posts` | `200 OK` | `application/json; charset=UTF-8` | Public university posts |

### OUR Web Pages (`our.upou.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/oas/` | `200 OK` | `text/html; charset=utf-8` | Online Application System (`302` → `/oas`) |
| `GET` | `/student` | `200 OK` | `text/html; charset=utf-8` | Student portal page |

## Notes for UPLink Adapter

- Two clean JSON/REST integrations exist: **Moodle Web Services** (`adapters/moodle/` — reusable with UP Tacloban!) and **WordPress REST** (`registrar.upou.edu.ph/wp-json/wp/v2/*`) for zero-auth public calendars and notices.
