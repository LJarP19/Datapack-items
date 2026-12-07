package com.ljp.datapackitems;

import com.mojang.serialization.JsonOps;
import net.minecraft.core.MappedRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.Holder;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.component.DataComponentType;
import net.minecraft.core.component.DataComponentLookup;
import net.minecraft.core.component.DataComponentInitializers;
import net.minecraft.core.component.DataComponentPatch;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.RegistryOps;
import net.minecraft.server.WorldLoader;
import net.minecraft.server.packs.resources.CloseableResourceManager;
import net.minecraft.server.packs.resources.Resource;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.CrossbowItem;
import net.minecraft.world.item.SnowballItem;
import net.minecraft.world.item.TridentItem;
import net.fabricmc.fabric.api.creativetab.v1.FabricCreativeModeTabOutput;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.ljp.datapackitems.mixin.MappedRegistryAccessor;
import com.ljp.datapackitems.mixin.DataComponentInitializersAccessor;
import com.ljp.datapackitems.mixin.DataComponentInitializerEntryAccessor;
import com.ljp.datapackitems.mixin.DataComponentMapBuilderAccessor;

import java.io.IOException;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.Map;
import java.util.LinkedHashSet;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Set;

public final class DatapackItemLoader {
	private static final Set<Identifier> dynamicItemIds = new LinkedHashSet<>();
	private static final Map<Identifier, Set<Identifier>> dynamicItemTabs = new LinkedHashMap<>();
	private static final Set<Identifier> directSearchItemIds = new LinkedHashSet<>();
	private static final Identifier BUILDING_BLOCKS_TAB = Identifier.fromNamespaceAndPath("minecraft", "building_blocks");
	private static final Identifier SEARCH_TAB = Identifier.fromNamespaceAndPath("minecraft", "search");

	private DatapackItemLoader() {
	}

	/**
	 * This callback is invoked once for every creative tab. Items whose explicit
	 * creative_tabs list contains no valid tab are added directly to Search. An
	 * item without creative_tabs instead receives Building Blocks as its fallback.
	 */
	public static void addToCreativeTab(CreativeModeTab tab, FabricCreativeModeTabOutput output) {
		Identifier tabId = BuiltInRegistries.CREATIVE_MODE_TAB.getKey(tab);
		if (SEARCH_TAB.equals(tabId)) {
			for (var itemId : directSearchItemIds) {
				Item item = BuiltInRegistries.ITEM.getValue(itemId);
				if (item != null) {
					output.accept(new ItemStack(item), CreativeModeTab.TabVisibility.PARENT_AND_SEARCH_TABS);
				}
			}
		}

		for (var entry : dynamicItemTabs.entrySet()) {
			var itemId = entry.getKey();
			if (!entry.getValue().contains(tabId)) {
				continue;
			}
			Item item = BuiltInRegistries.ITEM.getValue(itemId);
			if (item != null) {
				output.accept(new ItemStack(item), CreativeModeTab.TabVisibility.PARENT_AND_SEARCH_TABS);
			}
		}
	}

	public static void load(WorldLoader.PackConfig packConfig) {
		try {
			removePreviousItems();
			var resourceManagerPair = packConfig.createResourceManager();
			try (CloseableResourceManager resourceManager = resourceManagerPair.getSecond()) {
				DatapackItems.LOGGER.info("Scanning the resolved server data-pack resources: {}", resourceManager.listPacks()
						.map(pack -> pack.packId())
						.toList());
				var resources = resourceManager.listResources("items", id -> id.getPath().endsWith(".json"));
				DatapackItems.LOGGER.info("Found {} datapack item definitions", resources.size());
				for (var entry : resources.entrySet()) {
					register(entry.getKey(), entry.getValue());
				}
			}
		} catch (Exception exception) {
			DatapackItems.LOGGER.error("Could not load datapack items", exception);
		}
	}

	private static void register(Identifier resourceId, Resource resource) {
		Identifier itemId = Identifier.fromNamespaceAndPath(
				resourceId.getNamespace(),
				resourceId.getPath().substring("items/".length(), resourceId.getPath().length() - ".json".length()));

		if (BuiltInRegistries.ITEM.containsKey(itemId)) {
			DatapackItems.LOGGER.warn("Skipping datapack item {} because the ID is already registered", itemId);
			return;
		}

		try (var reader = resource.openAsReader()) {
			JsonObject json = JsonParser.parseReader(reader).getAsJsonObject();
			validateDefinitionFields(json);
			var parent = readParent(json, itemId);
			var creativeTabs = readCreativeTabs(json, itemId);
			var properties = new Item.Properties().setId(ResourceKey.create(Registries.ITEM, itemId));

			registerItem(itemId, properties, readComponents(json, itemId), parent);
			dynamicItemTabs.put(itemId, creativeTabs);
			if (creativeTabs.isEmpty()) {
				directSearchItemIds.add(itemId);
			}
			DatapackItems.LOGGER.info("Registered datapack item {}", itemId);
		} catch (Exception exception) {
			DatapackItems.LOGGER.error("Invalid datapack item {}", itemId, exception);
		}
	}

	private record ComponentChanges(Map<DataComponentType<?>, Object> values, Set<DataComponentType<?>> removals) {
	}

	private static void validateDefinitionFields(JsonObject definition) {
		for (String field : definition.keySet()) {
			switch (field) {
				case "parent", "creative_tabs", "components" -> { }
				default -> throw new IllegalArgumentException("Unknown definition field '" + field
						+ "'. Allowed fields: parent, creative_tabs, components");
			}
		}
	}

	private record ParentDefinition(Item item, Identifier id) {
	}

	private static ComponentChanges decodeComponents(JsonObject components, RegistryOps<JsonElement> componentOps,
			Identifier itemId) {
		Map<DataComponentType<?>, Object> values = new LinkedHashMap<>();
		Set<DataComponentType<?>> removals = new LinkedHashSet<>();
		for (var jsonEntry : components.entrySet()) {
			JsonObject singleComponent = new JsonObject();
			singleComponent.add(jsonEntry.getKey(), jsonEntry.getValue());
			try {
				// RegistryOps resolves each component and its codec from the running game,
				// including codecs registered by other mods.
				var patch = DataComponentPatch.CODEC.parse(componentOps, singleComponent)
						.getOrThrow(error -> new IllegalArgumentException(error));
				var split = patch.split();
				for (var entry : split.added()) {
					values.put(entry.type(), entry.value());
					removals.remove(entry.type());
				}
				for (var type : split.removed()) {
					values.remove(type);
					removals.add(type);
				}
			} catch (Exception exception) {
				DatapackItems.LOGGER.warn("Ignoring invalid component {} on datapack item {}: {}",
						jsonEntry.getKey(), itemId, exception.getMessage());
			}
		}
		return new ComponentChanges(values, removals);
	}

	private static void normalizeNativeComponentConstraints(ComponentChanges changes,
			DataComponentMapBuilderAccessor builderAccessor, Identifier itemId) {
		boolean hasMaxDamage = changes.values().containsKey(DataComponents.MAX_DAMAGE)
				|| builderAccessor.datapackItems$map().containsKey(DataComponents.MAX_DAMAGE)
						&& !changes.removals().contains(DataComponents.MAX_DAMAGE);
		boolean hasDamage = changes.values().containsKey(DataComponents.DAMAGE)
				|| builderAccessor.datapackItems$map().containsKey(DataComponents.DAMAGE)
						&& !changes.removals().contains(DataComponents.DAMAGE);
		if (!hasMaxDamage && !hasDamage) {
			return;
		}

		Object stackSize = changes.removals().contains(DataComponents.MAX_STACK_SIZE)
				? null
				: changes.values().getOrDefault(DataComponents.MAX_STACK_SIZE,
						builderAccessor.datapackItems$map().get(DataComponents.MAX_STACK_SIZE));
		if (!(stackSize instanceof Integer size) || size != 1) {
			DatapackItems.LOGGER.warn("Forcing minecraft:max_stack_size to 1 on durable datapack item {}", itemId);
			changes.values().put(DataComponents.MAX_STACK_SIZE, 1);
		}
		changes.removals().remove(DataComponents.MAX_STACK_SIZE);
	}

	private static JsonObject readComponents(JsonObject json, Identifier itemId) {
		if (!json.has("components") || json.get("components").isJsonNull()) {
			return new JsonObject();
		}
		if (!json.get("components").isJsonObject()) {
			throw new IllegalArgumentException("components for " + itemId + " must be an object or null");
		}
		return json.getAsJsonObject("components");
	}

	/**
	 * Reads an existing vanilla or modded item used as the exact behavioural and
	 * component base. Unqualified IDs deliberately resolve to minecraft.
	 */
	private static ParentDefinition readParent(JsonObject json, Identifier itemId) {
		if (!json.has("parent") || json.get("parent").isJsonNull()) {
			return new ParentDefinition(null, null);
		}
		JsonElement value = json.get("parent");
		if (!value.isJsonPrimitive() || !value.getAsJsonPrimitive().isString()) {
			throw new IllegalArgumentException("parent for " + itemId + " must be a parent name or a vanilla item ID");
		}

		String rawParent = value.getAsString();
		Identifier parentId = rawParent.indexOf(':') >= 0
				? Identifier.tryParse(rawParent)
				: Identifier.tryParse("minecraft:" + rawParent);
		if (parentId == null || !BuiltInRegistries.ITEM.containsKey(parentId)) {
			throw new IllegalArgumentException("Unknown parent '" + rawParent + "' for " + itemId);
		}
		Item parentItem = BuiltInRegistries.ITEM.getValue(parentId);
		if (parentItem == null) {
			throw new IllegalArgumentException("Could not resolve parent " + parentId + " for " + itemId);
		}
		return new ParentDefinition(parentItem, parentId);
	}

	private static Set<Identifier> readCreativeTabs(JsonObject json, Identifier itemId) {
		if (!json.has("creative_tabs")) {
			return Set.of(BUILDING_BLOCKS_TAB);
		}

		JsonElement value = json.get("creative_tabs");
		Set<Identifier> tabs = new LinkedHashSet<>();
		if (value.isJsonPrimitive() && value.getAsJsonPrimitive().isString()) {
			addCreativeTabId(tabs, value.getAsString(), itemId);
		} else if (value.isJsonArray()) {
			for (JsonElement tab : value.getAsJsonArray()) {
				if (!tab.isJsonPrimitive() || !tab.getAsJsonPrimitive().isString()) {
					throw new IllegalArgumentException("each creative_tabs entry for " + itemId + " must be a string");
				}
				addCreativeTabId(tabs, tab.getAsString(), itemId);
			}
		} else {
			throw new IllegalArgumentException("creative_tabs for " + itemId
					+ " must be a tab ID or an array of tab IDs");
		}
		return Set.copyOf(tabs);
	}

	private static void addCreativeTabId(Set<Identifier> tabs, String rawId, Identifier itemId) {
		Identifier tabId = Identifier.tryParse(rawId);
		if (tabId == null) {
			DatapackItems.LOGGER.warn("Ignoring invalid creative_tabs ID '{}' for datapack item {}", rawId, itemId);
			return;
		}
		if (!BuiltInRegistries.CREATIVE_MODE_TAB.containsKey(tabId)) {
			DatapackItems.LOGGER.warn("Ignoring unknown creative_tabs ID {} for datapack item {}", tabId, itemId);
			return;
		}
		tabs.add(tabId);
	}

	private static synchronized void registerItem(Identifier itemId, Item.Properties properties, JsonObject components,
			ParentDefinition parentDefinition) {
		var registry = (MappedRegistry<Item>) BuiltInRegistries.ITEM;
		var accessor = (MappedRegistryAccessor) registry;
		var previousIntrusiveHolders = accessor.datapackItems$unregisteredIntrusiveHolders();
		accessor.datapackItems$setFrozen(false);
		accessor.datapackItems$setUnregisteredIntrusiveHolders(new IdentityHashMap<>());
		try {
			// Item creates its intrusive holder in its constructor, so it must be
			// constructed while the temporary holder map is installed.
			Item item = createItemWithBootstrapLookups(properties, parentDefinition);
			// Item.Properties appends vanilla's automatic item_name and item_model
			// after its own components. Append the JSON values after that initializer
			// so minecraft:item_name and every other user component win as expected.
			addFinalComponentOverrides(itemId, parentDefinition.item(), components);
			Registry.register(registry, itemId, item);
			dynamicItemIds.add(itemId);
		} finally {
			// Registry.register consumes the holder created by Item's constructor.
			// Restoring null keeps vanilla's post-bootstrap invariant intact.
			accessor.datapackItems$setUnregisteredIntrusiveHolders(previousIntrusiveHolders);
			accessor.datapackItems$setFrozen(true);
			refreshComponentLookup(accessor);
		}
	}

	/**
	 * Tool constructors resolve block tags through a bootstrap registration
	 * lookup. At data-pack load time the block registry is already frozen, so
	 * briefly expose its read-only registration lookup while the constructor
	 * runs. The original frozen state is always restored and no blocks or tags
	 * are added or removed.
	 */
	private static Item createItemWithBootstrapLookups(Item.Properties properties,
			ParentDefinition parentDefinition) {
		var blockRegistryAccessor = (MappedRegistryAccessor) (Object) BuiltInRegistries.BLOCK;
		boolean blockRegistryWasFrozen = blockRegistryAccessor.datapackItems$isFrozen();
		blockRegistryAccessor.datapackItems$setFrozen(false);
		try {
			return createItem(properties, parentDefinition);
		} finally {
			blockRegistryAccessor.datapackItems$setFrozen(blockRegistryWasFrozen);
		}
	}

	/** Creates a dynamic item with the same concrete class and constructor state as its parent. */
	private static Item createItem(Item.Properties properties, ParentDefinition parentDefinition) {
		Item parent = parentDefinition.item();
		if (parent == null) {
			return new Item(properties);
		}
		if (parent.getClass() == BowItem.class) {
			return new BowItem(properties);
		}
		if (parent.getClass() == CrossbowItem.class) {
			return new CrossbowItem(properties);
		}
		if (parent.getClass() == SnowballItem.class) {
			return new SnowballItem(properties);
		}
		if (parent.getClass() == TridentItem.class) {
			return new TridentItem(properties);
		}
		if (parent.getClass() == Item.class) {
			return new Item(properties);
		}

		Item cloned = instantiateParentClass(parent, properties);
		if (cloned != null) {
			return cloned;
		}
		throw new IllegalArgumentException("Cannot inherit the complete implementation of parent "
				+ parentDefinition.id() + " (class " + parent.getClass().getName() + ")");
	}

	/**
	 * Reconstructs vanilla and modded classes whose constructors contain one
	 * Item.Properties parameter. Other arguments are copied from compatible
	 * instance fields on the registered parent. Parameter names are preferred,
	 * followed by exact and assignable field types.
	 */
	private static Item instantiateParentClass(Item parent, Item.Properties properties) {
		var constructors = Arrays.stream(parent.getClass().getDeclaredConstructors())
				.filter(DatapackItemLoader::hasPropertiesParameter)
				.sorted(Comparator.comparingInt(Constructor::getParameterCount))
				.toList();
		List<Field> fields = collectStateFields(parent.getClass());

		for (Constructor<?> constructor : constructors) {
			try {
				Object[] arguments = buildConstructorArguments(constructor, parent, properties, fields);
				if (arguments == null) {
					continue;
				}
				constructor.setAccessible(true);
				Object value = constructor.newInstance(arguments);
				if (value instanceof Item item && item.getClass() == parent.getClass()) {
					return item;
				}
			} catch (ReflectiveOperationException | RuntimeException exception) {
				DatapackItems.LOGGER.debug("Could not reproduce item constructor {}", constructor, exception);
			}
		}
		return null;
	}

	private static boolean hasPropertiesParameter(Constructor<?> constructor) {
		return Arrays.stream(constructor.getParameterTypes()).filter(type -> type == Item.Properties.class).count() == 1;
	}

	private static List<Field> collectStateFields(Class<?> itemClass) {
		List<Field> fields = new ArrayList<>();
		for (Class<?> type = itemClass; type != null && type != Item.class; type = type.getSuperclass()) {
			for (Field field : type.getDeclaredFields()) {
				if (!Modifier.isStatic(field.getModifiers()) && !field.isSynthetic()) {
					fields.add(field);
				}
			}
		}
		return fields;
	}

	private static Object[] buildConstructorArguments(Constructor<?> constructor, Item parent,
			Item.Properties properties, List<Field> fields) throws IllegalAccessException {
		var parameters = constructor.getParameters();
		Object[] arguments = new Object[parameters.length];
		Set<Field> usedFields = Collections.newSetFromMap(new IdentityHashMap<>());

		for (int index = 0; index < parameters.length; index++) {
			var parameter = parameters[index];
			if (parameter.getType() == Item.Properties.class) {
				arguments[index] = properties;
				continue;
			}

			Field field = findConstructorField(fields, usedFields, parameter.getName(), parameter.getType());
			if (field == null) {
				return null;
			}
			field.setAccessible(true);
			arguments[index] = field.get(parent);
			usedFields.add(field);
		}
		return arguments;
	}

	private static Field findConstructorField(List<Field> fields, Set<Field> usedFields, String parameterName,
			Class<?> parameterType) {
		for (Field field : fields) {
			if (!usedFields.contains(field) && field.getName().equals(parameterName)
					&& isCompatible(parameterType, field.getType())) {
				return field;
			}
		}
		for (Field field : fields) {
			if (!usedFields.contains(field) && wrapped(parameterType) == wrapped(field.getType())) {
				return field;
			}
		}
		for (Field field : fields) {
			if (!usedFields.contains(field) && isCompatible(parameterType, field.getType())) {
				return field;
			}
		}
		return null;
	}

	private static boolean isCompatible(Class<?> parameterType, Class<?> fieldType) {
		return wrapped(parameterType).isAssignableFrom(wrapped(fieldType));
	}

	private static Class<?> wrapped(Class<?> type) {
		if (!type.isPrimitive()) {
			return type;
		}
		return switch (type.getName()) {
			case "boolean" -> Boolean.class;
			case "byte" -> Byte.class;
			case "short" -> Short.class;
			case "int" -> Integer.class;
			case "long" -> Long.class;
			case "float" -> Float.class;
			case "double" -> Double.class;
			case "char" -> Character.class;
			default -> type;
		};
	}

	@SuppressWarnings("unchecked")
	private static void addFinalComponentOverrides(Identifier itemId, Item parent, JsonObject components) {
		if (parent == null && components.isEmpty()) {
			return;
		}
		var itemKey = ResourceKey.create(Registries.ITEM, itemId);
		var rawComponents = components.deepCopy();
		List<Object> parentInitializers;
		if (parent == null) {
			parentInitializers = List.of();
		} else {
			var parentKey = BuiltInRegistries.ITEM.getResourceKey(parent)
					.orElseThrow(() -> new IllegalArgumentException("Parent item is not registered"));
			parentInitializers = ((DataComponentInitializersAccessor) BuiltInRegistries.DATA_COMPONENT_INITIALIZERS)
					.datapackItems$initializers().stream()
					.filter(entry -> ((DataComponentInitializerEntryAccessor) entry).datapackItems$key().equals(parentKey))
					.toList();
		}
		BuiltInRegistries.DATA_COMPONENT_INITIALIZERS.add(itemKey,
				(builder, provider, ignoredKey) -> {
					for (Object initializer : parentInitializers) {
						((DataComponentInitializerEntryAccessor) initializer).datapackItems$run(builder, provider);
					}
					var componentOps = RegistryOps.create(JsonOps.INSTANCE, provider);
					var changes = decodeComponents(rawComponents, componentOps, itemId);
					var builderAccessor = (DataComponentMapBuilderAccessor) builder;
					normalizeNativeComponentConstraints(changes, builderAccessor, itemId);
					changes.values().forEach((type, value) -> builder.set((DataComponentType<Object>) type, value));
					changes.removals().forEach(type -> builderAccessor.datapackItems$map().remove(type));
				});
	}

	@SuppressWarnings("unchecked")
	private static synchronized void removePreviousItems() {
		var registry = (MappedRegistry<Item>) BuiltInRegistries.ITEM;
		var accessor = (MappedRegistryAccessor) registry;
		accessor.datapackItems$setFrozen(false);
		try {
			var previousItemIds = new ArrayList<>(dynamicItemIds);
			Collections.reverse(previousItemIds);
			for (var itemId : previousItemIds) {
				removeComponentInitializers(itemId);
				var holder = registry.get(itemId).orElse(null);
				if (holder == null) {
					continue;
				}

				Item item = holder.value();
				accessor.datapackItems$byLocation().remove(itemId);
				accessor.datapackItems$byKey().remove(ResourceKey.create(Registries.ITEM, itemId));
				accessor.datapackItems$byValue().remove(item);
				accessor.datapackItems$registrationInfos().remove(ResourceKey.create(Registries.ITEM, itemId));
				accessor.datapackItems$toId().removeInt(item);
				accessor.datapackItems$byId().remove(holder);
			}
			dynamicItemIds.clear();
			dynamicItemTabs.clear();
			directSearchItemIds.clear();
		} finally {
			accessor.datapackItems$setFrozen(true);
			refreshComponentLookup(accessor);
		}
	}

	/**
	 * Item's constructor registers component initializers globally.  They must
	 * leave together with a dynamic item; otherwise a later world load tries to
	 * bind components to the removed ID and Minecraft offers safe mode.
	 */
	private static void removeComponentInitializers(Identifier itemId) {
		var itemKey = ResourceKey.create(Registries.ITEM, itemId);
		var initializers = ((DataComponentInitializersAccessor) BuiltInRegistries.DATA_COMPONENT_INITIALIZERS)
				.datapackItems$initializers();
		initializers.removeIf(entry -> ((DataComponentInitializerEntryAccessor) entry)
				.datapackItems$key().equals(itemKey));
	}

	/**
	 * MappedRegistry normally creates this index in freeze().  We cannot call
	 * freeze() again after tags were bound, therefore rebuild just the index
	 * after each late add/remove.  This keeps native component queries and
	 * network codecs aware of the dynamically registered items.
	 */
	@SuppressWarnings("unchecked")
	private static void refreshComponentLookup(MappedRegistryAccessor accessor) {
		accessor.datapackItems$setComponentLookup(new DataComponentLookup<>((Iterable<Holder.Reference<Object>>) (Iterable<?>) accessor.datapackItems$byId()));
	}
}
