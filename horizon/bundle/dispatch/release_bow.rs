// Adapted from Horizon. See LICENSE-HORIZON.
fn release_bow(datapack_game: &mut Game<'_>, stack: &ItemStack, ticks: u32) {
    let ammo = datapack_game.get_projectile(stack);
    let mut charge = i32::try_from(ticks).unwrap_or(i32::MAX);
    let mut canceled = false;
    datapack_game.native_arrow_loose(stack, ammo.is_some(), &mut charge, &mut canceled);
    let power = item_use::bow_release_power(ammo.is_some(), charge, canceled);
    let (Some(power), Some(ammo)) = (power, ammo) else {
        return;
    };
    let arrow_slot = ammo.slot;
    let weapon = Some(stack.clone());
    let Some(eye) = datapack_game.eye_position() else {
        return;
    };
    // BowItem.shootProjectile: shootFromRotation(power * 3, inaccuracy 1).
    let p = Vec3::new(eye[0], eye[1] - 0.1, eye[2]);
    let ammo = ammo.stack;
    let (power_bonus, infinity) = datapack_game.bow_enchantments(&ammo.item);
    let effect = dispenser::tipped_effect(&ammo).or_else(|| {
        (&*ammo.item == "minecraft:spectral_arrow").then_some(("minecraft:glowing", 200))
    });
    let kind = horizon_client::projectiles::ProjectileKind::Arrow {
        base_damage: 2.0 + power_bonus,
        critical: power >= 1.0,
        effect,
    };
    let mut arrow = horizon_client::projectiles::Projectile::new(
        kind,
        p,
        Some(horizon_client::mobs::Who::Player),
    );
    // ProjectileWeaponItem.useAmmo: creative and Infinity draw without
    // using the ammo, so the arrow is CREATIVE_ONLY; else setOwner(player)
    // lets it be picked up.
    if let Some(a) = arrow.arrow.as_mut() {
        a.set_item(&horizon_client::arrows::drawn_ammo(
            &ammo,
            datapack_game.creative || infinity,
        ));
        a.set_owner(Some(horizon_client::mobs::Who::Player));
        a.fired_from_weapon = weapon;
    }
    // Flame: the arrow is spawned burning (EnchantmentHelper.onProjectileSpawned).
    datapack_game.ignite_spawned_arrow(stack, &mut arrow);
    let (velocity, on_ground) = datapack_game
        .player
        .as_ref()
        .map_or((Vec3::ZERO, true), |pl| {
            (datapack_game.known_player_movement(), pl.ground.on_ground)
        });
    arrow.shoot_from_rotation(
        &mut datapack_game.world.random,
        datapack_game.pitch,
        datapack_game.yaw,
        0.0,
        power * 3.0,
        1.0,
        velocity,
        on_ground,
    );
    datapack_game.add_projectile(arrow);
    let (player, name, projectile) = (
        horizon_client::lan::playerdata::ints_uuid(datapack_game.acting_player_uuid()),
        datapack_game.acting_player_name().to_owned(),
        datapack_game.next_entity,
    );
    datapack_game.native_entity_shoot_bow(player, &name, projectile, power * 3.0);
    datapack_game.player_projectile_shot();
    let pitch = 1.0 / (datapack_game.world.random.next_float() * 0.4 + 1.2) + power * 0.5;
    // BowItem.releaseUsing: `playSound(null, getX(), getY(), getZ(), ...)`, at
    // the feet: an eye-height source a few cm from the listener pans hard.
    let feet = datapack_game
        .player
        .as_ref()
        .map_or(eye, |pl| [pl.position.x, pl.position.y, pl.position.z]);
    datapack_game
        .audio
        .play("minecraft:entity.arrow.shoot", Some(feet), 1.0, pitch);
    datapack_game.award_stat("used", &stack.item, 1);
    if !datapack_game.creative
        && !infinity
        && let Some(i) = arrow_slot
    {
        let cell = datapack_game.stack_in_mut(i);
        if let Some(s) = cell.as_mut() {
            s.count -= 1;
            if s.count == 0 {
                *cell = None;
            }
        }
    }
    datapack_game.damage_held(1);
}
