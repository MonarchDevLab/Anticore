---
title: "Installer stops Anticore before the reinstall page, not in the pre-install hook"
author: Monolith
date: 2026-12-23
branch: fix/installer-cleanup
cost: { minutes: 1, tokens: 4099 }
id: l-0a3d1a5e
scope: repo
status: active
src: agent
touches:
  - desktop/src-tauri/installer-hooks.nsi
  - desktop/src-tauri/installer/installer.nsi
---

## Decided
Stop the running app when the welcome page is left (at startup in passive mode), because the reinstall page runs the uninstaller of the old release before the pre-install hook. Newer versions replace files in place, because uninstalling first would drop the service and the DNS choice.
## Tried and ruled out
Stopping only in the pre-install hook: it fails with "Unable to uninstall!" while the service runs and leaves a half-removed install without its registry entry.
## Watch out
Theme every open page window, because the previous page still exists while the next one is shown; otherwise the finish page stays white.
In the code: desktop/src-tauri/installer-hooks.nsi, desktop/src-tauri/installer/installer.nsi (a changed copy of the Tauri 2.11.4 template; compare it when Tauri is updated).
