(() => {
  "use strict";

  const send = (payload) => {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  };

  let state = null;
  let menuOpen = false;
  let modalOpen = false;
  let omniboxFocused = false;
  let statusTimer = null;

  const $ = (id) => document.getElementById(id);

  const tabsContainer = $("tabs-container");
  const btnNewTab = $("btn-new-tab");
  const titlebarDrag = $("titlebar-drag");
  const winMin = $("win-min");
  const winMax = $("win-max");
  const winMaxIcon = $("win-max-icon");
  const winClose = $("win-close");

  const btnBack = $("btn-back");
  const btnForward = $("btn-forward");
  const btnReload = $("btn-reload");
  const btnHome = $("btn-home");
  const omniboxInput = $("omnibox-input");
  const omniboxSecurity = $("omnibox-security");
  const omniboxGo = $("omnibox-go");
  const omniboxSuggestions = $("omnibox-suggestions");
  const btnBookmark = $("btn-bookmark");
  const btnExtensions = $("btn-extensions");
  const btnProfile = $("btn-profile");
  const btnMenu = $("btn-menu");

  const bookmarksBar = $("bookmarks-bar");
  const sidebar = $("sidebar");
  const viewportEl = $("viewport");
  const viewHome = $("view-home");
  const viewPanel = $("view-panel");
  const quickSitesEl = $("quick-sites");
  const homeSearchForm = $("home-search-form");
  const homeSearchInput = $("home-search-input");
  const widgetClock = $("widget-clock");
  const widgetDate = $("widget-date");
  const widgetCity = $("widget-city");

  const menuPopover = $("menu-popover");
  const modalBackdrop = $("modal-backdrop");
  const modalCard = $("modal-card");

  const statusbar = $("statusbar");
  const statusSecurity = $("status-security");
  const statusSecurityText = $("status-security-text");
  const statusMessage = $("status-message");
  const btnZoom = $("btn-zoom");
  const btnFullscreen = $("btn-fullscreen");

  // Brand icon SVGs for quick-access tiles
  function siteIconSvg(key, title) {
    switch (key) {
      case "youtube":
        return `<svg viewBox="0 0 28 20"><rect width="28" height="20" rx="5" fill="#e62117" stroke="none"/><path d="M11 6l7.5 4L11 14V6z" fill="#fff" stroke="none"/></svg>`;
      case "google":
        return `<svg viewBox="0 0 24 24"><path stroke="none" fill="#4285F4" d="M23.5 12.27c0-.82-.07-1.61-.21-2.36H12v4.47h6.45a5.52 5.52 0 0 1-2.39 3.62v3h3.87c2.26-2.08 3.57-5.15 3.57-8.73z"/><path stroke="none" fill="#34A853" d="M12 24c3.24 0 5.95-1.07 7.93-2.9l-3.87-3c-1.07.72-2.44 1.15-4.06 1.15-3.12 0-5.77-2.11-6.72-4.95H1.28v3.1A12 12 0 0 0 12 24z"/><path stroke="none" fill="#FBBC05" d="M5.28 14.3a7.2 7.2 0 0 1 0-4.6V6.6H1.28a12 12 0 0 0 0 10.8l4-3.1z"/><path stroke="none" fill="#EA4335" d="M12 4.75c1.76 0 3.34.61 4.58 1.8l3.43-3.43C17.95 1.19 15.24 0 12 0A12 12 0 0 0 1.28 6.6l4 3.1c.95-2.84 3.6-4.95 6.72-4.95z"/></svg>`;
      case "github":
        return `<svg viewBox="0 0 24 24"><path stroke="none" fill="#f0f6fc" d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.11.79-.25.79-.55 0-.27-.01-1.17-.02-2.12-3.2.7-3.87-1.36-3.87-1.36-.52-1.33-1.28-1.69-1.28-1.69-1.04-.71.08-.7.08-.7 1.15.08 1.76 1.18 1.76 1.18 1.02 1.75 2.68 1.25 3.34.95.1-.74.4-1.25.72-1.53-2.55-.29-5.23-1.28-5.23-5.68 0-1.26.45-2.28 1.18-3.09-.12-.29-.51-1.46.11-3.04 0 0 .97-.31 3.17 1.18a10.9 10.9 0 0 1 5.77 0c2.2-1.49 3.17-1.18 3.17-1.18.62 1.58.23 2.75.11 3.04.74.81 1.18 1.83 1.18 3.09 0 4.41-2.69 5.39-5.25 5.67.41.36.78 1.06.78 2.13 0 1.54-.01 2.78-.01 3.16 0 .31.21.67.8.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z"/></svg>`;
      case "opensoft":
        return `<img src="logo-icon.png" alt="Open Soft" style="width:28px;height:28px;border-radius:7px;" />`;
      case "wikipedia":
        return `<svg viewBox="0 0 24 24"><text x="12" y="18" text-anchor="middle" font-family="Georgia,serif" font-size="18" font-weight="700" fill="#e5e7eb" stroke="none">W</text></svg>`;
      default: {
        const ch = (title || "?").trim().charAt(0).toUpperCase();
        return `<span style="width:30px;height:30px;border-radius:8px;background:#27303f;color:#e5e7eb;display:flex;align-items:center;justify-content:center;font-weight:700;font-size:14px;">${escapeHtml(ch)}</span>`;
      }
    }
  }

  function escapeHtml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function formatTime(ts) {
    if (!ts) return "";
    const d = new Date(ts * 1000);
    return d.toLocaleString(undefined, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  function updateClock() {
    const now = new Date();
    widgetClock.textContent = now.toLocaleTimeString(undefined, {
      hour: "2-digit",
      minute: "2-digit",
    });
    widgetDate.textContent = now.toLocaleDateString(undefined, {
      weekday: "short",
      month: "short",
      day: "numeric",
      year: "numeric",
    });
  }

  function getActiveTab() {
    if (!state) return null;
    return state.tabs.find((t) => t.id === state.active_tab_id) || state.tabs[0] || null;
  }

  function syncViewport() {
    const rect = viewportEl.getBoundingClientRect();
    const active = getActiveTab();
    const hasOverlay = menuOpen || modalOpen || !omniboxSuggestions.classList.contains("hidden");
    const visible = !!(
      active &&
      !active.is_internal &&
      !state.active_panel &&
      !hasOverlay
    );
    send({
      type: "set_viewport",
      rect: {
        x: Math.round(rect.left),
        y: Math.round(rect.top),
        width: Math.round(rect.width),
        height: Math.round(rect.height),
        visible,
      },
    });
  }

  function renderTabs() {
    tabsContainer.innerHTML = "";
    for (const tab of state.tabs) {
      const el = document.createElement("div");
      el.className = "tab" + (tab.id === state.active_tab_id ? " active" : "") + (tab.pinned ? " pinned" : "");
      el.setAttribute("role", "tab");
      el.setAttribute("title", tab.title || "Open Browser");

      const iconHtml = tab.loading
        ? `<span class="tab-spinner"></span>`
        : tab.favicon
        ? `<img class="tab-icon" src="${escapeHtml(tab.favicon)}" onerror="this.src='logo-icon.png'" alt="" />`
        : `<img class="tab-icon" src="logo-icon.png" alt="" />`;

      el.innerHTML = `
        ${iconHtml}
        <span class="tab-title">${escapeHtml(tab.title || "Open Browser")}</span>
        <button class="tab-close" title="Close tab" aria-label="Close tab">
          <svg viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7"/></svg>
        </button>
      `;

      el.addEventListener("click", (e) => {
        if (e.target.closest(".tab-close")) return;
        send({ type: "switch_tab", tab_id: tab.id });
      });

      el.addEventListener("auxclick", (e) => {
        if (e.button === 1) {
          e.preventDefault();
          send({ type: "close_tab", tab_id: tab.id });
        }
      });

      el.querySelector(".tab-close").addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "close_tab", tab_id: tab.id });
      });

      el.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        openMenu(
          [
            { label: "New tab", shortcut: "Ctrl+T", action: () => send({ type: "new_tab" }) },
            { label: "Duplicate tab", action: () => send({ type: "duplicate_tab", tab_id: tab.id }) },
            { label: tab.pinned ? "Unpin tab" : "Pin tab", action: () => send({ type: "toggle_pin_tab", tab_id: tab.id }) },
            "sep",
            { label: "Close tab", shortcut: "Ctrl+W", action: () => send({ type: "close_tab", tab_id: tab.id }) },
          ],
          e.clientX,
          40
        );
      });

      tabsContainer.appendChild(el);
    }
  }

  function renderToolbar() {
    const active = getActiveTab();
    btnBack.disabled = !(active && active.can_go_back);
    btnForward.disabled = !(active && active.can_go_forward);

    if (active && !omniboxFocused) {
      omniboxInput.value = active.is_internal ? "" : active.url;
    }

    const sec = active ? active.security : "internal";
    omniboxSecurity.className = "omnibox-security " + sec;
    if (sec === "insecure") {
      omniboxSecurity.innerHTML = `<svg viewBox="0 0 24 24"><path d="M12 9v4M12 17h.01"/><path d="M10.3 3.9L1.8 18.5A2 2 0 0 0 3.5 21.5h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/></svg>`;
    } else {
      omniboxSecurity.innerHTML = `<svg viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>`;
    }

    btnBookmark.classList.toggle("bookmarked", !!state.active_is_bookmarked);

    // Maximize / restore icon
    winMaxIcon.innerHTML = state.is_maximized
      ? `<rect x="1.5" y="3.5" width="7" height="7" rx="0.8"/><path d="M3.5 3.5V2a.5.5 0 0 1 .5-.5h6a.5.5 0 0 1 .5.5v6a.5.5 0 0 1-.5.5H8.5"/>`
      : `<rect x="1.5" y="1.5" width="9" height="9" rx="1"/>`;
    winMax.title = state.is_maximized ? "Restore" : "Maximize";
  }

  function renderBookmarksBar() {
    if (!state.settings.show_bookmarks_bar) {
      bookmarksBar.classList.add("hidden");
      return;
    }
    bookmarksBar.classList.remove("hidden");
    bookmarksBar.innerHTML = state.bookmarks
      .slice(0, 14)
      .map(
        (b) =>
          `<button class="bm-chip" data-url="${escapeHtml(b.url)}" title="${escapeHtml(b.url)}">${escapeHtml(b.title)}</button>`
      )
      .join("");
    bookmarksBar.querySelectorAll(".bm-chip").forEach((btn) => {
      btn.addEventListener("click", () => {
        send({ type: "navigate", input: btn.dataset.url });
      });
    });
  }

  function renderSidebar() {
    sidebar.classList.toggle("hidden", !state.settings.show_sidebar || state.is_fullscreen);
    const activePanel = state.active_panel || "home";
    sidebar.querySelectorAll(".side-item").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.panel === activePanel);
    });
  }

  function renderQuickSites() {
    quickSitesEl.innerHTML = "";
    for (const site of state.quick_sites) {
      const tile = document.createElement("div");
      tile.className = "site-tile";
      tile.title = site.url;
      tile.innerHTML = `
        <button class="site-tile-del" title="Remove site">×</button>
        <div class="site-tile-icon">${siteIconSvg(site.icon_key, site.title)}</div>
        <div class="site-tile-label">${escapeHtml(site.title)}</div>
      `;
      tile.addEventListener("click", (e) => {
        if (e.target.closest(".site-tile-del")) return;
        send({ type: "navigate", input: site.url });
      });
      tile.querySelector(".site-tile-del").addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "delete_quick_site", id: site.id });
      });
      quickSitesEl.appendChild(tile);
    }

    const addTile = document.createElement("button");
    addTile.className = "site-tile";
    addTile.title = "Add quick site";
    addTile.innerHTML = `
      <div class="site-tile-icon">
        <svg viewBox="0 0 24 24" style="color:#cfd6e2;"><path d="M12 5v14M5 12h14"/></svg>
      </div>
      <div class="site-tile-label">Add Site</div>
    `;
    addTile.addEventListener("click", openAddSiteModal);
    quickSitesEl.appendChild(addTile);
  }

  function renderPanel() {
    const panel = state.active_panel;
    const active = getActiveTab();
    if (panel) {
      viewHome.classList.add("hidden");
      viewPanel.classList.remove("hidden");
      switch (panel) {
        case "bookmarks":
          renderBookmarksPanel();
          break;
        case "history":
          renderHistoryPanel();
          break;
        case "downloads":
          renderDownloadsPanel();
          break;
        case "extensions":
          renderExtensionsPanel();
          break;
        case "settings":
          renderSettingsPanel();
          break;
        default:
          viewPanel.classList.add("hidden");
          viewHome.classList.remove("hidden");
      }
    } else if (active && active.is_internal) {
      viewPanel.classList.add("hidden");
      viewHome.classList.remove("hidden");
      widgetCity.textContent = state.settings.city || "Cairo, Egypt";
      renderQuickSites();
    } else {
      viewPanel.classList.add("hidden");
      viewHome.classList.add("hidden");
    }
  }

  function renderBookmarksPanel() {
    const items = state.bookmarks;
    viewPanel.innerHTML = `
      <div class="panel-inner">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">Bookmarks</h2>
            <p class="panel-subtitle">${items.length} saved page${items.length === 1 ? "" : "s"}</p>
          </div>
          <div class="panel-actions">
            <button id="bm-add-btn" class="btn btn-primary">+ Add Bookmark</button>
          </div>
        </div>
        <input id="bm-filter" class="panel-search" type="text" placeholder="Filter bookmarks..." />
        <div id="bm-list" class="list-card"></div>
      </div>
    `;
    const draw = (q = "") => {
      const f = q.toLowerCase();
      const rows = items.filter((b) => b.title.toLowerCase().includes(f) || b.url.toLowerCase().includes(f));
      const listEl = $("bm-list");
      if (!rows.length) {
        listEl.innerHTML = `<div class="empty-state">No bookmarks yet. Click the star in the address bar or "+ Add Bookmark".</div>`;
        return;
      }
      listEl.innerHTML = rows
        .map(
          (b) => `
          <div class="list-row">
            <div class="list-row-main" data-url="${escapeHtml(b.url)}">
              <div class="list-row-title">${escapeHtml(b.title)}</div>
              <div class="list-row-meta">${escapeHtml(b.url)}</div>
            </div>
            <span class="badge">${escapeHtml(b.folder || "General")}</span>
            <button class="btn btn-danger" data-del="${b.id}">Delete</button>
          </div>
        `
        )
        .join("");
      listEl.querySelectorAll(".list-row-main").forEach((el) => {
        el.addEventListener("click", () => send({ type: "navigate", input: el.dataset.url }));
      });
      listEl.querySelectorAll("[data-del]").forEach((btn) => {
        btn.addEventListener("click", () => send({ type: "delete_bookmark", id: Number(btn.dataset.del) }));
      });
    };
    draw();
    $("bm-filter").addEventListener("input", (e) => draw(e.target.value));
    $("bm-add-btn").addEventListener("click", openAddBookmarkModal);
  }

  function renderHistoryPanel() {
    const items = state.history;
    viewPanel.innerHTML = `
      <div class="panel-inner">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">History</h2>
            <p class="panel-subtitle">${items.length} recent visit${items.length === 1 ? "" : "s"}</p>
          </div>
          <div class="panel-actions">
            <button id="hist-clear-btn" class="btn btn-danger">Clear History</button>
          </div>
        </div>
        <input id="hist-filter" class="panel-search" type="text" placeholder="Search browsing history..." />
        <div id="hist-list" class="list-card"></div>
      </div>
    `;
    const draw = (q = "") => {
      const f = q.toLowerCase();
      const rows = items.filter((h) => h.title.toLowerCase().includes(f) || h.url.toLowerCase().includes(f));
      const listEl = $("hist-list");
      if (!rows.length) {
        listEl.innerHTML = `<div class="empty-state">Your browsing history is empty.</div>`;
        return;
      }
      listEl.innerHTML = rows
        .map(
          (h) => `
          <div class="list-row">
            <div class="list-row-main" data-url="${escapeHtml(h.url)}">
              <div class="list-row-title">${escapeHtml(h.title)}</div>
              <div class="list-row-meta">${escapeHtml(h.url)}</div>
            </div>
            <span class="badge">${formatTime(h.visited_at)}</span>
            <button class="btn" data-del="${h.id}">Remove</button>
          </div>
        `
        )
        .join("");
      listEl.querySelectorAll(".list-row-main").forEach((el) => {
        el.addEventListener("click", () => send({ type: "navigate", input: el.dataset.url }));
      });
      listEl.querySelectorAll("[data-del]").forEach((btn) => {
        btn.addEventListener("click", () => send({ type: "delete_history", id: Number(btn.dataset.del) }));
      });
    };
    draw();
    $("hist-filter").addEventListener("input", (e) => draw(e.target.value));
    $("hist-clear-btn").addEventListener("click", () => send({ type: "clear_history" }));
  }

  function renderDownloadsPanel() {
    const items = state.downloads;
    viewPanel.innerHTML = `
      <div class="panel-inner">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">Downloads</h2>
            <p class="panel-subtitle">Files downloaded with Open Browser</p>
          </div>
          <div class="panel-actions">
            <button id="dl-folder-btn" class="btn">Open Folder</button>
            <button id="dl-clear-btn" class="btn btn-danger">Clear List</button>
          </div>
        </div>
        <div class="list-card">
          ${
            items.length
              ? items
                  .map(
                    (d) => `
                    <div class="list-row">
                      <div class="list-row-main" data-path="${escapeHtml(d.path)}">
                        <div class="list-row-title">${escapeHtml(d.filename)}</div>
                        <div class="list-row-meta">${escapeHtml(d.path)}</div>
                      </div>
                      <span class="badge ${d.status}">${d.status.replace("_", " ")}</span>
                      <button class="btn" data-open="${escapeHtml(d.path)}">Open</button>
                    </div>
                  `
                  )
                  .join("")
              : `<div class="empty-state">No downloads yet.</div>`
          }
        </div>
      </div>
    `;
    $("dl-folder-btn").addEventListener("click", () => send({ type: "open_downloads_folder" }));
    $("dl-clear-btn").addEventListener("click", () => send({ type: "clear_downloads" }));
    viewPanel.querySelectorAll("[data-open]").forEach((btn) => {
      btn.addEventListener("click", () => send({ type: "open_download", path: btn.dataset.open }));
    });
  }

  function renderExtensionsPanel() {
    viewPanel.innerHTML = `
      <div class="panel-inner">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">Extensions</h2>
            <p class="panel-subtitle">Built-in tools & privacy modules by Open Soft</p>
          </div>
        </div>
        <div class="list-card">
          <div class="list-row">
            <div class="list-row-main">
              <div class="list-row-title">Open Shield — Privacy Guard</div>
              <div class="list-row-meta">Lightweight privacy posture and HTTPS status monitoring.</div>
            </div>
            <span class="badge ${state.settings.block_trackers ? "completed" : ""}">${state.settings.block_trackers ? "Active" : "Paused"}</span>
            <button id="ext-toggle-shield" class="btn">${state.settings.block_trackers ? "Disable" : "Enable"}</button>
          </div>
          <div class="list-row">
            <div class="list-row-main">
              <div class="list-row-title">WebView2 Developer Tools</div>
              <div class="list-row-meta">Inspect DOM, network requests, console logs, and performance.</div>
            </div>
            <span class="badge completed">Built-in</span>
            <button id="ext-open-dt" class="btn btn-primary">Launch</button>
          </div>
        </div>
      </div>
    `;
    $("ext-toggle-shield").addEventListener("click", () => {
      send({
        type: "update_settings",
        settings: { ...state.settings, block_trackers: !state.settings.block_trackers },
      });
    });
    $("ext-open-dt").addEventListener("click", () => send({ type: "open_dev_tools" }));
  }

  function renderSettingsPanel() {
    const s = state.settings;
    const engineOptions = state.search_engines
      .map(
        (e) =>
          `<option value="${escapeHtml(e.id)}" ${e.id === s.search_engine_id ? "selected" : ""}>${escapeHtml(e.name)}</option>`
      )
      .join("");
    viewPanel.innerHTML = `
      <div class="panel-inner">
        <div class="panel-header">
          <div>
            <h2 class="panel-title">Settings</h2>
            <p class="panel-subtitle">Customize your Open Browser experience</p>
          </div>
        </div>

        <div class="settings-group">
          <div class="settings-group-title">Search & Home</div>
          <div class="setting-row">
            <div>
              <div class="setting-label">Default search engine</div>
              <div class="setting-desc">Used in the address bar and Home page search</div>
            </div>
            <select id="set-engine" class="setting-select">${engineOptions}</select>
          </div>
          <div class="setting-row">
            <div>
              <div class="setting-label">Widget location</div>
              <div class="setting-desc">City displayed on the Home screen widget</div>
            </div>
            <input id="set-city" class="setting-input" type="text" value="${escapeHtml(s.city)}" />
          </div>
        </div>

        <div class="settings-group">
          <div class="settings-group-title">Appearance & Layout</div>
          <div class="setting-row">
            <div>
              <div class="setting-label">Show bookmarks bar</div>
              <div class="setting-desc">Display pinned bookmarks beneath the address bar</div>
            </div>
            <button id="tog-bmbar" class="toggle ${s.show_bookmarks_bar ? "on" : ""}" aria-label="Toggle bookmarks bar"></button>
          </div>
          <div class="setting-row">
            <div>
              <div class="setting-label">Show left sidebar</div>
              <div class="setting-desc">Quick navigation for Home, Bookmarks, History & Settings</div>
            </div>
            <button id="tog-sidebar" class="toggle ${s.show_sidebar ? "on" : ""}" aria-label="Toggle sidebar"></button>
          </div>
          <div class="setting-row">
            <div>
              <div class="setting-label">Show bottom status bar</div>
              <div class="setting-desc">Connection security, zoom controls, and fullscreen toggle</div>
            </div>
            <button id="tog-status" class="toggle ${s.show_status_bar ? "on" : ""}" aria-label="Toggle status bar"></button>
          </div>
        </div>

        <div class="settings-group">
          <div class="settings-group-title">About</div>
          <div class="setting-row">
            <div style="display:flex;align-items:center;gap:14px;">
              <img src="logo-icon.png" alt="Open Browser" style="width:42px;height:42px;border-radius:10px;" />
              <div>
                <div class="setting-label">Open Browser v${escapeHtml(state.app_version)}</div>
                <div class="setting-desc">Browse Beyond Limits · Built by Open Soft with Rust & Microsoft WebView2</div>
              </div>
            </div>
          </div>
        </div>
      </div>
    `;

    $("set-engine").addEventListener("change", (e) => {
      send({ type: "update_settings", settings: { ...s, search_engine_id: e.target.value } });
    });
    $("set-city").addEventListener("change", (e) => {
      send({ type: "update_settings", settings: { ...s, city: e.target.value.trim() || "Cairo, Egypt" } });
    });
    $("tog-bmbar").addEventListener("click", () => {
      send({ type: "update_settings", settings: { ...s, show_bookmarks_bar: !s.show_bookmarks_bar } });
    });
    $("tog-sidebar").addEventListener("click", () => {
      send({ type: "update_settings", settings: { ...s, show_sidebar: !s.show_sidebar } });
    });
    $("tog-status").addEventListener("click", () => {
      send({ type: "update_settings", settings: { ...s, show_status_bar: !s.show_status_bar } });
    });
  }

  function renderStatusBar() {
    statusbar.classList.toggle("hidden", !state.settings.show_status_bar || state.is_fullscreen);
    const active = getActiveTab();
    const sec = active ? active.security : "internal";
    statusSecurity.className = "status-security " + sec;
    if (sec === "secure") {
      statusSecurityText.textContent = "Secure Connection";
    } else if (sec === "insecure") {
      statusSecurityText.textContent = "Not Secure";
    } else {
      statusSecurityText.textContent = "Open Browser · Local";
    }

    const zoom = active ? Math.round(active.zoom * 100) : 100;
    btnZoom.textContent = `${zoom}%`;

    if (state.status_message) {
      statusMessage.textContent = state.status_message;
      clearTimeout(statusTimer);
      statusTimer = setTimeout(() => {
        statusMessage.textContent = "";
      }, 3000);
    }
  }

  function renderAll() {
    if (!state) return;
    renderTabs();
    renderToolbar();
    renderBookmarksBar();
    renderSidebar();
    renderPanel();
    renderStatusBar();
    syncViewport();
  }

  // Menus & Modals
  function openMenu(items, x, y) {
    menuPopover.innerHTML = "";
    if (typeof x === "number") {
      menuPopover.style.right = "auto";
      menuPopover.style.left = Math.min(x, window.innerWidth - 245) + "px";
    } else {
      menuPopover.style.left = "auto";
      menuPopover.style.right = "10px";
    }
    menuPopover.style.top = (y || 82) + "px";

    for (const item of items) {
      if (item === "sep") {
        const sep = document.createElement("div");
        sep.className = "menu-sep";
        menuPopover.appendChild(sep);
        continue;
      }
      const btn = document.createElement("button");
      btn.className = "menu-item";
      btn.innerHTML = `<span>${escapeHtml(item.label)}</span>${item.shortcut ? `<span class="menu-shortcut">${escapeHtml(item.shortcut)}</span>` : ""}`;
      btn.addEventListener("click", () => {
        closeMenu();
        item.action();
      });
      menuPopover.appendChild(btn);
    }
    menuOpen = true;
    menuPopover.classList.remove("hidden");
    syncViewport();
  }

  function closeMenu() {
    if (!menuOpen) return;
    menuOpen = false;
    menuPopover.classList.add("hidden");
    syncViewport();
  }

  function openModal(html, onBind) {
    modalCard.innerHTML = html;
    modalOpen = true;
    modalBackdrop.classList.remove("hidden");
    syncViewport();
    onBind(closeModal);
  }

  function closeModal() {
    if (!modalOpen) return;
    modalOpen = false;
    modalBackdrop.classList.add("hidden");
    syncViewport();
  }

  function openAddSiteModal() {
    openModal(
      `
      <div class="modal-title">Add Quick Site</div>
      <div class="field"><label>Name</label><input id="ms-title" type="text" placeholder="e.g. Open Soft" /></div>
      <div class="field"><label>URL</label><input id="ms-url" type="text" placeholder="https://example.com" /></div>
      <div class="modal-footer">
        <button id="ms-cancel" class="btn">Cancel</button>
        <button id="ms-save" class="btn btn-primary">Add Site</button>
      </div>
      `,
      (close) => {
        $("ms-title").focus();
        $("ms-cancel").addEventListener("click", close);
        $("ms-save").addEventListener("click", () => {
          const url = $("ms-url").value.trim();
          if (!url) return;
          send({ type: "add_quick_site", title: $("ms-title").value.trim(), url });
          close();
        });
      }
    );
  }

  function openAddBookmarkModal() {
    const active = getActiveTab();
    openModal(
      `
      <div class="modal-title">Add Bookmark</div>
      <div class="field"><label>Title</label><input id="mb-title" type="text" value="${escapeHtml(active && !active.is_internal ? active.title : "")}" placeholder="Page title" /></div>
      <div class="field"><label>URL</label><input id="mb-url" type="text" value="${escapeHtml(active && !active.is_internal ? active.url : "")}" placeholder="https://example.com" /></div>
      <div class="field"><label>Folder</label><input id="mb-folder" type="text" value="General" placeholder="General" /></div>
      <div class="modal-footer">
        <button id="mb-cancel" class="btn">Cancel</button>
        <button id="mb-save" class="btn btn-primary">Save Bookmark</button>
      </div>
      `,
      (close) => {
        $("mb-title").focus();
        $("mb-cancel").addEventListener("click", close);
        $("mb-save").addEventListener("click", () => {
          const url = $("mb-url").value.trim();
          if (!url) return;
          send({
            type: "add_bookmark",
            title: $("mb-title").value.trim(),
            url,
            folder: $("mb-folder").value.trim() || "General",
          });
          close();
        });
      }
    );
  }

  // Omnibox suggestions
  function updateSuggestions(query) {
    if (!state || !omniboxFocused) {
      omniboxSuggestions.classList.add("hidden");
      return;
    }
    const q = query.trim().toLowerCase();
    if (!q) {
      omniboxSuggestions.classList.add("hidden");
      syncViewport();
      return;
    }
    const hits = [];
    const seen = new Set();
    for (const b of state.bookmarks) {
      if (b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q)) {
        hits.push({ title: b.title, url: b.url, kind: "bookmark" });
        seen.add(b.url);
      }
    }
    for (const h of state.history) {
      if (hits.length >= 6) break;
      if (!seen.has(h.url) && (h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q))) {
        hits.push({ title: h.title, url: h.url, kind: "history" });
        seen.add(h.url);
      }
    }
    if (!hits.length) {
      omniboxSuggestions.classList.add("hidden");
      syncViewport();
      return;
    }
    omniboxSuggestions.innerHTML = hits
      .slice(0, 6)
      .map(
        (h) => `
        <div class="suggestion-item" data-url="${escapeHtml(h.url)}">
          <svg viewBox="0 0 24 24">${
            h.kind === "bookmark"
              ? `<path d="M12 2.8l2.85 5.77 6.37.93-4.61 4.49 1.09 6.35L12 17.34 6.3 20.34l1.09-6.35L2.78 9.5l6.37-.93L12 2.8z"/>`
              : `<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>`
          }</svg>
          <span class="suggestion-title">${escapeHtml(h.title)}</span>
          <span class="suggestion-url">${escapeHtml(h.url)}</span>
        </div>
      `
      )
      .join("");
    omniboxSuggestions.querySelectorAll(".suggestion-item").forEach((row) => {
      row.addEventListener("mousedown", (e) => {
        e.preventDefault();
        omniboxInput.value = row.dataset.url;
        omniboxSuggestions.classList.add("hidden");
        omniboxInput.blur();
        send({ type: "navigate", input: row.dataset.url });
      });
    });
    omniboxSuggestions.classList.remove("hidden");
    syncViewport();
  }

  // Event Wiring
  btnNewTab.addEventListener("click", () => send({ type: "new_tab" }));
  winMin.addEventListener("click", () => send({ type: "window_minimize" }));
  winMax.addEventListener("click", () => send({ type: "window_toggle_maximize" }));
  winClose.addEventListener("click", () => send({ type: "window_close" }));

  titlebarDrag.addEventListener("mousedown", (e) => {
    if (e.button === 0 && e.detail === 1) {
      send({ type: "window_start_drag" });
    }
  });
  titlebarDrag.addEventListener("dblclick", () => send({ type: "window_toggle_maximize" }));

  btnBack.addEventListener("click", () => send({ type: "go_back" }));
  btnForward.addEventListener("click", () => send({ type: "go_forward" }));
  btnReload.addEventListener("click", () => send({ type: "reload" }));
  btnHome.addEventListener("click", () => send({ type: "go_home" }));

  omniboxInput.addEventListener("focus", () => {
    omniboxFocused = true;
    omniboxInput.select();
  });
  omniboxInput.addEventListener("blur", () => {
    omniboxFocused = false;
    setTimeout(() => {
      omniboxSuggestions.classList.add("hidden");
      syncViewport();
    }, 120);
  });
  omniboxInput.addEventListener("input", () => updateSuggestions(omniboxInput.value));
  omniboxInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      const val = omniboxInput.value.trim();
      omniboxSuggestions.classList.add("hidden");
      omniboxInput.blur();
      send({ type: "navigate", input: val || "open://home" });
    } else if (e.key === "Escape") {
      omniboxSuggestions.classList.add("hidden");
      omniboxInput.blur();
      renderToolbar();
    }
  });
  omniboxGo.addEventListener("click", () => {
    const val = omniboxInput.value.trim();
    if (val) send({ type: "navigate", input: val });
  });

  btnBookmark.addEventListener("click", () => send({ type: "toggle_bookmark" }));
  btnExtensions.addEventListener("click", () => {
    const next = state.active_panel === "extensions" ? null : "extensions";
    send({ type: "set_panel", panel: next });
  });
  btnProfile.addEventListener("click", () => {
    openMenu([
      { label: "Open Soft Profile", action: () => send({ type: "set_panel", panel: "settings" }) },
      "sep",
      { label: "Bookmarks", shortcut: "Ctrl+Shift+B", action: () => send({ type: "set_panel", panel: "bookmarks" }) },
      { label: "History", shortcut: "Ctrl+H", action: () => send({ type: "set_panel", panel: "history" }) },
      { label: "Downloads", shortcut: "Ctrl+J", action: () => send({ type: "set_panel", panel: "downloads" }) },
    ]);
  });
  btnMenu.addEventListener("click", () => {
    if (menuOpen) {
      closeMenu();
      return;
    }
    openMenu([
      { label: "New tab", shortcut: "Ctrl+T", action: () => send({ type: "new_tab" }) },
      { label: "Go Home", action: () => send({ type: "go_home" }) },
      "sep",
      { label: "Bookmarks", shortcut: "Ctrl+Shift+B", action: () => send({ type: "set_panel", panel: "bookmarks" }) },
      { label: "History", shortcut: "Ctrl+H", action: () => send({ type: "set_panel", panel: "history" }) },
      { label: "Downloads", shortcut: "Ctrl+J", action: () => send({ type: "set_panel", panel: "downloads" }) },
      { label: "Extensions", action: () => send({ type: "set_panel", panel: "extensions" }) },
      "sep",
      { label: "Zoom In", shortcut: "Ctrl++", action: () => send({ type: "zoom_in" }) },
      { label: "Zoom Out", shortcut: "Ctrl+-", action: () => send({ type: "zoom_out" }) },
      { label: "Reset Zoom", shortcut: "Ctrl+0", action: () => send({ type: "zoom_reset" }) },
      { label: "Developer Tools", shortcut: "F12", action: () => send({ type: "open_dev_tools" }) },
      "sep",
      { label: "Settings", action: () => send({ type: "set_panel", panel: "settings" }) },
      { label: "Exit", action: () => send({ type: "window_close" }) },
    ]);
  });

  sidebar.querySelectorAll(".side-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.panel;
      if (target === "home") {
        send({ type: "go_home" });
      } else {
        const next = state.active_panel === target ? null : target;
        send({ type: "set_panel", panel: next });
      }
    });
  });

  homeSearchForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const val = homeSearchInput.value.trim();
    if (!val) return;
    homeSearchInput.value = "";
    send({ type: "navigate", input: val });
  });

  btnZoom.addEventListener("click", () => send({ type: "zoom_reset" }));
  btnFullscreen.addEventListener("click", () => send({ type: "toggle_fullscreen" }));

  document.addEventListener("click", (e) => {
    if (menuOpen && !menuPopover.contains(e.target) && !e.target.closest("#btn-menu") && !e.target.closest("#btn-profile")) {
      closeMenu();
    }
  });
  modalBackdrop.addEventListener("click", (e) => {
    if (e.target === modalBackdrop) closeModal();
  });

  // Keyboard shortcuts
  window.addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.key.toLowerCase() === "t") {
      e.preventDefault();
      send({ type: "new_tab" });
    } else if (e.ctrlKey && e.key.toLowerCase() === "w") {
      e.preventDefault();
      const active = getActiveTab();
      if (active) send({ type: "close_tab", tab_id: active.id });
    } else if (e.ctrlKey && e.key.toLowerCase() === "l") {
      e.preventDefault();
      omniboxInput.focus();
      omniboxInput.select();
    } else if (e.ctrlKey && e.key.toLowerCase() === "r") {
      e.preventDefault();
      send({ type: "reload" });
    } else if (e.ctrlKey && e.key.toLowerCase() === "d") {
      e.preventDefault();
      send({ type: "toggle_bookmark" });
    } else if (e.ctrlKey && e.key.toLowerCase() === "h") {
      e.preventDefault();
      send({ type: "set_panel", panel: "history" });
    } else if (e.ctrlKey && e.key.toLowerCase() === "j") {
      e.preventDefault();
      send({ type: "set_panel", panel: "downloads" });
    } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "b") {
      e.preventDefault();
      send({ type: "set_panel", panel: "bookmarks" });
    } else if (e.ctrlKey && (e.key === "=" || e.key === "+")) {
      e.preventDefault();
      send({ type: "zoom_in" });
    } else if (e.ctrlKey && e.key === "-") {
      e.preventDefault();
      send({ type: "zoom_out" });
    } else if (e.ctrlKey && e.key === "0") {
      e.preventDefault();
      send({ type: "zoom_reset" });
    } else if (e.key === "F11") {
      e.preventDefault();
      send({ type: "toggle_fullscreen" });
    } else if (e.key === "F12") {
      e.preventDefault();
      send({ type: "open_dev_tools" });
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      send({ type: "go_back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      send({ type: "go_forward" });
    } else if (e.key === "Escape") {
      closeMenu();
      closeModal();
    }
  });

  window.addEventListener("resize", () => syncViewport());
  const ro = new ResizeObserver(() => syncViewport());
  ro.observe(viewportEl);

  // State receiver from Rust backend
  window.__OPEN_BROWSER_STATE__ = (next) => {
    state = next;
    renderAll();
  };

  updateClock();
  setInterval(updateClock, 30000);
  send({ type: "ready" });
})();
