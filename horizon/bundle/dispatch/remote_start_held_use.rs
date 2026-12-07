// Adapted from Horizon. See LICENSE-HORIZON.
fn remote_start_held_use(datapack_game: &mut Game<'_>, held: &ItemStack) -> bool {
    if datapack_game.using.is_some() {
        return true;
    }
    let bundle = datapack_game
        .items()
        .get(&held.item)
        .is_some_and(|i| i.bundle);
    let start = match horizon_client::mod_content::datapack_items::behavior_id(&held.item) {
        // BundleItem.use: always starts; the server drops the contents.
        _ if bundle => true,
        // BowItem.use: with an arrow, or in creative.
        "minecraft:bow" => datapack_game.get_projectile(held).is_some() || datapack_game.creative,
        // CrossbowItem.use: charging when not charged and with ammunition;
        // a charged one shoots on the server.
        "minecraft:crossbow" => {
            if held.data().is_some_and(|d| !d.charged.is_empty()) {
                return true;
            }
            datapack_game.get_projectile(held).is_some()
        }
        // TridentItem.use: not about to break, Riptide only in water or rain.
        "minecraft:trident" => {
            // FAIL: no dip, and the off hand gets its turn.
            return datapack_game.use_trident(held);
        }
        // SpyglassItem.use (its sound is the server's).
        "minecraft:spyglass" => true,
        // InstrumentItem.use: the horn plays here too (`playSound(player, ...)`
        // skips the player's own client), the server's copy tells the others.
        "minecraft:goat_horn" => {
            datapack_game.remote_use_instrument(held);
            return true;
        }
        // EnderEyeItem.use: startUsingItem unless an End portal frame is
        // aimed at, with or without a stronghold to throw the eye at.
        "minecraft:ender_eye" => !datapack_game.aims_at_end_portal_frame(),
        // Item.use: a kinetic weapon starts being used.
        id if horizon_client::spear::Kinetic::of(id).is_some() => true,
        // ShieldItem.use: anything that blocks attacks, off cooldown.
        _ => {
            datapack_game.raise_shield(datapack_game.held_slot());
            return true;
        }
    };
    if start {
        datapack_game.start_using_item();
    }
    start
        || !matches!(
            horizon_client::mod_content::datapack_items::behavior_id(&held.item),
            "minecraft:bow" | "minecraft:crossbow"
        )
}
