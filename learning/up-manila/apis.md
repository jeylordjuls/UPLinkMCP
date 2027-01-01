# UP Manila — SAIS / Campus Portal

- **Campus website**: [upm.edu.ph](http://www.upm.edu.ph/)
- **Registrar site**: [our.upm.edu.ph](https://our.upm.edu.ph/) (`200 OK`)
- **Student information systems linked from `upm.edu.ph`**:
  - SAIS (PeopleSoft): `https://sais.up.edu.ph/psp/ps/?cmd=login`
  - UPM Portal: `https://portal.upm.edu.ph`
- **Public JSON REST API?**: **None observed.**

## Live Probe Status (Unauthenticated)

| URL | Status | Notes |
|---|---|---|
| `https://our.upm.edu.ph/` | `200 OK` | Public WordPress OUR site (links to `/enrollment-stats`) |
| `https://sais.up.edu.ph/` | Unreachable (`ERR` / timeout) | PeopleSoft SAIS login endpoint linked from `upm.edu.ph` |
| `https://portal.upm.edu.ph/` | Unreachable (`ERR` / timeout) | Linked from `upm.edu.ph` |
| `https://crs.upm.edu.ph/` | Unreachable (`ERR`) | Not resolving / not responding |

## Status & Next Steps

- Confirm whether UP Manila has active migration plans (e.g. AMIS) or campus-network/VPN restrictions on `sais.up.edu.ph` and `portal.upm.edu.ph`.
- No REST endpoints verified yet; document once accessible from a campus/Philippine network or official documentation.
