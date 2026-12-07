# Definiciones de ítems

Cada archivo `data/<namespace>/items/<id>.json` registra un ítem nuevo. El
nombre del archivo determina su ID.

Por ejemplo:

```text
data/example/items/ruby_sword.json -> example:ruby_sword
```

Los únicos campos de raíz son `parent`, `creative_tabs` y `components`.
Los tres son opcionales. Las definiciones con otras claves de raíz se rechazan.

En Fabric, `components` acepta componentes persistentes registrados por Minecraft
o por otros mods cargados, según el códec de cada componente. Usa su ID completo,
por ejemplo `examplemod:charge`. Para eliminar un componente heredado, antepón
`!` al ID y usa un objeto vacío como valor, por ejemplo
`"!minecraft:damage": {}`.

## Parent

`parent` recibe el ID de cualquier ítem que ya esté registrado, tanto de
Minecraft como de otro mod. Ese ítem se utiliza como base completa para el
nuevo:

- Se crea la misma clase Java concreta.
- Se conserva su comportamiento y estado interno.
- Se copian todos sus componentes predeterminados.
- No se copian sus tags.
- El nuevo ítem mantiene únicamente su propio ID registral.

El namespace `minecraft` es opcional. Estas dos formas son equivalentes:

```json
{
  "parent": "netherite_sword"
}
```

```json
{
  "parent": "minecraft:netherite_sword"
}
```

Sin componentes adicionales, el resultado se comporta y se ve igual que una
espada de netherita, incluido su nombre y modelo, pero queda registrado con el
ID que corresponda al archivo del data pack.

Para heredar un ítem de un mod, el namespace sí debe indicarse:

```json
{
  "parent": "examplemod:energy_hammer"
}
```

El mod que registra el padre debe estar cargado y su ítem debe existir antes de
que se procesen las definiciones. Si el ID no existe, la definición se rechaza
y el error aparece en el log.

### Fidelidad de la herencia

El cargador reutiliza la clase concreta del ítem padre. Para clases que guardan
datos de constructor —por ejemplo bloques, fluidos o tipos de entidad— también
copia esos valores desde el objeto registrado.

Esto permite usar como padre espadas, hachas, palas, azadas, arcos, cubos,
botes, bloques colocables, proyectiles y clases aportadas por mods sin una lista
de alias mantenida manualmente.

Si una clase de un mod tiene un constructor que no puede reconstruirse a partir
de sus campos, el ítem se rechaza. No se crea una aproximación incompleta, pues
podría perder funcionalidad silenciosamente. Para que una clase personalizada
sea compatible, alguno de sus constructores debe contener exactamente un
parámetro `Item.Properties`; los demás argumentos deben conservarse como campos
de instancia compatibles.

## Sobrescribir componentes

Los componentes heredados se aplican primero. Los declarados en el JSON se
aplican después y siempre tienen prioridad:

```json
{
  "parent": "minecraft:netherite_sword",
  "components": {
    "minecraft:item_name": "{\"text\":\"Espada ancestral\",\"color\":\"gold\",\"italic\":false}",
    "minecraft:max_damage": 5000,
    "minecraft:enchantment_glint_override": true
  },
  "creative_tabs": "minecraft:combat"
}
```

El nombre y el modelo también se heredan. Se pueden sustituir explícitamente
mediante `minecraft:item_name` y `minecraft:item_model` para darle una apariencia
propia al nuevo ID.

Los ítems con durabilidad siempre quedan limitados a un tamaño máximo de pila
de `1`, respetando la restricción nativa de Minecraft.

## Ejemplos

Pala de netherita con ID propio:

```json
{
  "parent": "netherite_shovel"
}
```

Conserva la capacidad de crear caminos y apagar fogatas.

Ítem basado en una perla de ender:

```json
{
  "parent": "ender_pearl",
  "components": {
    "minecraft:max_stack_size": 32
  }
}
```

Bloque basado en obsidiana:

```json
{
  "parent": "minecraft:obsidian",
  "creative_tabs": "minecraft:building_blocks"
}
```

Al colocarlo crea el mismo bloque que el padre, aunque el ítem del inventario
tiene el ID nuevo.

## Definición sin parent

`parent` continúa siendo opcional. Si se omite, se crea un `Item` básico y su
comportamiento depende únicamente de los componentes declarados:

```json
{
  "components": {
    "minecraft:item_name": "{\"text\":\"Rubí\",\"color\":\"red\"}",
    "minecraft:max_stack_size": 64
  }
}
```
