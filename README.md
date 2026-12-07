# Datapack Items

A Fabric library for registering Minecraft items from JSON definitions. Each file under
`data/<namespace>/items/<id>.json` registers an item with its own ID. Define a parent item,
override Minecraft data components, and choose creative tabs. The three optional
top-level fields are `parent`, `creative_tabs`, and `components`. On Fabric,
components are resolved through the running game's registry, so loaded mods can
provide additional persistent components with their own codecs.

- [Install the mod on CurseForge](https://www.curseforge.com/minecraft/mc-mods/datapack-items)
- [Item format and examples](doc/items.md)
- [Changelog](CHANGELOG.md)
- [Horizon port](horizon/README.md)

## VS Code extension

1. Download [Datapack Items for VS Code 1.2.0 (.vsix)](./downloads/datapack-items-spyglass-1.2.0.vsix?raw=true).
2. In VS Code, open the Command Palette and select **Extensions: Install from VSIX...**.
3. Choose the downloaded file. The extension requires **Datapack Helper Plus by Spyglass**.
4. Open your datapack folder. Spyglass supplies Minecraft component suggestions and validation.
   Custom IDs from your datapack appear in item completions, including `give`.

The [extension source](vscode-extension/) is included in this repository. Its schema
is bundled and the extension creates no configuration files in your datapack.

## Build the Fabric mod

The current source targets Minecraft 26.3 and requires JDK 25. Run `./gradlew build`
or `.\gradlew.bat build` on Windows. JARs are written to `build/libs/`.

To build the extension VSIX, install Node.js, pnpm, and Python 3, then run
`pnpm install` and `pnpm build` from `vscode-extension/`. The package is written to `dist/`.
