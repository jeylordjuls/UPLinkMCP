# UP Diliman — CRS (`crs.upd.edu.ph`)

- **Campus website**: [upd.edu.ph](http://upd.edu.ph/)
- **Primary system**: UP Computerized Registration System (CRS) — [crs.upd.edu.ph](https://crs.upd.edu.ph/)
- **Stack observed**: Nginx (`1.31.11`), PHP server-rendered pages (jQuery 3.7.1, tablesorter, FullCalendar 1.6.1)
- **Session / CSRF cookies**: `crs_session` (`HttpOnly; SameSite=Lax`) and `crs_csrf_cookie` (`HttpOnly; SameSite=Lax; Max-Age=7200`)
- **Public JSON REST API?**: **No.** Probing `/api` returned `404 Not Found` with `Content-Type: application/json; charset=UTF-8`, indicating JSON error handling without a documented public REST API on the unauthenticated frontend.

## Public HTTP Endpoints (No Auth Required)

| Method | Path | Content-Type | Status | Notes |
|---|---|---|---|---|
| `GET` | `/` | `text/html; charset=UTF-8` | `200` | Login page + active announcements tab |
| `GET` | `/auth/index/announcements` | `text/html; charset=UTF-8` | `200` | Public announcements tab |
| `GET` | `/auth/index/events` | `text/html; charset=UTF-8` | `200` | Public events tab |
| `GET` | `/schedule/` | `text/html; charset=UTF-8` | `200` | Schedule search form + term `<select>` + A–Z index links |
| `GET` | `/schedule/<term_id>/<query>` | `text/html; charset=UTF-8` | `200` | Schedule table for term + prefix/course query (e.g. `120262/CS`, `120262/A`) |
| `GET` | `/schedule/mba` | `text/html; charset=UTF-8` | `307` | Redirects to `/` when no session/term context |
| `GET` | `/schedule/spring` | `text/html; charset=UTF-8` | `307` | Redirects to `/` when no session/term context |
| `GET` | `/course_catalog` | `text/html; charset=UTF-8` | `200` | Course catalog search form + A–Z index links |
| `GET` | `/course_catalog/index/<query>` | `text/html; charset=UTF-8` | `200` | Course catalog table matching prefix/course (e.g. `CS`, `A`–`Z`) |
| `GET` | `/acadcal_public/index/advanced/regular` | `text/html; charset=UTF-8` | `200` | FullCalendar view (also supports `mba`, `msfin`, `spring`) |
| `GET` | `/acadcal_public/index/simple/<term_id>` | `text/html; charset=UTF-8` | `200` | Simple HTML academic calendar |
| `GET` | `/acadcal_public/index/iCalendar/<term_id>` | `text/calendar; charset=utf-8` | `200` | RFC 5545 `.ics` feed (`BEGIN:VCALENDAR` / `VEVENT`) |
| `GET` | `/acadcal_public/index/TXT/<term_id>` | `text/plain; charset=utf-8` | `200` | Plain-text academic calendar |
| `GET` | `/acadcal_public/index/PDF/<term_id>` | `application/pdf` | `200` | PDF export of academic calendar |
| `GET` | `/acadcal_public/index/XLSX/<term_id>` | `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet` | `200` | Excel export of academic calendar |
| `GET` | `/about/` | `text/html; charset=UTF-8` | `200` | About CRS page |
| `GET` | `/faq` | `text/html; charset=UTF-8` | `200` | Frequently Asked Questions |
| `GET` | `/privacy_notice` | `text/html; charset=UTF-8` | `200` | Privacy notice |

### Observed `<term_id>` Format

`<term_id>` observed on `/schedule/` (`<select id="txt_term">`):

- `120252` — Second Semester AY 2025-2026
- `120254` — Midyear Term 2026
- `120261` — First Semester AY 2026-2027
- `120262` — Second Semester AY 2026-2027 (selected)
- `120264` — Midyear Term 2027

Pattern: `<calendar_type><start_year><term_code>` (e.g. `1` = regular, `2026` = AY start year, `1` = 1st sem / `2` = 2nd sem / `4` = midyear).

### Observed Query Validation (Client-Side JS)

- `/schedule/<term_id>/<query>`: `/^[a-zA-Z0-9\.\s]+$/`
- `/course_catalog/index/<query>`: `/^[a-zA-Z0-9\s\.\-]+$/`

### Parsed Response Schemas

**`/schedule/<term_id>/<query>` HTML table columns**:
1. `Class Code` (e.g. `54582`)
2. `Class` (e.g. `CS 10 THR`)
3. `Credits` (e.g. `3.0`, `0.0`)
4. `Schedule Instructor Mode of Delivery` (e.g. `TTh 8:30-10AM lec AECH Seminar Room CONCEALED F2F: fully f2f`)
5. `Remarks`
6. `Enlisting Unit : BlockBlock Remarks` (e.g. `DCS`)
7. `Available Slots / Total Slots` (e.g. `9 / 15`)
8. `Demand` (e.g. `6`)
9. `Restrictions`

**`/course_catalog/index/<query>` HTML table columns**:
1. `Course code & No.` (e.g. `CS 10`)
2. `Course Title` (e.g. `Introduction to Computing`)
3. `Course Description`
4. `Offering Unit` (e.g. `DCS`, `DCS, EEEI`)

**`/acadcal_public/index/iCalendar/<term_id>` VEVENT fields**:
- `DTSTAMP`, `UID`, `DTSTART;VALUE=DATE-TIME`, `DTEND;VALUE=DATE-TIME`, `SUMMARY`, `DESCRIPTION`, `CATEGORIES`

## Authentication Form Endpoints (Observed, Not Called)

| Method | Path | Body Fields | Notes |
|---|---|---|---|
| `POST` | `/auth/login_upmail` | `csrf_token` | Initiates Google / UP Mail OAuth login |
| `POST` | `/auth` | `csrf_token`, `txt_login`, `pwd_password` | DILNET username/password login |

### Authenticated Navigation Hints (From Inline JS)

- `GET /user/switch_acadtermtype/<value>`
- `GET /user/switch_role/<value>`

(Authenticated student modules such as Pre-enlistment, Student Registration, Grades, and Form 5 are behind login and not inspected.)

## Notes for UPLinkMCP Adapter

- Great candidate for a **read-only, zero-auth first server**: parse `/schedule/<term_id>/<query>`, `/course_catalog/index/<query>`, and `/acadcal_public/index/iCalendar/<term_id>` (iCal is already structured!).
- Cache responses politely and respect `robots.txt` / reasonable rate limits.
- Keep HTML/iCal parsing in `adapters/upd-crs/` and normalized domain models (`ClassOffering`, `Course`, `AcademicEvent`) in `uplink-core`.
