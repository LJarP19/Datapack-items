// Adapted from Horizon. See LICENSE-HORIZON.
fn use_trident(datapack_game: &mut Game<'_>, stack: &ItemStack) -> bool {
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) != "minecraft:trident"
    {
        return false;
    }
    let max = datapack_game.trident_max_damage(stack);
    let riptide = stack.enchantment_level("minecraft:riptide") > 0;
    if stack.damage >= max.saturating_sub(1) || (riptide && !datapack_game.in_water_or_rain()) {
        return false;
    }
    datapack_game.start_using_item();
    true
}
