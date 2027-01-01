(() => {
  "use strict";

  const GROUPS = [
    { id: "crs", label: "CRS · Public Schedules", short: "CRS", hint: "No-auth HTML, catalog & iCal" },
    { id: "amis", label: "AMIS · REST API", short: "AMIS", hint: "Shared Nuxt + JSON REST platform" },
    { id: "portals", label: "Moodle, CRSIS & Web APIs", short: "Portals & CMS", hint: "LMS, registrar & WordPress REST" },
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
    overviewGroup: "all",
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

  async function copyText(text, label, button) {
    try {
      await navigator.clipboard.writeText(text);
      showToast(`Copied ${label}`);
      if (button) {
        const original = button.dataset.label || button.textContent;
        button.dataset.label = original;
        button.textContent = "Copied ✓";
        button.classList.add("copied");
        setTimeout(() => {
          button.textContent = original;
          button.classList.remove("copied");
        }, 1400);
      }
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

  function badgeTone(group) {
    if (group === "amis") return "badge-info";
    if (group === "crs") return "badge-public";
    return "badge-auth";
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
    nav.append(el("div", { class: "nav-group" }, el("div", { class: "nav-group-head" }, el("div", { class: "nav-group-label", text: "Explorer" })), overviewLink));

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
      const btn = el("button", { class: "copy-btn", type: "button", text: "Copy URL" });
      btn.addEventListener("click", () => copyText(fullUrl, ep.path, btn));
      return el(
        "div",
        { class: "endpoint-row" },
        el("span", { class: `method-badge method-${ep.method}`, text: ep.method }),
        el("code", { class: "endpoint-path", text: ep.path }),
        el("span", { class: "endpoint-note", text: ep.note }),
        el("div", { class: "endpoint-badges" }, badges),
        btn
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
    const wrap = el("div", { class: "view-enter" });
    const campuses = state.data.campuses;
    const totalEndpoints = campuses.reduce((acc, c) => acc + c.endpoints.length, 0);
    const amisCount = campuses.filter((c) => c.group === "amis").length;
    const publicEndpoints = campuses.reduce((acc, c) => acc + c.endpoints.filter((e) => e.exposure === "public").length, 0);

    wrap.append(
      el(
        "section",
        { class: "hero" },
        el("div", { class: "eyebrow" }, el("span", { class: "eyebrow-dot" }), `${campuses.length} Campuses · ${totalEndpoints} Routes`),
        el("h1", { text: state.data.meta.title }),
        el("p", { text: state.data.meta.subtitle }),
        el(
          "div",
          { class: "hero-actions" },
          el("a", { class: "btn btn-primary", href: "#/up-diliman", text: "Explore UP Diliman →" }),
          el("button", {
            class: "btn",
            type: "button",
            text: "Browse AMIS APIs",
            onClick: () => {
              state.overviewGroup = "amis";
              render();
              const sec = document.getElementById("campuses-section");
              if (sec) sec.scrollIntoView({ behavior: "smooth", block: "start" });
            },
          })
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
      wrap.append(el("h2", { class: "section-title", style: "margin-bottom:14px;", text: `Search results for "${state.query}" (${matches.length})` }));
      if (!matches.length) {
        wrap.append(el("div", { class: "empty-state", text: "No campuses or endpoints match that query." }));
      } else {
        const byCampus = new Map();
        for (const m of matches) {
          if (!byCampus.has(m.campus.slug)) byCampus.set(m.campus.slug, { campus: m.campus, items: [] });
          byCampus.get(m.campus.slug).items.push(m.ep);
        }
        for (const { campus, items } of byCampus.values()) {
          wrap.append(renderEndpointGroup(`${campus.name} — ${campus.system}`, items, campus));
        }
      }
      main.append(wrap);
      return;
    }

    wrap.append(
      el(
        "section",
        { class: "stats-strip" },
        el("div", { class: "stat-item" }, el("span", { class: "stat-value", text: String(campuses.length) }), el("span", { class: "stat-label", text: "UP Campuses" }), el("span", { class: "stat-sub", text: "All constituent units" })),
        el("div", { class: "stat-item" }, el("span", { class: "stat-value", text: String(amisCount) }), el("span", { class: "stat-label", text: "Shared AMIS" }), el("span", { class: "stat-sub", text: "UPLB, UPB, Cebu, Tacloban" })),
        el("div", { class: "stat-item" }, el("span", { class: "stat-value", text: String(publicEndpoints) }), el("span", { class: "stat-label", text: "Public Endpoints" }), el("span", { class: "stat-sub", text: "No auth required" })),
        el("div", { class: "stat-item" }, el("span", { class: "stat-value", text: String(totalEndpoints) }), el("span", { class: "stat-label", text: "Total Routes" }), el("span", { class: "stat-sub", text: "Verified from public assets" }))
      )
    );

    const visibleCampuses = state.overviewGroup === "all" ? campuses : campuses.filter((c) => c.group === state.overviewGroup);
    const tabs = [
      { id: "all", label: `All (${campuses.length})` },
      ...GROUPS.map((g) => ({
        id: g.id,
        label: `${g.short} (${campuses.filter((c) => c.group === g.id).length})`,
      })),
    ];

    wrap.append(
      el(
        "div",
        { id: "campuses-section", class: "section-bar" },
        el("h2", { class: "section-title", text: "Campuses" }),
        el(
          "div",
          { class: "filter-bar" },
          tabs.map((t) =>
            el("button", {
              type: "button",
              class: `filter-pill${state.overviewGroup === t.id ? " active" : ""}`,
              text: t.label,
              onClick: () => {
                state.overviewGroup = t.id;
                render();
              },
            })
          )
        )
      )
    );

    wrap.append(
      el(
        "section",
        { class: "campus-grid" },
        visibleCampuses.map((c) => {
          const pubCount = c.endpoints.filter((e) => e.exposure === "public").length;
          return el(
            "a",
            { href: `#/${c.slug}`, class: "campus-card" },
            el(
              "div",
              { class: "campus-card-head" },
              el(
                "div",
                { style: "min-width:0;" },
                el("div", { class: "campus-card-title-row" }, el("span", { class: `group-dot group-${c.group}` }), el("h3", { text: c.name })),
                el("div", { class: "system-sub", text: c.system })
              ),
              el("span", { class: `badge ${badgeTone(c.group)}`, text: c.apiStyle })
            ),
            el("p", { text: c.summary }),
            el(
              "div",
              { class: "campus-card-foot" },
              el("span", { text: `${c.endpoints.length} routes · ${pubCount} public` }),
              el("span", { class: "campus-card-arrow", text: "Explore →" })
            )
          );
        })
      )
    );

    wrap.append(
      el(
        "section",
        { class: "takeaways-section" },
        el("h2", { class: "section-title", text: "Platform Architecture" }),
        el(
          "div",
          { class: "takeaways-grid" },
          el(
            "div",
            { class: "takeaway-card" },
            el("div", { class: "takeaway-head" }, el("span", { class: "group-dot group-crs" }), "UP Diliman CRS"),
            el("p", { text: "Deterministic zero-auth HTML tables and RFC 5545 .ics academic calendars — the cleanest target for a read-only first adapter." }),
            el("span", { class: "takeaway-tag", text: "adapters/upd-crs/" })
          ),
          el(
            "div",
            { class: "takeaway-card" },
            el("div", { class: "takeaway-head" }, el("span", { class: "group-dot group-amis" }), "Shared AMIS Platform"),
            el("p", { text: "UPLB, UP Baguio, UP Cebu, and UP Tacloban run Nuxt + JSON REST backends. One parameterized adapter with version flags can cover all four." }),
            el("span", { class: "takeaway-tag", text: "adapters/amis/" })
          ),
          el(
            "div",
            { class: "takeaway-card" },
            el("div", { class: "takeaway-head" }, el("span", { class: "group-dot group-portals" }), "Moodle & WordPress REST"),
            el("p", { text: "UPOU and UP Tacloban expose Moodle Web Services; UPOU, UPV, UPM, and UPMin expose public WordPress REST APIs for notices and events." }),
            el("span", { class: "takeaway-tag", text: "adapters/moodle/ · wp-rest/" })
          )
        )
      )
    );

    main.append(wrap);
  }

  function renderCampus(campus) {
    const main = document.getElementById("main");
    main.textContent = "";
    const wrap = el("div", { class: "view-enter" });
    const docUrl = `${state.data.meta.repoUrl}/blob/${state.data.meta.branch}/learning/${campus.slug}/apis.md`;

    const baseCopyBtn = el("button", { class: "copy-btn", type: "button", text: "Copy" });
    baseCopyBtn.addEventListener("click", () => copyText(campus.apiBaseUrl, "base URL", baseCopyBtn));

    wrap.append(
      el(
        "nav",
        { class: "breadcrumb", "aria-label": "Breadcrumb" },
        el("a", { href: "#/", text: "Overview" }),
        el("span", { text: "/" }),
        el("span", { text: campus.name })
      )
    );

    wrap.append(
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
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Base URL" }), el("div", { class: "base-url-bar" }, el("span", { class: "base-url-text", text: campus.apiBaseUrl }), baseCopyBtn)),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Stack" }), el("span", { class: "meta-value", text: campus.stack })),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Auth" }), el("span", { class: "meta-value", text: campus.auth })),
          el("div", { class: "meta-item" }, el("span", { class: "meta-label", text: "Unauth Probe" }), el("span", { class: "meta-value", text: campus.probeSummary }))
        )
      )
    );

    if (campus.notes.length) {
      wrap.append(
        el(
          "div",
          { class: "callout" },
          el("h2", { text: "Notes" }),
          el("ul", {}, campus.notes.map((n) => el("li", { text: n })))
        )
      );
    }

    const q = state.query.trim().toLowerCase();
    const filtered = campus.endpoints.filter((ep) => matchesFilter(ep, state.filter) && matchesQuery(ep, campus, q));

    wrap.append(
      el(
        "div",
        { class: "endpoint-toolbar" },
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
        ),
        el("span", { class: "endpoint-legend", text: `Showing ${filtered.length} of ${campus.endpoints.length}` })
      )
    );

    if (!filtered.length) {
      wrap.append(el("div", { class: "empty-state", text: "No endpoints match the current filter and search." }));
    } else {
      const grouped = new Map();
      for (const ep of filtered) {
        if (!grouped.has(ep.group)) grouped.set(ep.group, []);
        grouped.get(ep.group).push(ep);
      }
      for (const [groupName, eps] of grouped.entries()) {
        wrap.append(renderEndpointGroup(groupName, eps, campus));
      }
    }

    if (campus.schemas.length) {
      wrap.append(el("h2", { class: "section-title", style: "margin:26px 0 12px;", text: "Observed Schemas" }));
      for (const sc of campus.schemas) {
        wrap.append(
          el(
            "div",
            { class: "schema-card" },
            el("h3", { text: sc.title }),
            el("div", { class: "chip-list" }, sc.fields.map((f) => el("span", { class: "chip", text: f })))
          )
        );
      }
    }

    main.append(wrap);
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
    window.scrollTo({ top: 0 });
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
