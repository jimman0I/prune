// Points the Download buttons straight at the latest installer and shows its
// version and size. If GitHub cannot be reached, the buttons keep their
// fallback link to the latest release page, which always works.
(async () => {
  const buttons = document.querySelectorAll("[data-download]");
  const labels = document.querySelectorAll("[data-version]");
  if (!buttons.length) return;
  try {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 5000);
    const res = await fetch("https://api.github.com/repos/jimman0I/prune/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
      signal: controller.signal,
    });
    clearTimeout(timer);
    if (!res.ok) return;
    const release = await res.json();
    const installer = (release.assets || []).find((a) => /^Prune-Setup-.*\.exe$/.test(a.name));
    if (!installer) return;
    const version = String(release.tag_name || "").replace(/^v/, "");
    const mb = Math.round(installer.size / (1024 * 1024));
    buttons.forEach((b) => { b.href = installer.browser_download_url; });
    labels.forEach((l) => { l.textContent = `Version ${version}, ${mb} MB`; });
  } catch {
    // Offline or rate-limited: the release page link stays.
  }
})();
