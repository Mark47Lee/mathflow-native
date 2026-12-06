# Beta 1 release gates

- [ ] npm test / npm run check / npm run build
- [ ] cargo test on Windows; commit both lockfiles
- [ ] SQLite upgrade and backup/import on real user data (use a test copy)
- [ ] Real Plus-M first and second inference, cancellation, switch and idle unload
- [ ] All other models separately, on suitable hardware
- [ ] Word opens DOCX with editable fraction, root, scripts, matrix; verify contents
- [ ] Clipboard screenshot and photo crop
- [ ] Independent Python setup on a fresh Windows user profile
- [ ] NSIS build and installation/uninstallation; test preservation of data
- [ ] Offline test after setup
- [ ] Measure release build startup, idle RAM and recognition time vs previous release
- [ ] Before public stable: code signing strategy, updater keys and signed manifests, model integrity and licenses, accessibility, clean PC testing

Beta 1 intentionally excludes unverified ONNX migration. Never commit private signing keys, database files, Python venv, model cache, release output or local logs.
