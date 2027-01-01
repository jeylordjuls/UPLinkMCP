# UP Mindanao — Student Portal & Public WP REST

- **Campus website**: [upmin.edu.ph](https://upmin.edu.ph) (WordPress REST API live behind Cloudflare — 337 routes)
- **Student portal (linked)**: `https://student.upmin.edu.ph/index.php?go=login` (Cloudflare `403` to automated probes)

## Live Probe Status

### Public JSON REST API (`upmin.edu.ph/wp-json/`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/wp-json/` | `200 OK` | `application/json; charset=UTF-8` | 337 routes (`wp/v2`, `tribe/events/v1`, `oembed/1.0`, etc.) |
| `GET` | `/wp-json/wp/v2/posts` | `200 OK` | `application/json; charset=UTF-8` | Public campus posts & announcements |
| `GET` | `/wp-json/wp/v2/pages` | `200 OK` | `application/json; charset=UTF-8` | Public campus pages |
| `GET` | `/wp-json/tribe/events/v1/events` | Exposed | `application/json` | The Events Calendar structured events namespace |

### Public Web Pages (`upmin.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/academics/` | `200 OK` | `text/html; charset=UTF-8` | Academics overview |
| `GET` | `/students/downloads/` | `200 OK` | `text/html; charset=UTF-8` | Student forms & downloads |

### Student Portal (`student.upmin.edu.ph`)

| Method | Path | Status | Content-Type | Notes |
|---|---|---|---|---|
| `GET` | `/index.php?go=login` | `403 Forbidden` | `text/html; charset=utf-8` | Cloudflare-protected login page |

(Legacy/guessed subdomains `crs.upmin.edu.ph` and `amis.upmin.edu.ph` do not respond.)

## Notes for UPLink Adapter

- Public announcements, pages, and structured events are available via `upmin.edu.ph/wp-json/` (`wp/v2` + `tribe/events/v1`).
- Authenticated student portal workflows require browser-based inspection of `student.upmin.edu.ph` (respecting Cloudflare protections).
