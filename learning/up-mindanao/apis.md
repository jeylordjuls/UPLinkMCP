# UP Mindanao — Student Portal (`student.upmin.edu.ph`)

- **Campus website**: [upmin.edu.ph](https://upmin.edu.ph)
- **Student portal (linked from `upmin.edu.ph`)**: `https://student.upmin.edu.ph/index.php?go=login`
- **Public JSON REST API?**: **None observed.**

## Live Probe Status (Unauthenticated)

| URL | Status | Notes |
|---|---|---|
| `https://upmin.edu.ph/` | `200 OK` | Official website (links to student portal, handbook, downloads) |
| `https://student.upmin.edu.ph/` | `403 Forbidden` | Blocked/gated to direct unauthenticated curl probe |
| `https://crs.upmin.edu.ph/` | Unreachable (`ERR`) | Not responding |
| `https://amis.upmin.edu.ph/` | Unreachable (`ERR`) | Not responding |

## Status & Next Steps

- `student.upmin.edu.ph` is reachable at DNS/TLS level but returns `403` to automated probes. Inspect from a normal browser session (without bypassing protections) to identify its stack and any exposed public or student APIs.
