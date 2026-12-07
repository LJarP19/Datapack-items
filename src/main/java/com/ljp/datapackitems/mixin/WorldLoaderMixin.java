package com.ljp.datapackitems.mixin;

import com.ljp.datapackitems.DatapackItemLoader;
import net.minecraft.server.WorldLoader;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.concurrent.Executor;

@Mixin(WorldLoader.class)
public class WorldLoaderMixin {
	@Inject(method = "load", at = @At("HEAD"))
	private static <D, R> void datapackItems$registerItems(
			WorldLoader.InitConfig initConfig,
			WorldLoader.WorldDataSupplier<D> worldDataSupplier,
			WorldLoader.ResultFactory<D, R> resultFactory,
			Executor backgroundExecutor,
			Executor gameExecutor,
			CallbackInfoReturnable<?> callbackInfo) {
		DatapackItemLoader.load(initConfig.packConfig());
	}
}