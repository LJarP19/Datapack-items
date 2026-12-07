// Adapted from Horizon. See LICENSE-HORIZON.
fn remote_use_swings(held: &ItemStack, consumable: bool) -> bool {
    let id = horizon_client::mod_content::datapack_items::behavior_id(&held.item);
    !matches!(
        id,
        "minecraft:bow"
            | "minecraft:crossbow"
            | "minecraft:trident"
            | "minecraft:spyglass"
            | "minecraft:goat_horn"
            | "minecraft:ender_eye"
            | "minecraft:brush"
    ) && !consumable
        && horizon_client::spear::Kinetic::of(id).is_none()
}
