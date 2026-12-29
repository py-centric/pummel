# Software Bill of Materials (SBOM): pummel

| Field | Value |
| --- | --- |
| Project | `pummel` |
| Portfolio | `foss` |
| Layer | `L0_foundations` |
| Version | `1.0.0` |
| Project License | `Apache-2.0` |
| GA Status | GA Ready |
| Upstream Repository | https://github.com/py-centric/pummel |
| Generated At | `2026-12-29T00:08:53Z` |
| Scanners | `trivy 0.77.0 + syft 1.57.2` (trivy+syft) |
| CVE Scan Status | `offline-scanned` |
| Machine-Readable Exports | `sbom.cdx.json` (CycloneDX 1.5 merged), `sbom.spdx.json` (SPDX 2.3) |

## Summary

| Metric | Count |
| --- | ---: |
| Total Components | 1168 |
| Direct Dependencies | 69 |
| Transitive Dependencies | 1099 |
| Permissive Licenses | 1081 |
| Weak Copyleft Licenses | 16 |
| Strong Copyleft Licenses | 0 |
| Unknown / Unasserted Licenses | 71 |

## Ecosystem Breakdown

| Ecosystem | Components |
| --- | ---: |
| `cargo` | 809 |
| `github-actions` | 1 |
| `go` | 13 |
| `npm` | 285 |
| `other` | 16 |
| `pypi` | 44 |

## Dependency Inventory

| Name | Version | Ecosystem | Scope | License | Tier | Source |
| --- | --- | --- | --- | --- | --- | --- |
| `async-stream` | `0.3.6` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `axum` | `0.7.9` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `axum` | `0.8.9` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `chrono` | `0.4.45` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `clap` | `4.6.10` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `csv` | `1.4.0` | `cargo` | `direct` | `Unlicense/MIT` | `unknown` | `trivy+syft` |
| `fake` | `2.10.0` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `futures-util` | `0.3.34` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `goose` | `0.18.1` | `cargo` | `direct` | `Apache-2.0` | `permissive` | `trivy+syft` |
| `influxdb` | `0.8.0` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `ntest` | `0.9.5` | `cargo` | `direct` | `MIT` | `permissive` | `syft` |
| `prost` | `0.13.5` | `cargo` | `direct` | `Apache-2.0` | `permissive` | `trivy+syft` |
| `prost-reflect` | `0.14.7` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `prost-types` | `0.13.5` | `cargo` | `direct` | `Apache-2.0` | `permissive` | `trivy+syft` |
| `regex` | `1.13.2` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `reqwest` | `0.12.28` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `reqwest` | `0.13.5` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `rusqlite` | `0.43.0` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `serde` | `1.0.229` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `serde_json` | `1.0.157` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `serde_json_path` | `0.7.2` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `serde_yaml` | `0.9.34+deprecated` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `sxd-document` | `0.3.2` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `sxd-xpath` | `0.4.2` | `cargo` | `direct` | `MIT/Apache-2.0` | `permissive` | `trivy+syft` |
| `tempfile` | `3.27.0` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `thiserror` | `1.0.69` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `thiserror` | `2.0.21` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `tokio` | `1.54.1` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tokio-stream` | `0.1.19` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tokio-tungstenite` | `0.26.2` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tokio-tungstenite` | `0.27.0` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tokio-tungstenite` | `0.29.0` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `toml` | `0.8.23` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `toml` | `1.2.3+spec-1.1.0` | `cargo` | `direct` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `tonic` | `0.12.3` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tonic-build` | `0.12.3` | `cargo` | `direct` | `MIT` | `permissive` | `syft` |
| `tonic-reflection` | `0.12.3` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tower` | `0.4.13` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tower` | `0.5.3` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tower-http` | `0.6.11` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tracing` | `0.1.44` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tracing-subscriber` | `0.3.23` | `cargo` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `uuid` | `1.29.3` | `cargo` | `direct` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `@tailwindcss/vite` | `4.3.3` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `@types/node` | `22.14.0` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `@types/react` | `19.3.0` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `@types/react-dom` | `19.3.0` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `@vitejs/plugin-react` | `6.1.1` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `autoprefixer` | `10.4.21` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `dotenv` | `17.4.2` | `npm` | `direct` | `BSD-2-Clause` | `permissive` | `trivy+syft` |
| `esbuild` | `0.25.0` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `lucide-react` | `1.77.0` | `npm` | `direct` | `ISC` | `permissive` | `trivy+syft` |
| `lucide-react` | `1.79.0` | `npm` | `direct` | `ISC` | `permissive` | `trivy+syft` |
| `motion` | `12.43.0` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `node` | `22.20.5` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `plugin-react` | `6.3.0` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `react` | `19.3.1` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `react-dom` | `19.3.1` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `react-is` | `19.3.1` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `react-router-dom` | `7.18.6` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `react-router-dom` | `7.18.7` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `recharts` | `3.11.0` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tailwindcss` | `4.3.5` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `toml` | `4.1.2` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `tsx` | `4.21.0` | `npm` | `direct` | `MIT` | `permissive` | `manifest` |
| `typescript` | `7.0.2` | `npm` | `direct` | `Apache-2.0` | `permissive` | `manifest` |
| `uuid` | `14.0.1` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `vite` | `4.3.5` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `vite` | `8.3.8` | `npm` | `direct` | `MIT` | `permissive` | `trivy+syft` |
| `accesskit` | `0.24.1` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `accesskit_atspi_common` | `0.19.1` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `accesskit_consumer` | `0.38.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `accesskit_macos` | `0.26.3` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `accesskit_unix` | `0.22.1` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `accesskit_windows` | `0.34.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `addr2line` | `0.27.1` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `adler2` | `2.0.1` | `cargo` | `transitive` | `0BSD OR MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `aes` | `0.8.4` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `ahash` | `0.8.14` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `aho-corasick` | `1.1.5` | `cargo` | `transitive` | `Unlicense OR MIT` | `permissive` | `trivy+syft` |
| `aligned` | `0.4.3` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `aligned-vec` | `0.6.4` | `cargo` | `transitive` | `MIT` | `permissive` | `trivy+syft` |
| `allocator-api2` | `0.2.22` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `android_system_properties` | `0.1.6` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anstream` | `1.0.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anstyle` | `1.0.14` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anstyle-parse` | `1.0.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anstyle-query` | `1.1.5` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anstyle-wincon` | `3.0.11` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `anyhow` | `1.0.105` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `arbitrary` | `1.5.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `arg_enum_proc_macro` | `0.3.4` | `cargo` | `transitive` | `MIT` | `permissive` | `trivy+syft` |
| `arrayref` | `0.3.9` | `cargo` | `transitive` | `BSD-2-Clause` | `permissive` | `trivy+syft` |
| `arrayvec` | `0.7.8` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `as-raw-xcb-connection` | `1.0.1` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `as-slice` | `0.2.1` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `ash` | `0.38.0+1.3.281` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `ashpd` | `0.13.13` | `cargo` | `transitive` | `MIT` | `permissive` | `trivy+syft` |
| `async-broadcast` | `0.7.2` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `async-channel` | `2.5.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-compression` | `0.4.54` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `async-executor` | `1.14.1` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-fs` | `2.2.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-io` | `2.6.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-lock` | `3.5.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-net` | `2.0.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-process` | `2.5.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-recursion` | `1.2.0` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `async-signal` | `0.2.14` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-stream-impl` | `0.3.6` | `cargo` | `transitive` | `MIT` | `permissive` | `trivy+syft` |
| `async-task` | `4.7.1` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `async-trait` | `0.1.92` | `cargo` | `transitive` | `MIT OR Apache-2.0` | `permissive` | `trivy+syft` |
| `atomic-waker` | `1.1.2` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `atspi` | `0.29.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `atspi-common` | `0.13.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `atspi-proxies` | `0.13.0` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `autocfg` | `1.5.1` | `cargo` | `transitive` | `Apache-2.0 OR MIT` | `permissive` | `trivy+syft` |
| `av-scenechange` | `0.14.1` | `cargo` | `transitive` | `MIT` | `permissive` | `trivy+syft` |
| `av1-grain` | `0.2.5` | `cargo` | `transitive` | `BSD-2-Clause` | `permissive` | `trivy+syft` |
| `avif-serialize` | `0.8.9` | `cargo` | `transitive` | `BSD-3-Clause` | `permissive` | `trivy+syft` |

Showing 120 of 1168 components. See `sbom.cdx.json` and `sbom.spdx.json` for the complete list.
