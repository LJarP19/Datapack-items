# Datapack Items para Minecraft Horizon

Port nativo en Rust para **Horizon Nightly del 8 de noviembre de 2026** (`fdc87ae`), Minecraft 26.3. El paquete `.hnmod` se compila junto con el motor de Horizon. [Nightly de referencia](https://github.com/horizon-rust/horizon/releases/tag/nightly)

## Compilar e iniciar

1. En el launcher de Horizon, usa una instancia Nightly con los recursos de Minecraft 26.3 preparados. Ejecuta el siguiente comando desde la carpeta `horizon` de este proyecto. `bundle` es la carpeta que contiene `horizon-mixin.toml`.

   ```powershell
   horizon-launcher native-build .\bundle --trust-native-code
   ```

2. Copia el datapack como carpeta o ZIP a `saves/<mundo>/datapacks/` en la instancia. Para probar los ejemplos, copia la carpeta `examples/ruby-datapack`.
3. Inicia el cliente compilado por el launcher con la ruta absoluta al mundo en `DATAPACK_ITEMS_WORLD`. El mundo debe existir. Este ejemplo usa un mundo llamado `Pruebas`.

   ```powershell
   $instance = 'C:\ruta\a\la\instancia'
   $env:DATAPACK_ITEMS_WORLD = Join-Path $instance 'saves\Pruebas'
   & 'C:\ruta\al\horizon-client.exe' --game-dir $instance --world 'Pruebas' --resources 'C:\ruta\a\los\recursos\26.3'
   ```

   Para un servidor dedicado, apunta la variable a su carpeta de mundo (`world` de forma predeterminada) antes de arrancar el servidor con el motor compilado. La opción `native-build --server-output <carpeta>` exporta ese motor. Cada cliente Horizon que entre necesita arrancar con el mismo registro de ítems, incluyendo los demás mods de contenido que lo amplían. [Documentación de mods nativos](https://github.com/horizon-rust/horizon/blob/fdc87aecdbd116bf1e08adcd062fcbaea8c2e2ca/docs/native-mods.md)

## Definir ítems

El ID se obtiene de `data/<namespace>/items/<id>.json`. El mod usa la selección y el orden de datapacks de Horizon. Si dos packs definen el mismo archivo, gana el de mayor prioridad. Los conflictos con IDs registrados y las definiciones inválidas se anotan en el log.

```json
{
  "parent": "minecraft:netherite_sword",
  "components": {
    "minecraft:item_name": {"text": "Espada de rubí", "color": "red"},
    "minecraft:max_damage": 3500,
    "minecraft:enchantment_glint_override": true
  },
  "creative_tabs": ["minecraft:combat"]
}
```

- `parent` es opcional. Puede apuntar a un ítem registrado por Horizon, un mod de contenido activo o un ítem del mismo conjunto de datapacks. El hijo conserva el nombre, modelo, componentes y asociaciones que Horizon lee del padre. Los tags se asignan por ID con los archivos normales del datapack.
- `components` puede sobrescribir valores. Usa `"!minecraft:componente": {}` para eliminar uno. Los ítems con durabilidad tienen una pila máxima de 1.
- `creative_tabs` admite un ID o una lista. Si se omite, el ítem va a Bloques de construcción. Una lista vacía o sin coincidencias lo deja en Buscar.
- Los modelos y texturas propios se instalan con un resource pack. El ejemplo de la espada reutiliza el modelo de netherita.

Comandos del datapack de ejemplo

```mcfunction
give @s example:ruby_sword
give @s example:ruby_obsidian
give @s example:ruby_pearl 32
```

## Alcance en esta Nightly

El registro de ítems se fija al iniciar Horizon. Reinicia el proceso para cambiar de mundo o actualizar las definiciones de ítems. `/reload` sigue actualizando el contenido que Horizon recarga normalmente, como funciones y recetas.

La herencia de comportamiento depende de la implementación en Rust de Horizon. El port copia las asociaciones de bloques colocables y los componentes de herramientas, y deriva el lanzamiento de perlas, huevos y bolas de nieve del padre. El port adapta el uso de arcos, ballestas y tridentes para que los hijos ejecuten la lógica del padre con su propio ID y sus propios componentes. Las clases de otros mods de Fabric requieren su propio port a Horizon. Otras ramas del motor que dependen de IDs fijos pueden necesitar adaptación. La compatibilidad de red requiere Horizon con el mismo registro.
