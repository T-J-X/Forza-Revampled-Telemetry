# Claude catalogue source recovery

Review-only source snapshot. Original source worktrees and large master assets were left unchanged during recovery. This directory is not a runtime installation or release.

- [CATALOGUE.json](CATALOGUE.json) maps the dashboard catalogue and historical source branches; these branch names are reference identifiers, not necessarily live branches.
- The 26 independently recovered source tips are preserved in the signed historical archive tag `archive/telemetry-recovery-20261226`, at exact commit `0b619567734ef1c713ec3760bd8c8a6df7b5f545`. See [archive instructions and exact commits](https://github.com/T-J-X/Forza-Revampled-Telemetry/blob/0b619567734ef1c713ec3760bd8c8a6df7b5f545/ARCHIVE.md), [machine-readable recovery index](https://github.com/T-J-X/Forza-Revampled-Telemetry/blob/0b619567734ef1c713ec3760bd8c8a6df7b5f545/RECOVERY-INDEX.json) and [dashboard continuation routing](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290#issuecomment-8103346307).

For a dashboard continuation, fetch the archive tag, select its exact original commit from the index, and compare it with the latest validated main before integrating only tested source in the dashboard's own work lane. Do not merge the archive or recovery directory wholesale. Archived means the original history is retained; it does not mean the source has been integrated, visually accepted or released. Existing visual and test gates still apply. Large master files remain in the owner-accessible Drive and local folders.
