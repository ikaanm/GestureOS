# GestureOS

GestureOS Stage 1 is a Windows 11 desktop window switcher built with Tauri 2, Rust, React, TypeScript, and Vite. It lists visible top-level windows, restores minimized windows, and asks Windows to bring a selected window to the foreground. Closing the main window hides it to the system tray.

## Run on Windows 11

Install the Rust MSVC toolchain, Node.js, Microsoft C++ Build Tools, and WebView2. Then, from the repository root:

```powershell
npm install
npm run tauri dev
```

Build an installer with:

```powershell
npm run tauri build
```

The default global shortcut is `Ctrl+Shift+Space`. It can be turned off from the interface or tray menu. If Windows or another application rejects registration, GestureOS stays open and reports the shortcut as unavailable.

## Current scope

- Window enumeration, title filtering, self-process exclusion, and activation live in `src-tauri/src/window_manager.rs`.
- Tray, hotkey, and typed IPC commands are split into their own Rust modules.
- The UI has mouse selection, search, arrow-key navigation, Enter activation, and Escape-to-hide.
- No camera, computer vision, network requests, administrator elevation, or startup registration is included.
- Windows may refuse foreground activation for security reasons. GestureOS returns an error in that case and does not try to bypass the restriction.

Stage 2 can connect a gesture recognition module to the same independent window manager API.


## Windows lifecycle / Alt + Copilot

The Windows build uses a single-instance plugin. Starting another copy requests
that the existing window be restored. The title-bar X, the minimize button
and the in-app X hide the window; left-click the tray icon to restore it, and right-click > Exit to quit.
Camera capture and gestures keep running while the window is hidden; use Stop
Camera in the window or Exit in the tray to turn them off. The default Ctrl+Shift+Space
shortcut remains available.

Alt + Copilot toggles GestureOS: it starts the app in the tray (camera and
gestures on, no window; `gestureos.exe --tray`), and when the app is already
running (visible or in the tray) it quits it completely. Running
`gestureos.exe --exit` does the same from a script.

For Alt + Copilot, install the optional hotkey helper against the **newly built**
executable. Close older running copies before rebuilding or reinstalling.

```powershell
npm ci
npm run build
npm run test:gestures
npm run tauri build
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\Set-GestureOSHotkey.ps1 -Install -AppPath .\src-tauri\target\release\gestureos.exe
```
Adjust AppPath if you use a custom Cargo target directory. The helper's startup
shortcut is per-user and should be replaced by reinstalling it after a rebuild.
Use -UseWinC only for keyboards which send Win+C instead of Win+Shift+F23.
The installation check verifies that Windows accepts the keyboard hook, not
that the physical Copilot key emits the expected sequence. Some firmware,
Windows shortcuts, AltGr layouts, or other remappers may require a different
binding. The helper intercepts the configured chord only; no key logging or
network access is added.

### Manual acceptance (Windows 11, physical keyboard)

- Launch the new exe ten times; with one running, repeated launches should
  restore the same window rather than create duplicate tray icons.
- Close via both X buttons; the window should disappear, the tray icon should
  stay, and gestures should keep working. Restore via tray and Ctrl+Shift+Space.
- Repeat hide/restore twenty times, including while requesting camera permission
  and changing brightness. The UI should not freeze.
- With the helper installed, try both left and right Alt + physical Copilot
  key from a different application, with GestureOS closed, visible and hidden.
  The expected result is one restored GestureOS window, not a browser page.
- Confirm regular Copilot without Alt and unrelated shortcuts remain unchanged.
- Test V-sign/Alt+Tab, volume and brightness; confirm no stuck Alt after hiding.
- Right-click the tray and select Exit; the app should terminate and release
  camera and hotkey resources. The separate helper stays available to reopen it.

The single-instance dependency is new; the first Cargo build resolves and
updates Cargo.lock. Commit the generated lockfile after a successful Windows
build. This checklist is not a claim that physical Windows tests have passed.

## License

MIT. See [LICENSE](LICENSE).
