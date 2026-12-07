package com.ljp.datapackitems.mixin;

import net.minecraft.core.MappedRegistry;
import net.minecraft.core.Holder;
import net.minecraft.core.RegistrationInfo;
import net.minecraft.core.component.DataComponentLookup;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import it.unimi.dsi.fastutil.objects.ObjectList;
import it.unimi.dsi.fastutil.objects.Reference2IntMap;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

import java.util.Map;

@Mixin(MappedRegistry.class)
public interface MappedRegistryAccessor {
	@Accessor("frozen")
	boolean datapackItems$isFrozen();

	@Accessor("frozen")
	void datapackItems$setFrozen(boolean frozen);

	/**
	 * Item's constructor registers an intrusive holder. Vanilla clears this map
	 * when the built-in item registry is frozen, so opening only {@code frozen}
	 * is not sufficient for late registrations.
	 */
	@Accessor("unregisteredIntrusiveHolders")
	Map<Object, Holder.Reference<Object>> datapackItems$unregisteredIntrusiveHolders();

	@Accessor("unregisteredIntrusiveHolders")
	void datapackItems$setUnregisteredIntrusiveHolders(Map<Object, Holder.Reference<Object>> holders);

	@Accessor("byId")
	ObjectList<Holder.Reference<Object>> datapackItems$byId();

	@Accessor("toId")
	Reference2IntMap<Object> datapackItems$toId();

	@Accessor("byLocation")
	Map<Identifier, Holder.Reference<Object>> datapackItems$byLocation();

	@Accessor("byKey")
	Map<ResourceKey<Object>, Holder.Reference<Object>> datapackItems$byKey();

	@Accessor("byValue")
	Map<Object, Holder.Reference<Object>> datapackItems$byValue();

	@Accessor("registrationInfos")
	Map<ResourceKey<Object>, RegistrationInfo> datapackItems$registrationInfos();

	@Accessor("componentLookup")
	void datapackItems$setComponentLookup(DataComponentLookup<Object> componentLookup);
}
