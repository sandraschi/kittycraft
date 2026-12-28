# KittyCraft -- Development & Quality Gates

**Last reviewed:** 2026-12-28

## Architecture

- `crates/kittycraft-core` (L1): 20-breed cat encyclopedia, matcher, media cats, candid cat problems, toxins, hospitals/insurance, SQLite store, LLM discovery & chat client, bundled skills. Zero UI dependencies.
- `crates/kittycraft-mcp` (L2): CLI + JSON-RPC 2.0 stdio MCP server exposing 12 tools and `skill://` resources. Zero UI dependencies.
- `crates/kittycraft-app` (L3): `eframe`/`egui` 0.37 desktop application with 40 embedded cat photos, resizable breed detail split, Light/Dark themes, `Ctrl+wheel` zoom, `Ctrl+J` advisor chat, `Ctrl+,` LLM Settings, and Help Center.
