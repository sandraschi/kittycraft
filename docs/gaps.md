# KittyCraft -- Known Gaps

**Last reviewed:** 2026-12-28

- [2026-12-28] UI strings in `kittycraft-app` were authored in German; `@id` command catalogs plus UI literal coverage (`i18n/en.tsv`, `i18n/de.tsv`, `i18n/en-XA.tsv`, `i18n/ar-XB.tsv`) pass `craft-gates.py`, and full bilingual EN/DE live UI switching is tracked for Tier 2.
- [2026-12-28] `cargo-llvm-cov` is not installed on the local host; coverage gate is skipped in `craft-gates.toml`.
- [2026-12-28] Headless egui GUI snapshot tests are tracked for Tier 2 (core + MCP have 20+ tests).
