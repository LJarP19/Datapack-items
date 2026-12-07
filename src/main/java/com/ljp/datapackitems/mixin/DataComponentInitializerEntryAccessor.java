package com.ljp.datapackitems.mixin;

import net.minecraft.core.HolderLookup;
import net.minecraft.core.component.DataComponentMap;
import net.minecraft.resources.ResourceKey;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

/** The entry type is package-private in Minecraft, so access it by binary name. */
@Mixin(targets = "net.minecraft.core.component.DataComponentInitializers$InitializerEntry")
public interface DataComponentInitializerEntryAccessor {
	@Accessor("key")
	ResourceKey<?> datapackItems$key();

	@Invoker("run")
	void datapackItems$run(DataComponentMap.Builder builder, HolderLookup.Provider provider);
}
