// Adapted from Horizon. See LICENSE-HORIZON.
fn mod_use(datapack_game: &Game<'_>, stack: &ItemStack) -> bool {
    if matches!(
        horizon_client::mod_content::datapack_items::behavior_id(&stack.item),
        "minecraft:bow"
            | "minecraft:crossbow"
            | "minecraft:trident"
            | "minecraft:brush"
            | "minecraft:spyglass"
            | "minecraft:goat_horn"
    ) {
        return false;
    }
    !stack.item.starts_with("minecraft:")
        && datapack_game
            .items()
            .get(&stack.item)
            .is_some_and(|i| i.consumable.is_none() && i.blocks_attacks.is_none())
        && Kinetic::of(&stack.item).is_none()
        && datapack_game.use_duration(stack) > 0
}
