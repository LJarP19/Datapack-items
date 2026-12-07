// Adapted from Horizon. See LICENSE-HORIZON.
fn fov_player(datapack_game: &Game<'_>) -> Option<FovPlayer> {
    let p = datapack_game.player.as_ref()?;
    let using = datapack_game.using.and_then(|(slot, ticks)| {
        let stack = datapack_game.stack_in(slot)?;
        let item = match horizon_client::mod_content::datapack_items::behavior_id(&stack.item) {
            "minecraft:bow" => UseItem::Bow,
            "minecraft:spyglass" => UseItem::Spyglass,
            _ => UseItem::Other,
        };
        Some((item, ticks as i32))
    });
    Some(FovPlayer {
        flying: p.flying,
        walking_speed: WALKING_SPEED,
        // Player.aiStep keeps `speed` as the float movement speed attribute.
        movement_speed: f64::from(p.speed),
        using,
    })
}
