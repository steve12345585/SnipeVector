# Snipe Vector — branding assets and items still needed

Generated during the VectorCraft → Snipe Vector rebrand pass (uncommitted).
Every item below is either an image/asset that still shows or references the
old brand, an external service config that still points upstream, or a
blocked dependency. Delete sections as they are resolved.

## Deleted (POTATO-approved)

The 8 `docs/brand/artcraft-*` files (ArtCraft trademark marks) were removed via
`git rm` after the Snipe replacements were placed. Recoverable from git history
if ever needed for provenance. `docs/brand/` now holds only
`LICENSE-brand.txt`, `snipe-vector-icon.png`, `snipe-vector-wordmark.png`.

## Needs replacement artwork

| Path | State | What is needed |
|---|---|---|
| `assets/app-icon/snipevector-nightly.png` | Still the old engraved-dragon tile | Nightly recolor of the new SV/scope emblem. `packaging/nightly-icons.py` recolors from the stable tile — needs the nightly palette decision for the new art, then rerun. |
| `assets/app-icon/snipevector-nightly-1024.png` | same | same |
| `assets/app-icon/snipevector-nightly.ico` | same | same |
| `assets/app-icon/snipevector-nightly.icns` | same | same |
| `assets/app-icon/snipevector.svg`, `snipevector-small.svg` | Interim SVGs that embed the PNG raster | True vector traces of the emblem (source PSD exists in the asset export). `packaging/icons.sh` also expects a full-bleed `viewBox="0 0 512 512"` master — the new emblem is transparent-background style, so icons.sh will need a padded variant or a rule update before it round-trips. |
| `docs/images/shot-1-neon.png` … `shot-7-dimensions.png` (7 files) | Screenshots of the pre-rename VectorCraft UI | Re-capture under Snipe Vector once a build runs. Referenced by `packaging/linux/*.metainfo.xml.in` and the README/docs. |
| `docs/images/dusk-poster.png` | Rendered output of `examples/dusk-poster.snipevector` — art itself is unbranded | Re-render optional (low priority; contains no wordmark). |

## External-service config still pointing upstream

| Path | Issue | Decision needed |
|---|---|---|
| `sonar-project.properties` | `sonar.organization=storytold`, `sonar.projectKey=storytold_snipevector` | Create a Snipe SonarCloud org and repoint, or drop the Sonar workflow. |
| `discord.gg/vs3eh5YhX` invite | Still referenced in `apps/snipevector/src/host_services.rs`, `packaging/windows/snipevector.wxs`, `packaging/linux/*.metainfo.xml.in`, and `crates/ui-egui/src/i18n/*.tsv` | Create a Snipe Discord and swap the invite, or remove the links. Left unchanged — no replacement exists. |
| `craft.artcraft` theme-registry ID (`crates/theme*/`) | Resolved inside `craft-theme` in snipe-libs | Belongs to the snipe-libs rebrand pass; changing it here breaks the lookup. |

## Dependency state (build, not artwork)

| Item | State |
|---|---|
| `Cargo.toml` pins `snipe-libs` rev `9af453825511e9890d715591c26b534169cf7c9a` | That rev is the `snipe-sync` branch in the local `snipe-libs-ff07` checkout: upstream `storytold/craft-libs` main + Snipe's 3 own commits + repoint commits. **It does not exist on the remote until `snipe-libs` is pushed.** Cargo will not resolve it until then. |
| `Cargo.lock` | Regenerated against that rev. No `storytold` sources remain — every git dep resolves from a `steve12345585/snipe-*` fork. |
| Upstream deps | All forked: acadrust, harfbuzz, indd-utils, winprint.rs (and vectorcraft→SnipeVector, egui, winit, ai-integrations). |
| `crates/plugins/tests/fixtures/desaturate.wasm` | Binary test fixture built from the old crate names; contains `vectorcraft` strings. Rebuild from source when a Rust toolchain is available. |

## Done in this pass (for reference)

- Full identifier sweep: `vectorcraft` → `snipevector`, `VectorCraft` → `Snipe Vector`, `ai.storyteller.vectorcraft` → `com.snipebrowser.snipe-vector` across 2,589 files + 39 path renames.
- File format: writes `.snipevector`; reads `.snipevector`, `.vectorcraft`, `.drawcraft`. EPS markers write Snipe, read both. `VectorCraftData` portable-dir fallback kept.
- New icons generated from `SNIPEVector-icon.png` / `SNIPEVector-WORD.png`: all hicolor PNGs, `.ico`, `.icns`, `snipevector-1024.png`, `snipevector-macos-512.png`, `docs/brand/snipe-vector-wordmark.png`, `snipe-vector-icon.png`.
- `NOTICE`, `README.md`, `assets/app-icon/*`, `docs/brand/LICENSE-brand.txt`, `ASSETS.md` rewritten for Snipe marks.
- Preserved compat tokens (deliberate): `craft-vectorcraft-format` crate name (lives in snipe-libs), `%VectorCraft_BeginData:`/`%VectorCraft_EndData` read-side EPS markers, `format: "vectorcraft"` JSON envelope marker (flip belongs to a libs pass).
