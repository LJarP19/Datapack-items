// Adapted from Horizon. See LICENSE-HORIZON.
fn use_duration(datapack_game: &Game<'_>, stack: &ItemStack) -> i32 {
    let info = datapack_game.items().get(&stack.item);
    let mut duration = match horizon_client::mod_content::datapack_items::behavior_id(&stack.item) {
        "minecraft:bow" | "minecraft:crossbow" | "minecraft:trident" => 72_000,
        "minecraft:spyglass" => 1200,
        "minecraft:brush" => 200,
        _ if info.is_some_and(|i| i.bundle) => 200,
        _ if let Some(i) = datapack_game.res.items().instrument(stack) => i.use_ticks(),
        _ => match info {
            Some(i) if let Some(c) = &i.consumable => c.ticks(),
            Some(i) if i.blocks_attacks.is_some() => 72_000,
            _ if Kinetic::of(&stack.item).is_some() => 72_000,
            _ => 0,
        },
    };
    datapack_game.native_use_duration(stack, &mut duration);
    duration
}
