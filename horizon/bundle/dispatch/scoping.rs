// Adapted from Horizon. See LICENSE-HORIZON.
fn scoping(datapack_game: &Game<'_>) -> bool {
    datapack_game
        .using
        .and_then(|(slot, _)| datapack_game.stack_in(slot))
        .is_some_and(|s| {
            horizon_client::mod_content::datapack_items::behavior_id(&s.item)
                == "minecraft:spyglass"
        })
}
