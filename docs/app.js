(() => {
  "use strict";

  const GROUPS = [
    { id: "crs", label: "CRS · Public Schedules", hint: "No-auth HTML, catalog & iCal" },
    { id: "amis", label: "AMIS · REST API", hint: "Shared Nuxt + JSON REST platform" },
    { id: "portals", label: "Moodle, CRSIS & Web APIs", hint: "LMS, registrar & WordPress REST" },
  ];

  const FILTERS = [
    { id: "all", label: "All" },
    { id: "public", label: "Public" },
    { id: "auth", label: "Auth / Gated" },
    { id: "GET", label: "GET" },
    { id: "POST", label: "POST" },
    { id: "PUT", label: "PUT" },
  ];

  const state = {
    data: null,
    filter: "all",
    query: "",
    activeSlug: null,
  };

  function el(tag, attrs = {}, ...children) {
    const node = document.createElement(tag);
    for (const [key, val] of Object.entries(attrs)) {
      if (val == null || val === false) continue;
      if (key === "class") node.className = val;
      else if (key === "text") node.textContent = val;
      else if (key.startsWith("on") && typeof val === "function") {
        node.addEventListener(key.slice(2).toLowerCase(), val);
      } else {
        node.setAttribute(key, String(val));
      }
    }
    for (const child of children.flat()) {
      if (child == null || child === false) continue;
      node.append(child instanceof Node ? child : document.createTextNode(String(child)));
    }
    return node;
  }

  let toastTimer;
  function showToast(msg) {
    const toast = document.getElementById("toast");
    toast.textContent = msg;
    toast.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.remove("show"), 1800);
  }

  async function copyText(text, label) {
    try {
      await navigator.clipboard.writeText(text);
      showToast(`Copied ${label}`);
    } catch {
      showToast("Copy unavailable in this browser context");
    }
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    try {
      localStorage.setItem("uplinkmcp-theme", theme);
    } catch {}
  }

  function initTheme() {
    let saved = null;
    try {
      saved = localStorage.getItem("uplinkmcp-theme");
    } catch {}
    const prefersDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    applyTheme(saved || (prefersDark ? "dark" : "light"));
    document.getElementById("theme-toggle").addEventListener("click", () => {
      const next = document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
      applyTheme(next);
    });
  }

  function closeDrawer() {
    document.getElementById("sidebar").classList.remove("open");
    document.getElementById("sidebar-backdrop").classList.remove("open");
    document.getElementById("menu-toggle").setAttribute("aria-expanded", "false");
  }

  function initDrawer() {
    const toggle = document.getElementById("menu-toggle");
    const sidebar = document.getElementById("sidebar");
    const backdrop = document.getElementById("sidebar-backdrop");
    toggle.addEventListener("click", () => {
      const open = sidebar.classList.toggle("open");
      backdrop.classList.toggle("open", open);
      toggle.setAttribute("aria-expanded", String(open));
    });
    backdrop.addEventListener("click", closeDrawer);
  }

  function statusBadgeClass(status) {
    if (status === "200") return "badge badge-200";
    if (status === "401") return "badge badge-401";
    if (status === "307") return "badge badge-307";
    if (status === "403" || status === "404") return "badge badge-403";
    return "badge badge-neutral";
  }

  function matchesFilter(ep, filter) {
    if (filter === "all") return true;
    if (filter === "public" || filter === "auth") return ep.exposure === filter;
    return ep.method === filter;
  }

  function matchesQuery(ep, campus, q) {
    if (!q) return true;
    const hay = `${campus.name} ${campus.shortName} ${campus.system} ${ep.group} ${ep.method} ${ep.path} ${ep.note} ${ep.contentType}`.toLowerCase();
    return hay.includes(q);
  }

  function renderSidebar() {
    const nav = document.getElementById("sidebar-nav");
    nav.textContent = "";

    const overviewLink = el(
      "a",
      {
        href: "#/",
        class: `nav-item${state.activeSlug === null ? " active" : ""}`,
        onClick: closeDrawer,
      },
      el("span", { text: "Overview" }),
      el("span", { class: "nav-count", text: String(state.data.campuses.length) })
    );
    nav.append(el("div", { class: "nav-group" }, el("div", { class: "nav-group-label", text: "Explorer" }), overviewLink));

    for (const grp of GROUPS) {
      const items = state.data.campuses.filter((c) => c.group === grp.id);
      if (!items.length) continue;
      nav.append(
        el(
          "div",
          { class: "nav-group" },
          el(
            "div",
            { class: "nav-group-head" },
            el("div", { class: "nav-group-label", text: grp.label }),
            el("div", { class: "nav-group-hint", text: grp.hint })
          ),
          items.map((c) =>
            el(
              "a",
              {
                href: `#/${c.slug}`,
                class: `nav-item${state.activeSlug === c.slug ? " active" : ""}`,
                onClick: closeDrawer,
              },
              el(
                "div",
                { class: "nav-item-text" },
                el("span", { class: "nav-item-name", text: c.name }),
                el("span", { class: "nav-item-sub", text: c.system })
              ),
              el("span", { class: "nav-count", text: String(c.endpoints.length) })
            )
          )
        )
      );
    }

    document.getElementById("sidebar-meta").textContent = `Researched ${state.data.meta.lastResearched} · Read-only`;
  }

  function renderEndpointGroup(groupName, endpoints, campus) {
    const rows = endpoints.map((ep) => {
      const fullUrl = `${ep.baseUrl || campus.apiBaseUrl}${ep.path}`;
      const badges = [
        el("span", { class: `badge ${ep.exposure === "public" ? "badge-public" : "badge-auth"}`, text: ep.exposure === "public" ? "Public" : "Auth/Gated" }),
      ];
      if (ep.status && ep.status !== "—") {
        badges.push(el("span", { class: statusBadgeClass(ep.status), text: ep.status }));
      }
      return el(
        "div",
        { class: "endpoint-row" },
        el("span", { class: `method-badge method-${ep.method}`, text: ep.method }),
        el("code", { class: "endpoint-path", text: ep.path }),
        el("span", { class: "endpoint-note", text: ep.note }),
        el("div", { class: "endpoint-badges" }, badges),
        el("button", { class: "copy-btn", type: "button", text: "Copy URL", onClick: () => copyText(fullUrl, ep.path) })
      );
    });

    return el(
      "section",
      { class: "endpoint-group" },
      el(
        "div",
        { class: "endpoint-group-header" },
        el("span", { text: groupName }),
        el("span", { class: "badge badge-neutral", text: `${endpoints.length} endpoint${endpoints.length === 1 ? "" : "s"}` })
      ),
      el("div", { class: "endpoint-list" }, rows)
    );
  }

  function renderOverview() {
    const main = document.getElementById("main");
    main.textContent = "";
    const campuses = state.data.campuses;
    const totalEndpoints = campuses.reduce((acc, c) => acc + c.endpoints.length, 0);
    const amisCount = campuses.filter((c) => c.group === "amis").length;
    const publicEndpoints = campuses.reduce((acc, c) => acc + c.endpoints.filter((e) => e.exposure === "public").length, 0);

    main.append(
      el(
        "section",
        { class: "hero" },
        el("img", { src: "../branding/logo.svg", alt: "UPLink", class: "hero-logo" }),
        el(
          "div",
          {},
          el("h1", { text: state.data.meta.title }),
          el("p", { text: state.data.meta.subtitle })
        )
      )
    );

    const q = state.query.trim().toLowerCase();
    if (q) {
      const matches = [];
      for (const c of campuses) {
        for (const ep of c.endpoints) {
          if (matchesQuery(ep, c, q)) matches.push({ campus: c, ep });
        }
      }
      main.append(el("h2", { class: "section-title", text: `Search results for "${state.query}" (${matches.length})` }));
      if (!matches.length) {
        main.append(el("div", { class: "empty-state", text: "No campuses or endpoints match that query." }));
        return;
      }
      const byCampus = new Map();
      for (const m of matches) {
        if (!byCampus.has(m.campus.slug)) byCampus.set(m.campus.slug, { campus: m.campus, items: [] });
        byCampus.get(m.campus.slug).items.push(m.ep);
      }
      for (const { campus, items } of byCampus.values()) {
        main.append(renderEndpointGroup(`${campus.name} — ${campus.system}`, items, campus));
      }
      return;
    }

    main.append(
      el(
        "section",
        { class: "stats-grid" },
        el("div", { class: "stat-card" }, el("div", { class: "stat-value", text: String(campuses.length) }), el("div", { class: "stat-label", text: "UP Campuses Mapped" })),
        el("div", { class: "stat-card" }, el("div", { class: "stat-value", text: String(amisCount) }), el("div", { class: "stat-label", text: "Shared AMIS Campuses" })),
        el("div", { class: "stat-card" }, el("div", { class: "stat-value", text: String(publicEndpoints) }), el("div", { class: "stat-label", text: "Public Endpoints" })),
        el("div", { class: "stat-card" }, el("div", { class: "stat-value", text: String(totalEndpoints) }), el("div", { class: "stat-label", text: "Total Cataloged Routes" }))
      )
    );

    main.append(
      el(
        "div",
        { class: "callout" },
        el("h2", { text: "Architectural Takeaways for UPLink" }),
        el(
          "ul",
          {},
          el("li", { text: "Four campuses (UPLB, UP Baguio, UP Cebu, UP Tacloban) share AMIS; two (UPOU, UP Tacloban) expose Moodle Web Services; four (UPOU, UPV, UPM, UPMin) expose public WordPress REST APIs." }),
          el("li", { text: "UP Diliman CRS exposes deterministic zero-auth HTML and RFC 5545 .ics academic calendar endpoints — ideal for a read-only first adapter (adapters/upd-crs/)." }),
          el("li", { text: "All findings come from read-only inspection of public pages and public frontend bundles; authenticated and mutating endpoints were not called." })
        )
      )
    );

    main.append(el("h2", { class: "section-title", text: "Campuses" }));
    main.append(
      el(
        "section",
        { class: "campus-grid" },
        campuses.map((c) =>
          el(
            "a",
            { href: `#/${c.slug}`, class: `campus-card group-${c.group}` },
            el(
              "div",
              { class: "campus-card-head" },
              el("div", {}, el("h3", { text: c.name }), el("div", { class: "system-sub", text: c.system })),
              el("span", { class: `badge ${c.group === "amis" ? "badge-info" : c.group === "crs" ? "badge-public" : "badge-neutral"}`, text: c.apiStyle })
            ),
            el("p", { text: c.summary }),
            el(
              "div",
              { class: "campus-card-foot" },
              el("span", { text: `${c.endpoints.length} endpoints` }),
              el("span", { text: "Explore →" })
            )
          )
        )
      )
    );
  }

  function renderCampus(campus) {
    const main = document.getElementById("main");
    main.textContent = "";

    const docUrl = `${state.data.meta.repoUrl}/blob/${state.data.meta.branch}/learning/${campus.slug}/apis.md`;

    main.append(
      el(
        "section",
        { class: "campus-header" },
        el(
          "div",
          { class: "campus-header-top" },
          el("div", {}, el("h1", { text: campus.name }), el("p", { class: "campus-subtitle", text: `${campus.fullSystem} · ${campus.apiStyle}` })),
          el(
            "div",
            { class: "campus-actions" },
            el("a", { class: "btn", href: campus.portalUrl, target: "_blank", rel: "noopener noreferrer", text: "Open Portal ↗" }),
            el("a", { class: "btn", href: docUrl, target: "_blank", rel: "noopener noreferrer", text: "Markdown Notes ↗" })
          )
        ),
        el("p", { style: "margin:8px 0 0;color:var(--fg-muted);", text: campus.summary }),
        el(
          "div",
          { class: "meta-grid" },
          el(
            "div",
            { class: "meta-item" },
            el("span", { class: "meta-label", text: "Base URL" }),
            el(
              "div",
              { class: "base-url-bar" },
              el("span", { text: campus.apiBaseUrl }),
              el("button", { class: "copy-btn", type: "button", text: "Copy", onClick: () => copyText(campus.apiBaseUrl, "base URL") })
            )
          ),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Stack" }), el("span", { class: "meta-value", text: campus.stack })),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Auth" }), el("span", { class: "meta-value", text: campus.auth })),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Unauth Probe" }), el("span", { class: "meta-value", text: campus.probeSummary }))
        )
      )
    );

    if (campus.notes.length) {
      main.append(
        el(
          "div",
          { class: "callout" },
          el("h2", { text: "Notes" }),
          el("ul", {}, campus.notes.map((n) => el("li", { text: n })))
        )
      );
    }

    main.append(
      el(
        "div",
        { class: "filter-bar" },
        FILTERS.map((f) =>
          el("button", {
            type: "button",
            class: `filter-pill${state.filter === f.id ? " active" : ""}`,
            text: f.label,
            onClick: () => {
              state.filter = f.id;
              render();
            },
          })
        )
      )
    );

    const q = state.query.trim().toLowerCase();
    const filtered = campus.endpoints.filter((ep) => matchesFilter(ep, state.filter) && matchesQuery(ep, campus, q));
    if (!filtered.length) {
      main.append(el("div", { class: "empty-state", text: "No endpoints match the current filter and search." }));
    } else {
      const grouped = new Map();
      for (const ep of filtered) {
        if (!grouped.has(ep.group)) grouped.set(ep.group, []);
        grouped.get(ep.group).push(ep);
      }
      for (const [groupName, eps] of grouped.entries()) {
        main.append(renderEndpointGroup(groupName, eps, campus));
      }
    }

    if (campus.schemas.length) {
      main.append(el("h2", { class: "section-title", style: "margin-top:26px;", text: "Observed Schemas" }));
      for (const sc of campus.schemas) {
        main.append(
          el(
            "div",
            { class: "schema-card" },
            el("h3", { text: sc.title }),
            el("div", { class: "chip-list" }, sc.fields.map((f) => el("span", { class: "chip", text: f })))
          )
        );
      }
    }
  }

  function render() {
    renderSidebar();
    const campus = state.activeSlug ? state.data.campuses.find((c) => c.slug === state.activeSlug) : null;
    if (campus) renderCampus(campus);
    else renderOverview();
  }

  function syncRoute() {
    const slug = window.location.hash.replace(/^#\/?/, "").trim() || null;
    const found = slug && state.data.campuses.some((c) => c.slug === slug);
    state.activeSlug = found ? slug : null;
    state.filter = "all";
    render();
    document.getElementById("main").scrollTop = 0;
  }

  async function init() {
    initTheme();
    initDrawer();
    const res = await fetch("./data/campuses.json");
    if (!res.ok) throw new Error(`Failed to load campuses.json (${res.status})`);
    state.data = await res.json();
    document.getElementById("repo-link").href = state.data.meta.repoUrl;

    const search = document.getElementById("global-search");
    search.addEventListener("input", (e) => {
      state.query = e.target.value;
      render();
    });

    window.addEventListener("keydown", (e) => {
      if ((e.key === "/" || ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k")) && document.activeElement !== search) {
        e.preventDefault();
        search.focus();
      } else if (e.key === "Escape" && document.activeElement === search) {
        search.value = "";
        state.query = "";
        search.blur();
        render();
      }
    });

    window.addEventListener("hashchange", syncRoute);
    syncRoute();
  }

  init().catch((err) => {
    const main = document.getElementById("main");
    main.append(el("div", { class: "empty-state", text: `Error loading API explorer: ${err.message}` }));
  });
})();
