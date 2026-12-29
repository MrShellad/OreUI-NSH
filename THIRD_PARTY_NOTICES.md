# Third-Party Notices & Attributions

`nsh-oreui` itself is licensed under the [MIT License](LICENSE). This project builds upon, integrates with, or draws design token references from the following open-source projects and resources.

---

## 1. Upstream Open-Source Projects

### Native Shell (`longbridge/nsh`)
- **Repository**: https://github.com/longbridge/nsh
- **License**: Apache License 2.0
- **Usage**: Core cross-platform UI engine, component macro/registry system (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-platform-windows`, `nsh-testing`, etc.), and runtime bindings.

### `katorlys/OreUI`
- **Repository**: https://github.com/katorlys/OreUI
- **License**: Mozilla Public License 2.0 (MPL-2.0)
- **Usage**: Reference for Layer 1 primitive color palettes and spacing/token values (`src/theme/primitive.rs`), as well as styling anatomy references for several controls (`Button`, `Select`/`Menu`, `Tag`, and `gallery/preview.html`).

### Rust Ecosystem Crates
Direct Rust dependencies declared in `Cargo.toml`:
- **`log`** (https://github.com/rust-lang/log) — Dual-licensed under MIT OR Apache-2.0
- **`serde_json`** (https://github.com/serde-rs/json) — Dual-licensed under MIT OR Apache-2.0

---

## 2. Optional External Fonts (Not Bundled)

To avoid proprietary font or asset redistribution issues, `nsh-oreui` defaults to copyright-safe system font fallback stacks (`system-ui`, `Segoe UI`, `Noto Sans`, etc.) and **does not bundle** any Minecraft proprietary fonts, textures, or game assets.

If you want a pixel-art aesthetic in your own application, you may optionally load open-source fonts externally via `ThemeProvider` or `OreTheme::resolve`:
- **Fusion Pixel Font** (https://github.com/TakWolf/fusion-pixel-font) — SIL Open Font License 1.1 (OFL-1.1)
- **GNU Unifont** (https://unifoundry.com/unifont/) — GNU GPL-2.0+ with Font Exception / SIL OFL-1.1

---

## 3. Trademark & Non-Affiliation Notice

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

Minecraft, Minecraft Bedrock Edition, and related names are trademarks of Mojang Synergies AB and/or Microsoft Corporation. `nsh-oreui` is an independent, unofficial community open-source UI library inspired by the visual and interaction language of Minecraft Bedrock Edition's Ore UI, re-implemented from scratch for Native Shell (`nsh`).
