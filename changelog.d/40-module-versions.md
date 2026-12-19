---
section: Changed
---
- **Checks:** A module's `owl:versionInfo` now follows its own triples, not the
  release tag. It rises when they differ from the last release and otherwise
  stays. Read the release from `dist/modules.json` (#40).
