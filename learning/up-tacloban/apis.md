# UP Tacloban — AMIS (`amis.uptacloban.edu.ph`)

- **Campus website**: [uptacloban.edu.ph](https://www.uptacloban.edu.ph/)
- **Primary system**: AMIS — [amis.uptacloban.edu.ph/auth/login](https://amis.uptacloban.edu.ph/auth/login)
- **Secondary / linked system**: [UPV CRSIS](https://crs.upv.edu.ph/) (UP Tacloban College is linked from `uptacloban.edu.ph` to both AMIS and UPV CRSIS)
- **LMS**: [lms.uptacloban.edu.ph](https://lms.uptacloban.edu.ph/login/index.php) (Moodle)
- **Frontend stack**: Nuxt 3 SPA (`/_nuxt/CySYlwu4.js`)
- **REST API base URL**: `https://api.amis.uptacloban.edu.ph/api`

## Live Probe Status (Unauthenticated)

| Method | Endpoint | Status | Content-Type |
|---|---|---|---|
| `GET` | `https://amis.uptacloban.edu.ph/` | `200 OK` | `text/html` |
| `GET` | `https://api.amis.uptacloban.edu.ph/api` | `403 Forbidden` | `text/html` |

## Exposed REST APIs

No individual endpoint paths were extracted from the Nuxt 3 bootstrap chunk (`CySYlwu4.js` loads route chunks lazily). Based on the AMIS `apiBaseUrl` (`https://api.amis.uptacloban.edu.ph/api`), it is expected to follow the same AMIS REST family as:

- [UP Los Baños AMIS](../up-los-banos/apis.md)
- [UP Baguio AMIS](../up-baguio/apis.md)
- [UP Cebu AMIS](../up-cebu/apis.md)

**Status**: Endpoint-level contract verification pending (lazy route chunks / authenticated session required).
