// Adapted from Horizon. See LICENSE-HORIZON.
fn release_used_item(
    datapack_game: &mut Game<'_>,
    stack: &ItemStack,
    ticks: u32,
    hand_changed: bool,
) {
    let canceled = !hand_changed && !datapack_game.use_item_stopped(stack, ticks);
    let (release, spyglass) = item_use::release_parts(canceled, hand_changed);
    match horizon_client::mod_content::datapack_items::behavior_id(&stack.item) {
        "minecraft:bow" if release => {
            datapack_game.release_bow(stack, datapack_game.ticks_held(stack, ticks))
        }
        "minecraft:trident" if release => {
            datapack_game.release_trident(datapack_game.ticks_held(stack, ticks))
        }
        "minecraft:spyglass" if spyglass => datapack_game.stop_spyglass(),
        _ => {}
    }
    if release {
        datapack_game.mod_release_using(stack, ticks);
    }
    datapack_game.stop_using_item(stack);
}
