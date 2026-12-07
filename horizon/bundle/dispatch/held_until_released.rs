// Adapted from Horizon. See LICENSE-HORIZON.
fn held_until_released(datapack_game: &Game<'_>, stack: &ItemStack) -> bool {
    if datapack_game.mod_use(stack) {
        return true;
    }
    matches!(
        horizon_client::mod_content::datapack_items::behavior_id(&stack.item),
        "minecraft:bow"
            | "minecraft:crossbow"
            | "minecraft:trident"
            | "minecraft:spyglass"
            | "minecraft:ender_eye"
    ) || horizon_client::spear::Kinetic::of(&stack.item).is_some()
        || datapack_game.blocks_attacks(stack).is_some()
}
