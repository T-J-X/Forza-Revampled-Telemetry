# Historical telemetry experiments

These four old development refs were audited against the current repair. They are obsolete or explicitly trial-only, not active merge candidates. Preserve their exact histories, not the old CI or renderer configuration. Each exact head is a direct parent; recover via git fetch origin refs/tags/archive/telemetry-obsolete-trials-20261226 and git switch -c work/<name> <original SHA>.

| Old ref | Original head | Reason |
|---|---|---|
| claude/ci-frames | [87cd40e96ac28287e85a634cdaa7f8c718b4225e](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/87cd40e96ac28287e85a634cdaa7f8c718b4225e) | Trial explicitly not for main; current preview exporter already has crop-first async save and regression. Old narrower CI and trial release constant not integrated. |
| claude/goldens-sheet-trial | [3a7fd9dfbd982afde1a10836365cbc0a6dd80e35](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/3a7fd9dfbd982afde1a10836365cbc0a6dd80e35) | Explicit never-to-merge trial. Preserve exact Faraday history and experimental golden checks. |
| claude/shared-2026-12-22 | [dd30cf14861de2b582dbaee440cfa8e2f98100dd](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/dd30cf14861de2b582dbaee440cfa8e2f98100dd) | Placement PR source and tests already integrated/evolved; old OSD history preserved, no overwrite of OpenCode Trial 11. |
| claude/train-6d79791b | [6d79791b16b05d5d7f13ece0dc042911599ff193](https://github.com/T-J-X/Forza-Revampled-Telemetry/tree/6d79791b16b05d5d7f13ece0dc042911599ff193) | Anisotropy, fingerprint, and alpha-aware on-screen gate changes already present or evolved; old trial train not reintroduced. |
