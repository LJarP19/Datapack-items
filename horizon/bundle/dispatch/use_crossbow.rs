// Adapted from Horizon. See LICENSE-HORIZON.
fn use_crossbow(datapack_game: &mut Game<'_>, stack: &ItemStack) -> bool {
    if horizon_client::mod_content::datapack_items::behavior_id(&stack.item) != CROSSBOW {
        return false;
    }
    // Use is not re-triggered while the crossbow is still held charging.
    if datapack_game.using.is_some() {
        return true;
    }
    if stack.data().is_some_and(|d| !d.charged.is_empty()) {
        datapack_game.shoot_crossbow();
    } else if datapack_game.get_projectile(stack).is_some() {
        datapack_game.start_using_item();
    }
    true
}
