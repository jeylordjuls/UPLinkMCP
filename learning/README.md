# UP Campuses & Academic System API Research

Research notes on all 9 University of the Philippines (UP) campuses listed on
[`up.edu.ph/constituent-universities/`](https://up.edu.ph/constituent-universities/)
and the public or frontend-exposed HTTP/REST endpoints observed for each campus.

> [!NOTE]
> All findings come from read-only inspection of public web pages and public
> frontend bundles (`2027-01-01`). No authenticated, mutating, or admin
> endpoints were called. No credentials, session cookies, or student PII are
> stored here.

## Campus Summary

| Campus | Folder | Platform Group | API / Backend Style |
|---|---|---|---|
| UP Diliman | [`up-diliman/`](up-diliman/apis.md) | Public HTTP — CRS | HTML + iCal/TXT/PDF/XLSX (`crs.upd.edu.ph`) |
| UP Los Baños | [`up-los-banos/`](up-los-banos/apis.md) | REST API — AMIS | JSON REST (`api-amis.uplb.edu.ph/api`, v5.5.6) |
| UP Baguio | [`up-baguio/`](up-baguio/apis.md) | REST API — AMIS | JSON REST (`api.amis.upb.edu.ph/api`) |
| UP Cebu | [`up-cebu/`](up-cebu/apis.md) | REST API — AMIS | JSON REST (`api-amis.upcebu.edu.ph/api`, v2.1.1) |
| UP Tacloban | [`up-tacloban/`](up-tacloban/apis.md) | REST API — AMIS | JSON REST (`api.amis.uptacloban.edu.ph/api`, v2) + Moodle WS |
| UP Open University | [`up-open-university/`](up-open-university/apis.md) | LMS & Web Portals | Moodle WS REST (`myportal.upou.edu.ph`) + WP REST (190 routes) |
| UP Visayas | [`up-visayas/`](up-visayas/apis.md) | LMS & Web Portals | JSP CRSIS (`crs.upv.edu.ph`) + WP/Events REST (218 routes) |
| UP Manila | [`up-manila/`](up-manila/apis.md) | LMS & Web Portals | Drupal 11 OUR (`our.upm.edu.ph`) + WP REST (654 routes) + SAIS |
| UP Mindanao | [`up-mindanao/`](up-mindanao/apis.md) | LMS & Web Portals | WP/Events REST (337 routes) + Cloudflare-gated student portal |

## Key Architectural Takeaways for UPLink

- **Four campuses share AMIS** (`adapters/amis/`): UPLB, UP Baguio, UP Cebu, and UP Tacloban (note UP Tacloban uses a newer `/student/*` route convention).
- **Two campuses expose Moodle Web Services** (`adapters/moodle/`): UP Open University (`myportal.upou.edu.ph`) and UP Tacloban (`lms.uptacloban.edu.ph`).
- **Four campuses expose public WordPress REST APIs** (`adapters/wp-rest/`): UPOU Registrar (`190` routes), UPV (`218` routes, incl. `tribe/events/v1`), UPMin (`337` routes, incl. `tribe/events/v1`), and UPM (`654` routes).
- **UP Diliman CRS** (`adapters/upd-crs/`) exposes deterministic zero-auth schedules, course catalog, and RFC 5545 `.ics` calendars — the cleanest first read-only adapter.
