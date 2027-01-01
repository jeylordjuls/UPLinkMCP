# UP Manila — OUR Drupal 11, WP REST & SAIS

- **Campus website**: [upm.edu.ph](https://www.upm.edu.ph/) (WordPress REST API live — 654 routes)
- **Registrar site**: [our.upm.edu.ph](https://our.upm.edu.ph/) (**Drupal 11** on `lighttpd/1.4.79`; JSON:API disabled)
- **Student information system (linked)**: PeopleSoft SAIS (`https://sais.up.edu.ph/psp/ps/?cmd=login`) & `https://portal.upm.edu.ph` — both unreachable/timeout from non-campus network
- **Note**: `https://cas.upm.edu.ph/` is the **College of Arts and Sciences** WordPress site (`200 OK`), not a CAS SSO endpoint.

## Live Probe Status

### OUR Drupal 11 Public Pages (`our.upm.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/` | `200 OK` | `text/html; charset=utf-8` | OUR homepage |
| `GET` | `/acalendar` | `200 OK` | `text/html; charset=utf-8` | Academic calendar |
| `GET` | `/announcements` | `200 OK` | `text/html; charset=utf-8` | Registrar announcements |
| `GET` | `/our-events` | `200 OK` | `text/html; charset=utf-8` | OUR events |
| `GET` | `/enrollment-information` | `200 OK` | `text/html; charset=utf-8` | Enrollment instructions |
| `GET` | `/enrollment-stats` | `200 OK` | `text/html; charset=utf-8` | Enrollment statistics |
| `GET` | `/academic-information` | `200 OK` | `text/html; charset=utf-8` | Academic information |
| `GET` | `/dl-forms` | `200 OK` | `text/html; charset=utf-8` | Downloadable forms |
| `GET` | `/grad-statistics` | `403 Forbidden` | `text/html; charset=utf-8` | Restricted |
| `GET` | `/jsonapi` | `404 Not Found` | `text/html; charset=utf-8` | Drupal JSON:API not enabled |
| `GET` | `/robots.txt` | `200 OK` | `text/plain;charset=utf-8` | Robots policy |

### Main Website WordPress REST API (`www.upm.edu.ph/wp-json/`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/wp-json/` | `200 OK` | `application/json; charset=UTF-8` | 654 routes (`wp/v2`, `oembed/1.0`, `cptui/v1`, etc.) |
| `GET` | `/wp-json/wp/v2/posts` | `200 OK` | `application/json; charset=UTF-8` | Public university posts & notices |
| `GET` | `/wp-json/wp/v2/pages` | `200 OK` | `application/json; charset=UTF-8` | Public university pages |

### Unreachable Systems (Campus/VPN or Decommissioned)

- `https://sais.up.edu.ph/` — timeout / unreachable
- `https://portal.upm.edu.ph/` — timeout / unreachable
- `https://crs.upm.edu.ph/`, `https://amis.upm.edu.ph/` — unreachable

## Notes for UPLink Adapter

- Zero-auth public academic info is available via `our.upm.edu.ph` HTML pages (calendar, announcements, forms) and `www.upm.edu.ph/wp-json/wp/v2/*`.
- Student-level SAIS endpoints require verification from a network with access to `sais.up.edu.ph`.
