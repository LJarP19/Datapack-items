# Changelog

## [1.2.0] - 2026-12-07

- Item definitions accept only `parent`, `creative_tabs`, and `components`.
- Move old top-level component fields into `components` and use their registered IDs.
- Fabric decodes components against the running game registry, including persistent components supplied by loaded mods.

## [1.1.1] - 2026-09-30

### Changed

- Updated the Minecraft and Fabric API target to 26.3, along with Fabric Loom and Gradle.
- Adapted inherited tools and component overrides to the Minecraft 26.3 APIs.

## [1.1.0] - 2026-09-09

### Added

- Added support for defining `parent` on items and inheriting the parent item's behavior.

### Fixed

- Fixed compatibility issues affecting some components when creating items.
