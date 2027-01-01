# UP Campuses & Academic System API Research

Research notes on the University of the Philippines (UP) campuses listed on
[`up.edu.ph/constituent-universities/`](https://up.edu.ph/constituent-universities/)
and the public or frontend-exposed HTTP/REST endpoints observed for each
campus's student/academic information system.

> [!NOTE]
> All findings come from read-only inspection of public web pages and public
> frontend bundles (`2027-01-01`). No authenticated, mutating, or admin
> endpoints were called. No credentials, session cookies, or student PII are
> stored here.

## Campus Summary

| Campus | Folder | Primary System | API / Backend Style |
|---|---|---|---|
| UP Diliman | [`up-diliman/`](up-diliman/apis.md) | UP CRS (`crs.upd.edu.ph`) | Server-rendered HTML + iCal/TXT/PDF/XLSX exports (no public JSON REST API) |
| UP Los Baños | [`up-los-banos/`](up-los-banos/apis.md) | UPLB AMIS v5.5.6 (`amis.uplb.edu.ph`) | JSON REST API (`api-amis.uplb.edu.ph/api`) |
| UP Manila | [`up-manila/`](up-manila/apis.md) | SAIS (`sais.up.edu.ph`) + `portal.upm.edu.ph` | PeopleSoft (unreachable during probe); OUR site live |
| UP Visayas | [`up-visayas/`](up-visayas/apis.md) | UPV CRSIS (`crs.upv.edu.ph`) | JSP server-rendered web app (no public JSON REST API observed) |
| UP Open University | [`up-open-university/`](up-open-university/apis.md) | MyPortal (`myportal.upou.edu.ph`) | Moodle LMS + WordPress OUR site |
| UP Mindanao | [`up-mindanao/`](up-mindanao/apis.md) | Student Portal (`student.upmin.edu.ph`) | PHP portal (403 to direct probe) |
| UP Baguio | [`up-baguio/`](up-baguio/apis.md) | UPB AMIS (`amis.upb.edu.ph`) | JSON REST API (`api.amis.upb.edu.ph/api`) |
| UP Cebu | [`up-cebu/`](up-cebu/apis.md) | UP Cebu AMIS v2.1.1 (`amis.upcebu.edu.ph`) | JSON REST API (`api-amis.upcebu.edu.ph/api`) |
| UP Tacloban | [`up-tacloban/`](up-tacloban/apis.md) | AMIS (`amis.uptacloban.edu.ph`) + UPV CRSIS link | JSON REST API (`api.amis.uptacloban.edu.ph/api`) |

## Key Architectural Takeaway for UPLinkMCP

- **Four campuses share the AMIS platform** (UPLB, UP Baguio, UP Cebu, UP Tacloban), exposing nearly identical Nuxt + JSON REST API routes (`/api/auth/*`, `/api/courses`, `/api/course-offerings`, `/api/students/*`, etc.). A single parameterized `adapters/amis/` crate can serve all four by configuring `api_base_url` and campus feature flags.
- **UP Diliman CRS** exposes deterministic public **HTML, iCalendar, TXT, PDF, and XLSX** endpoints (schedules, course catalog, academic calendar, announcements) without authentication — ideal for a read-only first adapter (`adapters/upd-crs/`).
- **Remaining campuses** (UPM SAIS, UPV CRSIS, UPOU Moodle/MyPortal, UP Mindanao) each use distinct stacks and require separate per-system research before building adapters.
