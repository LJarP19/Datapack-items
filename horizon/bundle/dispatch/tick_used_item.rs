// Adapted from Horizon. See LICENSE-HORIZON.
fn tick_used_item(datapack_game: &mut Game<'_>) {
    let Some((slot, ticks)) = datapack_game.using else {
        return;
    };
    let Some(stack) = datapack_game.stack_in(slot).cloned() else {
        datapack_game.using = None;
        return;
    };
    // Switching hotbar slots only ends a main-hand use.
    let hand_changed = slot != datapack_game.selected && slot != shield::OFFHAND_SLOT;
    if !datapack_game.right || hand_changed || datapack_game.screen != Screen::Playing {
        datapack_game.using = None;
        datapack_game.release_used_item(&stack, ticks, hand_changed);
        return;
    }
    // ServerPlayer.updateUsingItem: USING_ITEM every tick of the use.
    datapack_game.trigger_using_item(&stack);
    let Some(info) = datapack_game.items().get(&stack.item).cloned() else {
        datapack_game.using = None;
        return;
    };
    // a mod's tick ran the use out: finished now, or frozen until let go
    // for an item used on release (CrossbowItem.useOnRelease).
    if !datapack_game.use_item_ticked(&stack, ticks) {
        if horizon_client::mod_content::datapack_items::behavior_id(&stack.item)
            != "minecraft:crossbow"
        {
            datapack_game.complete_using_item(slot, &stack, &info);
        }
        return;
    }
    if datapack_game.blocks_attacks(&stack).is_some() {
        // ShieldItem: used for 72000 ticks, i.e. until released.
        datapack_game.item_on_use_tick(&stack, ticks);
        datapack_game.using = Some((slot, ticks + 1));
        return;
    }
    if datapack_game.tick_drinking(slot, ticks, &stack) {
        if datapack_game.using.is_none() {
            datapack_game.use_item_finished(&stack);
        }
        return;
    }
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) == "minecraft:bow" {
        datapack_game.using = Some((slot, ticks + 1));
        return;
    }
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) == "minecraft:crossbow"
    {
        datapack_game.tick_crossbow(slot, ticks, &stack);
        return;
    }
    // TridentItem and EnderEyeItem: used until released (an eye's
    // getUseDuration 0 never counts down to finishUsingItem).
    if matches!(
        horizon_client::mod_content::datapack_items::behavior_id(&stack.item),
        "minecraft:trident" | "minecraft:ender_eye"
    ) {
        datapack_game.using = Some((slot, ticks + 1));
        return;
    }
    // ItemStack.onUseTick: a spear stabs what its speed allows, until released.
    if horizon_client::spear::Kinetic::of(&stack.item).is_some() {
        datapack_game.spear_tick(&stack, ticks);
        datapack_game.using = Some((slot, ticks + 1));
        return;
    }
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) == "minecraft:spyglass"
    {
        // SpyglassItem.getUseDuration (1200, as a mod left it), then
        // completeUsingItem: finishUsingItem lowers it, and the finish hook.
        match item_use::count_down(ticks, datapack_game.use_duration) {
            Some(ticks) => datapack_game.using = Some((slot, ticks)),
            None => datapack_game.complete_using_item(slot, &stack, &info),
        }
        return;
    }
    if let Some(duration) = datapack_game
        .res
        .items()
        .instrument(&stack)
        .map(|i| i.use_ticks().max(0) as u32)
    {
        // InstrumentItem.getUseDuration: held up that long. When it runs
        // out, LivingEntity.stopUsingItem ends the use and causes the
        // interaction vibration; letting go of the button already does.
        if ticks + 1 < duration {
            datapack_game.using = Some((slot, ticks + 1));
        } else {
            datapack_game.stop_using_item(&stack);
        }
        return;
    }
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) == "minecraft:brush" {
        datapack_game.tick_brush(&stack, slot, ticks);
        return;
    }
    if info.bundle {
        datapack_game.tick_bundle(slot, ticks);
        return;
    }
    if datapack_game.mod_use(&stack) {
        datapack_game.tick_mod_use(slot, ticks, &stack);
        return;
    }
    let Some(consumable) = info.consumable.as_ref() else {
        datapack_game.using = None;
        return;
    };
    // ItemStack.onUseTick: Consumable.shouldEmitParticlesAndSounds with
    // the remaining ticks before this tick counts them down.
    // the duration is getUseDuration's when the use started, as a mod's
    // Start and Tick left it.
    let remaining = datapack_game.use_duration - ticks as i32;
    if consumable.should_emit(remaining) {
        datapack_game.emit_consume(consumable, &stack, 5);
    }
    datapack_game.item_on_use_tick(&stack, ticks);
    match item_use::count_down(ticks, datapack_game.use_duration) {
        Some(ticks) => datapack_game.using = Some((slot, ticks)),
        None => datapack_game.complete_using_item(slot, &stack, &info),
    }
}
