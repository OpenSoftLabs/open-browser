(() => {
  "use strict";

  const send = (payload) => {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  };

  const $ = (id) => document.getElementById(id);

  let mode = "install";
  let installedExe = null;
  let autoLaunch = true;

  const screenWelcome = $("screen-welcome");
  const screenUninstall = $("screen-uninstall");
  const screenProgress = $("screen-progress");
  const screenDone = $("screen-done");

  function show(screen) {
    [screenWelcome, screenUninstall, screenProgress, screenDone].forEach((s) =>
      s.classList.add("hidden")
    );
    screen.classList.remove("hidden");
  }

  $("drag-area").addEventListener("mousedown", (e) => {
    if (e.button === 0) send({ type: "start_drag" });
  });
  $("btn-min").addEventListener("click", () => send({ type: "minimize" }));
  $("btn-close").addEventListener("click", () => send({ type: "close" }));

  $("btn-install").addEventListener("click", () => {
    const dir = $("install-dir").value.trim();
    if (!dir) return;
    autoLaunch = $("opt-launch").checked;
    $("prog-heading").textContent = "Installing Open Browser";
    show(screenProgress);
    send({
      type: "start_install",
      options: {
        install_dir: dir,
        desktop_shortcut: $("opt-desktop").checked,
        start_menu_shortcut: $("opt-startmenu").checked,
        launch_after: autoLaunch,
      },
    });
  });

  $("btn-uninst-cancel").addEventListener("click", () => send({ type: "close" }));
  $("btn-uninstall").addEventListener("click", () => {
    $("prog-heading").textContent = "Uninstalling Open Browser";
    show(screenProgress);
    send({ type: "start_uninstall" });
  });

  $("btn-done-close").addEventListener("click", () => send({ type: "close" }));
  $("btn-done-launch").addEventListener("click", () => {
    if (installedExe) {
      send({ type: "launch", exe_path: installedExe });
    } else {
      send({ type: "close" });
    }
  });

  window.__SETUP_INIT__ = (data) => {
    mode = data.mode;
    $("pill-version").textContent = `v${data.version}`;
    $("uninst-ver").textContent = `v${data.version}`;
    $("pill-size").textContent = `${data.payload_size_mb} MB · Windows x64`;
    $("install-dir").value = data.default_dir;

    if (mode === "uninstall") {
      $("tb-title").textContent = "Uninstall Open Browser";
      show(screenUninstall);
    } else {
      $("tb-title").textContent = "Open Browser Setup";
      show(screenWelcome);
    }
  };

  window.__SETUP_PROGRESS__ = (ev) => {
    $("prog-bar").style.width = `${ev.percent}%`;
    $("prog-percent").textContent = `${ev.percent}%`;
    $("prog-message").textContent = ev.message;

    if (ev.done) {
      installedExe = ev.exe_path || null;
      const doneIcon = $("done-icon");
      if (ev.error) {
        doneIcon.classList.add("error");
        doneIcon.innerHTML = `<svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></svg>`;
        $("done-title").textContent = "Something went wrong";
        $("done-subtitle").textContent = ev.error;
        $("btn-done-launch").classList.add("hidden");
      } else if (mode === "uninstall") {
        doneIcon.classList.remove("error");
        $("done-title").textContent = "Uninstalled";
        $("done-subtitle").textContent = "Open Browser has been removed from your PC.";
        $("btn-done-launch").classList.add("hidden");
      } else {
        doneIcon.classList.remove("error");
        $("done-title").textContent = "You're all set!";
        $("done-subtitle").textContent = "Open Browser is installed and ready to browse.";
        $("btn-done-launch").classList.remove("hidden");
        if (autoLaunch && installedExe) {
          setTimeout(() => send({ type: "launch", exe_path: installedExe }), 900);
        }
      }
      setTimeout(() => show(screenDone), 250);
    }
  };

  send({ type: "ready" });
})();
