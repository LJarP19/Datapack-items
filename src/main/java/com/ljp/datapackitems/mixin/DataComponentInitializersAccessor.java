package com.ljp.datapackitems.mixin;

import net.minecraft.core.component.DataComponentInitializers;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

import java.util.List;

/** Accesses the entries Item's constructor adds to the global initializer list. */
@Mixin(DataComponentInitializers.class)
public interface DataComponentInitializersAccessor {
	@Accessor("initializers")
	List<Object> datapackItems$initializers();
}
