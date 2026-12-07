use crate::{
    Result,
    datapack::{self, DataPack},
};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

const WORLD_ENV: &str = "DATAPACK_ITEMS_WORLD";
const DEFAULT_TAB: &str = "minecraft:building_blocks";
const ITEMS: &str = "items.json";
const BEHAVIOURS: &str = "block-behaviours.json";
const REGISTRIES: &str = "registries.json";
const COMMANDS: &str = "command-registries.json";
const CREATIVE: &str = "creative-inventory.json";
const REMAINDERS: &str = horizon_items::items::MOD_CRAFT_REMAINDERS;

static WORLD: OnceLock<Option<std::result::Result<PathBuf, String>>> = OnceLock::new();
static INITIAL_LOAD: OnceLock<std::result::Result<(), String>> = OnceLock::new();
static LAST_ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);
static PARENTS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

/// Resolve the class Horizon dispatches to while keeping the stack's registered ID.
pub fn behavior_id(item: &str) -> &str {
    PARENTS
        .get()
        .and_then(|parents| parents.get(item))
        .map_or(item, String::as_str)
}

pub fn throwable_parent(item: &str) -> &str {
    match behavior_id(item) {
        parent @ ("minecraft:snowball"
        | "minecraft:egg"
        | "minecraft:blue_egg"
        | "minecraft:brown_egg"
        | "minecraft:ender_pearl") => parent,
        _ => item,
    }
}

fn selected_world() -> Option<&'static std::result::Result<PathBuf, String>> {
    WORLD
        .get_or_init(|| {
            std::env::var_os(WORLD_ENV).map(|world| {
                let world = PathBuf::from(world);
                fs::canonicalize(&world)
                    .map_err(|error| format!("Datapack Items: {}: {error}", world.display()))
                    .and_then(|world| {
                        if world.is_dir() {
                            Ok(world)
                        } else {
                            Err(format!(
                                "Datapack Items: {} must be a world folder",
                                world.display()
                            ))
                        }
                    })
            })
        })
        .as_ref()
}

pub fn check_world(world: &Path, creating: bool) -> std::result::Result<(), String> {
    let Some(selected) = selected_world() else {
        return Ok(());
    };
    let selected = selected.as_ref().map_err(Clone::clone)?;
    if creating || fs::canonicalize(world).as_ref().ok() != Some(selected) {
        return Err(format!(
            "Datapack Items: this session is configured for {}; restart Horizon to change worlds",
            selected.display()
        ));
    }
    INITIAL_LOAD
        .get()
        .ok_or_else(|| "Datapack Items: the item registry has not been prepared".to_owned())?
        .clone()
}

pub fn prepare(root: PathBuf) -> PathBuf {
    let Some(selected) = selected_world() else {
        return root;
    };
    let result = selected.as_ref().map_err(Clone::clone).and_then(|world| {
        prepare_root(&root, world).map_err(|error| {
            format!(
                "Datapack Items: could not prepare {}: {error}",
                world.display()
            )
        })
    });
    let _ = INITIAL_LOAD.set(result.as_ref().map(|_| ()).map_err(Clone::clone));
    let mut last = LAST_ROOT.lock().expect("Datapack Items resource root");
    match result {
        Ok(out) => {
            *last = Some(out.clone());
            out
        }
        Err(error) => {
            log::error!("{error}");
            last.clone().unwrap_or(root)
        }
    }
}

struct Source {
    pack: String,
    bytes: Vec<u8>,
}

// Hold the selected definitions for the life of the process. A resource-pack refresh
// rebuilds against the new base, with the same item definitions and protocol IDs.
static SOURCES: OnceLock<BTreeMap<String, Source>> = OnceLock::new();

fn read_sources(root: &Path, world: &Path) -> BTreeMap<String, Source> {
    let vanilla = DataPack::builtin(root);
    let packs = datapack::discover_with_features(world, root);
    let features = crate::save::Level::read(world)
        .map(|level| level.enabled_features)
        .unwrap_or_else(|| vec!["minecraft:vanilla".to_owned()]);
    let enabled = datapack::enabled_ids(world, &packs, &features);
    let configuration: Value = fs::read(world.join("datapacks.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let vanilla_enabled = !configuration["disabled"]
        .as_array()
        .is_some_and(|ids| ids.iter().any(|id| id == "vanilla"));
    let ordered = vanilla_enabled.then_some(&vanilla).into_iter().chain(
        enabled
            .iter()
            .filter_map(|id| packs.iter().find(|pack| &pack.id == id)),
    );
    let mut definitions = BTreeMap::new();
    for pack in ordered {
        for file in pack.list_folder("items") {
            let Some(id) = file_id(&file) else {
                continue;
            };
            if let Some(bytes) = pack.read(&file) {
                definitions.insert(
                    id,
                    Source {
                        pack: pack.id.clone(),
                        bytes,
                    },
                );
            } else {
                log::warn!("Datapack Items: could not read {} in {}", file, pack.id);
            }
        }
    }
    definitions
}

fn file_id(file: &str) -> Option<String> {
    let (namespace, path) = file.strip_prefix("data/")?.split_once('/')?;
    let path = path.strip_prefix("items/")?.strip_suffix(".json")?;
    identifier(&format!("{namespace}:{path}"))
}

fn identifier(raw: &str) -> Option<String> {
    let (ns, path) = raw.split_once(':').unwrap_or(("minecraft", raw));
    let id_char = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c);
    if ns.is_empty()
        || !ns.bytes().all(id_char)
        || !path.split('/').all(|part| {
            !part.is_empty() && !matches!(part, "." | "..") && part.bytes().all(id_char)
        })
    {
        return None;
    }
    Some(format!("{ns}:{path}"))
}

struct Definition {
    parent: Option<String>,
    components: Map<String, Value>,
    tabs: BTreeSet<String>,
}

fn definition(bytes: &[u8], tabs: &BTreeSet<String>) -> std::result::Result<Definition, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let object = value
        .as_object()
        .ok_or("the definition must be an object")?;
    if let Some(field) = object
        .keys()
        .find(|field| !matches!(field.as_str(), "parent" | "creative_tabs" | "components"))
    {
        return Err(format!(
            "unknown definition field {field:?}; allowed fields: parent, creative_tabs, components"
        ));
    }
    let parent = match object.get("parent") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => {
            Some(identifier(raw).ok_or_else(|| format!("invalid parent {raw:?}"))?)
        }
        _ => return Err("parent must be an item ID".into()),
    };
    let components = match object.get("components") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(map)) => map.clone(),
        _ => return Err("components must be an object or null".into()),
    };
    let selected = match object.get("creative_tabs") {
        None => vec![DEFAULT_TAB],
        Some(Value::String(tab)) => vec![tab.as_str()],
        Some(Value::Array(list)) => list
            .iter()
            .map(|tab| {
                tab.as_str()
                    .ok_or("each creative_tabs entry must be a string")
            })
            .collect::<std::result::Result<Vec<_>, _>>()?,
        _ => return Err("creative_tabs must be a tab ID or array of tab IDs".into()),
    };
    let tabs = selected
        .into_iter()
        .filter_map(identifier)
        .filter(|tab| tabs.contains(tab))
        .collect();
    Ok(Definition {
        parent,
        components,
        tabs,
    })
}

struct Tables {
    items: Value,
    behaviours: Value,
    registries: Value,
    commands: Option<Value>,
    creative: Option<Value>,
    remainders: Value,
    parents: BTreeMap<String, String>,
}

impl Tables {
    fn read(root: &Path) -> Result<Self> {
        let read =
            |name| -> Result<Value> { Ok(serde_json::from_slice(&fs::read(root.join(name))?)?) };
        let optional = |name| -> Result<Option<Value>> {
            if root.join(name).is_file() {
                read(name).map(Some)
            } else {
                Ok(None)
            }
        };
        Ok(Self {
            items: read(ITEMS)?,
            behaviours: read(BEHAVIOURS)?,
            registries: read(REGISTRIES)?,
            commands: optional(COMMANDS)?,
            creative: optional(CREATIVE)?,
            remainders: optional(REMAINDERS)?.unwrap_or_else(|| json!({})),
            parents: BTreeMap::new(),
        })
    }

    fn tabs(&self) -> BTreeSet<String> {
        self.creative
            .iter()
            .flat_map(|creative| creative["tabs"].as_array().into_iter().flatten())
            .filter_map(|tab| tab["id"].as_str().map(str::to_owned))
            .collect()
    }

    fn register(&mut self, sources: &BTreeMap<String, Source>) -> Result<usize> {
        let tabs = self.tabs();
        let mut pending = BTreeMap::new();
        for (id, source) in sources {
            if self.registries["minecraft:item"]["entries"]
                .get(id)
                .is_some()
                || self.items.get(id).is_some()
            {
                log::warn!(
                    "Datapack Items: {} is already registered, skipping {}",
                    id,
                    source.pack
                );
                continue;
            }
            match definition(&source.bytes, &tabs) {
                Ok(def) => {
                    pending.insert(id.as_str(), def);
                }
                Err(error) => log::warn!("Datapack Items: {id} in {}: {error}", source.pack),
            }
        }

        let known: BTreeSet<String> = self.registries["minecraft:data_component_type"]["entries"]
            .as_object()
            .ok_or("missing component registry")?
            .keys()
            .cloned()
            .chain(horizon_protocol::item::custom::entries().map(|(_, name)| name.to_owned()))
            .collect();
        let mut added = BTreeMap::new();
        while !pending.is_empty() {
            let ready: Vec<&str> = pending
                .iter()
                .filter_map(|(&id, def)| {
                    def.parent
                        .as_ref()
                        .is_none_or(|parent| !pending.contains_key(parent.as_str()))
                        .then_some(id)
                })
                .collect();
            if ready.is_empty() {
                for id in pending.keys() {
                    log::warn!("Datapack Items: {id} has a cyclic or unresolved parent");
                }
                break;
            }
            for id in ready {
                let def = pending.remove(id).expect("resolved item");
                match self.add_item(id, &def, &known) {
                    Ok(()) => {
                        added.insert(id, def.tabs);
                    }
                    Err(error) => log::warn!("Datapack Items: {id}: {error}"),
                }
            }
        }
        self.register_ids(&added)?;
        Ok(added.len())
    }

    fn add_item(
        &mut self,
        id: &str,
        def: &Definition,
        known: &BTreeSet<String>,
    ) -> std::result::Result<(), String> {
        let template = def.parent.as_deref().unwrap_or("minecraft:paper");
        let mut components = self
            .items
            .get(template)
            .and_then(Value::as_object)
            .cloned()
            .ok_or_else(|| format!("unknown parent {template}"))?;
        let mut behaviour = self.behaviours["items"]
            .get(template)
            .cloned()
            .unwrap_or_else(|| json!({"class":["Item"],"fields":{}}));
        if def.parent.is_none() {
            let key = format!("item.{}", id.replace([':', '/'], "."));
            components.insert("minecraft:item_name".into(), json!({"translate":key}));
            components.insert("minecraft:item_model".into(), json!(id));
            behaviour = json!({"class":["Item"],"fields":{}});
        }
        for (key, value) in &def.components {
            if let Some(component) = key.strip_prefix('!').and_then(identifier) {
                if known.contains(&component) && value.as_object().is_some_and(Map::is_empty) {
                    components.remove(&component);
                } else {
                    log::warn!("Datapack Items: {id}: invalid removal {key}");
                }
                continue;
            }
            let component = identifier(key).filter(|name| known.contains(name));
            let Some(component) = component.filter(|name| valid_component(name, value)) else {
                log::warn!("Datapack Items: {id}: ignoring invalid or unknown component {key}");
                continue;
            };
            let value = match (component.as_str(), value) {
                ("minecraft:item_name" | "minecraft:custom_name", Value::String(text)) => {
                    serde_json::from_str::<Value>(text)
                        .ok()
                        .filter(|parsed| parsed.is_object() || parsed.is_array())
                        .unwrap_or_else(|| value.clone())
                }
                _ => value.clone(),
            };
            components.insert(component, value);
        }
        if components.contains_key("minecraft:max_damage")
            || components.contains_key("minecraft:damage")
        {
            components.insert("minecraft:max_stack_size".into(), json!(1));
        }
        self.items[id] = Value::Object(components);
        self.behaviours["items"][id] = behaviour;
        if let Some(parent) = def.parent.as_deref() {
            let behaviour_parent = self
                .parents
                .get(parent)
                .cloned()
                .unwrap_or_else(|| parent.to_owned());
            self.parents.insert(id.to_owned(), behaviour_parent);
            let remainder = self.remainders.get(parent).cloned().or_else(|| {
                horizon_items::items::CRAFT_REMAINDERS
                    .iter()
                    .find(|(item, _)| *item == parent)
                    .map(|(_, rest)| json!(rest))
            });
            if let Some(remainder) = remainder {
                self.remainders[id] = remainder;
            }
        }
        Ok(())
    }

    fn register_ids(&mut self, added: &BTreeMap<&str, BTreeSet<String>>) -> Result<()> {
        let entries = self.registries["minecraft:item"]["entries"]
            .as_object_mut()
            .ok_or("missing item registry")?;
        let start = entries
            .values()
            .filter_map(|entry| entry["protocol_id"].as_u64())
            .max()
            .map_or(0, |max| max + 1);
        for (offset, &id) in added.keys().enumerate() {
            entries.insert(id.to_owned(), json!({"protocol_id": start + offset as u64}));
            if let Some(commands) = &mut self.commands {
                for list in ["items", "by_registry/minecraft:item/ids"] {
                    let pointer = format!("/{list}");
                    if let Some(list) = commands.pointer_mut(&pointer).and_then(Value::as_array_mut)
                    {
                        list.push(json!(id));
                    }
                }
            }
        }
        if let Some(tabs) = self
            .creative
            .as_mut()
            .and_then(|creative| creative["tabs"].as_array_mut())
        {
            for tab in tabs {
                let Some(tab_id) = tab["id"].as_str() else {
                    continue;
                };
                let search = tab["type"] == "SEARCH";
                let operator = tab_id == "minecraft:op_blocks";
                let stacks: Vec<_> = added
                    .iter()
                    .filter(|(_, choices)| search || choices.contains(tab_id))
                    .map(|(&id, _)| id)
                    .collect();
                let Some(items) = tab["items"].as_array_mut() else {
                    continue;
                };
                let start = items.len();
                items.extend(
                    stacks
                        .iter()
                        .map(|id| json!(format!("{{count:1,id:\"{id}\"}}"))),
                );
                if operator && !stacks.is_empty() {
                    if !tab["permissions_only"].is_array() {
                        tab["permissions_only"] = json!([]);
                    }
                    tab["permissions_only"]
                        .as_array_mut()
                        .unwrap()
                        .extend((start..start + stacks.len()).map(|index| json!(index)));
                }
                if search {
                    if let Some(lines) = tab["lines"].as_array_mut() {
                        lines.extend(stacks.iter().map(|id| {
                            let name = &self.items[id]["minecraft:item_name"];
                            json!([name
                                .as_str()
                                .or_else(|| name["text"].as_str())
                                .unwrap_or(id)])
                        }));
                    }
                    if let Some(tags) = tab["tags"].as_array_mut() {
                        tags.extend(stacks.iter().map(|_| json!([])));
                    }
                }
            }
        }
        Ok(())
    }

    fn files(self) -> Result<Vec<(&'static str, Vec<u8>)>> {
        [
            (ITEMS, Some(self.items)),
            (BEHAVIOURS, Some(self.behaviours)),
            (REGISTRIES, Some(self.registries)),
            (COMMANDS, self.commands),
            (CREATIVE, self.creative),
            (REMAINDERS, Some(self.remainders)),
        ]
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| Ok((name, serde_json::to_vec(&value)?))))
        .collect()
    }
}

fn valid_component(name: &str, value: &Value) -> bool {
    match name {
        "minecraft:max_stack_size" => value.as_u64().is_some_and(|n| (1..=99).contains(&n)),
        "minecraft:max_damage" => value
            .as_u64()
            .is_some_and(|n| (1..=i32::MAX as u64).contains(&n)),
        "minecraft:damage" | "minecraft:repair_cost" => {
            value.as_u64().is_some_and(|n| n <= i32::MAX as u64)
        }
        "minecraft:item_name" | "minecraft:custom_name" => {
            value.is_string() || value.is_object() || value.is_array()
        }
        "minecraft:item_model" => value.as_str().and_then(identifier).is_some(),
        "minecraft:enchantment_glint_override" => value.is_boolean(),
        "minecraft:rarity" => matches!(
            value.as_str(),
            Some("common" | "uncommon" | "rare" | "epic")
        ),
        _ => !value.is_null(),
    }
}

fn prepare_root(root: &Path, world: &Path) -> Result<PathBuf> {
    let sources = SOURCES.get_or_init(|| read_sources(root, world));
    if sources.is_empty() {
        return Ok(root.to_owned());
    }
    let mut tables = Tables::read(root)?;
    let count = tables.register(sources)?;
    if count == 0 {
        return Ok(root.to_owned());
    }
    let parents = std::mem::take(&mut tables.parents);
    let files = tables.files()?;
    let base = std::path::absolute(root)?;
    let cache = std::env::current_dir()?.join(".horizon-cache/datapack-items");
    let mut hash = Sha256::new();
    hash.update(base.as_os_str().as_encoded_bytes());
    for (name, bytes) in &files {
        hash.update(name.as_bytes());
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    let target = cache.join(format!("{:x}", hash.finalize()));
    if !target.join(crate::content_identity::MARKER).is_file() {
        publish(&cache, &target, &base, &files)?;
    }
    let _ = PARENTS.set(parents);
    log::info!(
        "Datapack Items: registered {count} items for {}",
        world.display()
    );
    Ok(target)
}

fn publish(cache: &Path, target: &Path, base: &Path, files: &[(&str, Vec<u8>)]) -> Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(cache)?;
    let stage = cache.join(format!(
        ".build-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&stage)?;
    let result = (|| -> Result<()> {
        let overlay = super::Overlay { base, out: &stage };
        overlay.link_children(Path::new(""))?;
        for (name, bytes) in files {
            overlay.write(name, bytes)?;
        }
        overlay.write(crate::content_identity::MARKER, b"1")?;
        match fs::rename(&stage, target) {
            Ok(()) => Ok(()),
            Err(_) if target.join(crate::content_identity::MARKER).is_file() => Ok(()),
            Err(error) => Err(error.into()),
        }
    })();
    if stage.is_dir() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Tables {
        Tables {
            items: json!({
                "minecraft:paper": {
                    "minecraft:max_stack_size": 64,
                    "minecraft:item_model": "minecraft:paper"
                },
                "minecraft:obsidian": {
                    "minecraft:max_stack_size": 64,
                    "minecraft:item_model": "minecraft:obsidian"
                }
            }),
            behaviours: json!({"items":{
                "minecraft:obsidian":{"class":["BlockItem"],"fields":{"block":"minecraft:obsidian"}}
            }}),
            registries: json!({
                "minecraft:item":{"entries":{
                    "minecraft:paper":{"protocol_id":8},
                    "minecraft:obsidian":{"protocol_id":10}
                }},
                "minecraft:data_component_type":{"entries":{
                    "minecraft:max_stack_size":{},
                    "minecraft:max_damage":{},
                    "minecraft:item_model":{},
                    "minecraft:item_name":{}
                }}
            }),
            commands: Some(json!({"items": [], "by_registry": {"minecraft:item": {"ids":[]}}})),
            creative: Some(json!({"tabs":[
                {"id":"minecraft:building_blocks","type":"CATEGORY","items":[]},
                {"id":"minecraft:search","type":"SEARCH","items":[],"lines":[],"tags":[]}
            ]})),
            remainders: json!({}),
            parents: BTreeMap::new(),
        }
    }

    fn source(bytes: &str) -> Source {
        Source {
            pack: "file/test.zip".into(),
            bytes: bytes.as_bytes().to_vec(),
        }
    }

    #[test]
    fn registers_children_with_inherited_components_and_placement() {
        let mut tables = tables();
        let defs = BTreeMap::from([
            (
                "example:parent".into(),
                source(r#"{"parent":"obsidian","components":{"minecraft:max_damage":12}}"#),
            ),
            (
                "example:child".into(),
                source(
                    r#"{"parent":"example:parent","components":{"minecraft:max_stack_size":7},"creative_tabs":[]}"#,
                ),
            ),
            (
                "example:basic".into(),
                source(r#"{"components":{"!minecraft:item_model":{}}}"#),
            ),
        ]);

        assert_eq!(tables.register(&defs).unwrap(), 3);
        assert_eq!(
            tables.items["example:child"]["minecraft:item_model"],
            "minecraft:obsidian"
        );
        assert_eq!(tables.items["example:child"]["minecraft:max_stack_size"], 1);
        assert_eq!(tables.items["example:child"]["minecraft:max_damage"], 12);
        assert_eq!(
            tables.behaviours["items"]["example:child"]["fields"]["block"],
            "minecraft:obsidian"
        );
        assert_eq!(tables.parents["example:child"], "minecraft:obsidian");
        assert!(
            tables.items["example:basic"]
                .get("minecraft:item_model")
                .is_none()
        );
        assert_eq!(
            tables.registries["minecraft:item"]["entries"]["example:basic"]["protocol_id"],
            11
        );
        let commands = tables.commands.unwrap();
        assert_eq!(
            commands["items"],
            json!(["example:basic", "example:child", "example:parent"])
        );
        let creative = tables.creative.unwrap();
        assert_eq!(creative["tabs"][0]["items"].as_array().unwrap().len(), 2);
        assert_eq!(creative["tabs"][1]["items"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn skips_invalid_items_without_consuming_protocol_ids() {
        let mut tables = tables();
        let defs = BTreeMap::from([
            ("minecraft:obsidian".into(), source("{}")),
            ("example:a".into(), source(r#"{"parent":"example:b"}"#)),
            ("example:b".into(), source(r#"{"parent":"example:a"}"#)),
            ("example:bad".into(), source(r#"{"parent":"unknown"}"#)),
            (
                "example:valid".into(),
                source(r#"{"components":{"minecraft:max_stack_size":0}}"#),
            ),
        ]);

        assert_eq!(tables.register(&defs).unwrap(), 1);
        assert_eq!(
            tables.items["example:valid"]["minecraft:max_stack_size"],
            64
        );
        assert_eq!(
            tables.registries["minecraft:item"]["entries"]["example:valid"]["protocol_id"],
            11
        );
    }

    #[test]
    fn uses_only_the_legacy_definition_folder() {
        assert_eq!(
            file_id("data/example/items/tools/ruby.json").as_deref(),
            Some("example:tools/ruby")
        );
        assert!(file_id("data/example/items/../ruby.json").is_none());
        assert!(file_id("data/example/item/ruby.json").is_none());
    }
}
