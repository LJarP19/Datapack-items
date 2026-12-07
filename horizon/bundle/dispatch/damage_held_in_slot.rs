// Adapted from Horizon. See LICENSE-HORIZON.
fn damage_held_in_slot(
    datapack_game: &mut Game<'_>,
    amount: u32,
    break_slot: horizon_world::player_inventory::EquipmentSlot,
) {
    if datapack_game.creative {
        return;
    }
    let amount = match datapack_game.held().cloned() {
        Some(held) => datapack_game.wear(&held, amount),
        None => amount,
    };
    let max = datapack_game.held().map_or(0, |s| {
        if horizon_client::mod_content::datapack_items::behavior_id(&s.item) == "minecraft:trident"
        {
            datapack_game.trident_max_damage(s)
        } else {
            datapack_game
                .items()
                .get(&s.item)
                .map_or(0, |i| i.max_damage)
        }
    });
    let cell = datapack_game.held_mut();
    if let Some(stack) = cell.as_mut()
        && max > 0
    {
        stack.damage += amount;
        if stack.damage >= max {
            let broken = stack.item.clone();
            let gone = stack.clone();
            *cell = None;
            datapack_game.award_stat("broken", &broken, 1);
            // LivingEntity.onEquippedItemBroken: the sound and the crumbs.
            datapack_game.player_equipment_broke(break_slot, &gone);
        }
    }
}
