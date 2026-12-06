# MathFlow Native 1.0.0-beta.1

Local-first mathematical workspace. Windows first. Rust / Tauri / Svelte / MathLive / SQLite / PaddleOCR CPU. No equation solving, no registration, no telemetry added. Existing app identifier `com.mathflow.native` and schema version 1 retained.

## Install over 0.5 (PowerShell)

1. Save current working changes in Git. Close the app and stop `tauri dev`. Make a database backup from 0.5 before updating (if 0.5 has not been installed, first test it or preserve the previous data). Work on `dev/1.0`, not main.
2. Extract the archive contents into the repository root. This is a complete source tree, not a patch; `.git`, Cargo.lock, package-lock.json, node_modules, venv and target are not included. Existing lockfiles should be retained and updated by the normal dependency commands.
3. In the project root:

```powershell
npm install
npm test
npm run check
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

For the first smoke test, reuse the previously tested Python (the existing environment is not modified):

```powershell
$env:MATHFLOW_PYTHON = "$HOME\OneDrive\Desktop\mathflow-starter\.venv\Scripts\python.exe"
& $env:MATHFLOW_PYTHON -m unittest discover -s tests -p 'test_*.py'
npm run tauri dev
```

To prepare an independent Python environment (requires installed Python 3.12 and internet for pip/model download):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-engine.ps1
Remove-Item Env:MATHFLOW_PYTHON -ErrorAction SilentlyContinue
npm run tauri dev
```

The script installs into `%LOCALAPPDATA%\com.mathflow.native\engine\venv`, not the system environment or Classic project. The optional `-UseProject` flag instead creates `engine/.venv` for development. A configured external interpreter via MATHFLOW_PYTHON takes precedence. A venv is not a standalone Python distribution and depends on the installed base interpreter. The model cache is PaddleX's existing user cache; first use may download weights. No auto-update service is enabled. Do not publish a stable release yet.

## What to test manually

- All 0.1–0.5 features: drawing/eraser, undo/redo, scaling, keyboard, PNG, SQLite save/history/search, draft recovery, themes, Floating Tools. Confirm 0.5 schema/IPC with old data. Test a library backup and imported formulas, duplicates excluded.
- Recognition: in Photo load `tests/fixtures/recognition-fraction.png` with Plus-M. Verify `\frac{2x+x^2}{x^2-3}`. Run twice within 110 seconds; second request should report model load 0 s if worker remained alive. Switch models, cancel active work, use manual release, wait over two minutes and repeat. Check Task Manager after closing. If anything fails, record the actual error. All five models selectable; no guarantee that Plus-L/UniMERNet fit the machine. The model remains in a child process until idle timeout (120s), manual release, switch, normal app exit or failure. A worker crash/timeout is surfaced. After abnormal termination a child may survive temporarily; not a process-tree isolation guarantee. Input/output temporary files are removed on success; OS crashes may leave remnants.
- Word: enter a fraction and root in MathLive, export to Word in result panel, open the printed path in Explorer/Word. Double-click the equation and edit numerator/denominator. Queue two different formulas and export queue. Word export uses presentation MathML converted to OMML via the Python standard library; supported structures include common tokens, fractions, radicals, scripts, limits and rectangular matrices. Some MathLive output tags or specialized styles may be rejected; layout/typography may differ. Unsupported nodes fail with an error rather than generating a plain-text formula. XML tests are not MS Word acceptance or roundtrip tests. Queue is session-only. Files go to application exports; no file picker or direct rich Word clipboard yet.
- Capture: in Windows press Win+Shift+S, select the area, return to MathFlow Photo/Ink and press Ctrl+V. Paste handles image file clipboard events only. No built-in global shortcut or screen overlay. Crop fields represent left/top/right/bottom boundaries as percentages of the original image; preview remains uncropped. Verify input recognition. Photo does not persist in draft.
- Backups: daily snapshot on opening (UTC day), plus manual backup. Library -> Show copies -> import formulas from an existing local copy. Import is transactional, keeps current records and draft, ignores trash, deduplicates exact latex/title/category/tags. Does not restore all database state or replace a corrupted live DB. Keep independent backups outside app storage. No automatic removal of old backups; check disk space. If live DB is corrupt, close all instances and restore manually from a verified copy after safeguarding the current database and sidecars.
- Offline: after successful model preparation, disconnect network and test. Offline PaddleOCR behavior depends on installed packages/model cache and has not been verified in this environment.

## Build Windows installer (after smoke tests)

```powershell
npm run tauri build
```

Tauri NSIS bundle configured under `src-tauri/target/release/bundle/nsis/` (actual path may vary with Cargo target settings). Python scripts and requirements packaged as resources, but Python itself, weights and PaddleOCR are not included. For a new PC, install Python 3.12 and run the packaged `engine/setup-engine.ps1` in the installation directory or use the script from source; restart app. The installer is unsigned at this stage, and no automatic installation of Python or automatic signed updating is enabled. Do not treat this as an offline full installer. Windows build pipeline checks committed lockfiles; run `npm install` and `cargo test` locally before committing the archive.

## Tests and known gaps

26 Node tests, 20 Python tests (Pillow, simulated model, file protocol, SQL, OMML XML), executed in the preparation environment. Rust source, Svelte production build, actual PaddleOCR, clipboard, Word rendering and installer have not been executed here. npm registry failed with EAI_AGAIN, cargo unavailable. Model manager download/deletion/integrity checks, full i18n, customizable/global shortcuts, direct rich Word paste, PNG rendering of typeset formulas (handwriting PNG works), installer onboarding, signed updates and ONNX remain future work. No claims about RAM/startup improvement without new measurements. No license chosen for distribution yet; review third-party package/model licenses before publishing. See `docs/BETA-CHECKLIST.md`.
