package com.ljp.datapackitems.mixin;

import net.minecraft.core.component.DataComponentMap;
import net.minecraft.core.component.DataComponentType;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

import java.util.Map;
import it.unimi.dsi.fastutil.objects.Reference2ObjectMap;

/** Lets a final component initializer remove vanilla's automatically added values. */
@Mixin(DataComponentMap.Builder.class)
public interface DataComponentMapBuilderAccessor {
	@Accessor("map")
	Reference2ObjectMap<DataComponentType<?>, Object> datapackItems$map();
}
