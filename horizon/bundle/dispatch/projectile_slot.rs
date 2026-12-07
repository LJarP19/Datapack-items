// Adapted from Horizon. See LICENSE-HORIZON.
fn projectile_slot(
    weapon: &str,
    hands: [(usize, Option<&ItemStack>); 2],
    inventory: &[Option<ItemStack>],
) -> Option<usize> {
    let held = |s: &ItemStack| {
        is_arrow(s)
            || horizon_client::mod_content::datapack_items::behavior_id(weapon) == CROSSBOW
                && &*s.item == FIREWORK_ROCKET
    };
    hands
        .into_iter()
        .find_map(|(slot, s)| s.is_some_and(held).then_some(slot))
        .or_else(|| {
            inventory
                .iter()
                .position(|s| s.as_ref().is_some_and(is_arrow))
        })
}
