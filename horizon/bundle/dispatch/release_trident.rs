// Adapted from Horizon. See LICENSE-HORIZON.
fn release_trident(datapack_game: &mut Game<'_>, ticks: u32) {
    if ticks < 10 {
        return;
    }
    let Some(stack) = datapack_game.held().cloned() else {
        return;
    };
    let Some(eye) = datapack_game.eye_position() else {
        return;
    };
    let riptide = stack.enchantment_level("minecraft:riptide");
    // `releaseUsing` checks the wet/passenger conditions, then nextDamageWillBreak again.
    if riptide > 0 && (!datapack_game.in_water_or_rain() || datapack_game.riding.is_some()) {
        return;
    }
    if stack.damage >= datapack_game.trident_max_damage(&stack).saturating_sub(1) {
        return;
    }
    // Counted (on the server) before the throw or the spin.
    if datapack_game.remote.is_none() {
        datapack_game.award_stat("used", &stack.item, 1);
    }
    if riptide > 0 {
        // `hurtWithoutBreaking` and the sound belong to the server; a server's
        // client only launches.
        let server_client = datapack_game.remote.is_some();
        if !server_client {
            datapack_game.hurt_held_without_breaking(1);
        }
        // trident_spin_attack_strength: 1.5 + 0.75 per level above the first.
        let strength = 1.5 + 0.75 * (riptide as f32 - 1.0);
        let d = view_vector(datapack_game.yaw, datapack_game.pitch);
        if let Some(p) = datapack_game.player.as_mut() {
            p.velocity = Vec3::new(
                p.velocity.x + d[0] * f64::from(strength),
                p.velocity.y + d[1] * f64::from(strength),
                p.velocity.z + d[2] * f64::from(strength),
            );
            // Player.startAutoSpinAttack(20, 8, stack).
            p.auto_spin_attack_ticks = 20;
            p.auto_spin_attack_dmg = 8.0;
        }
        // `player.move(SELF, (0, 1.1999999, 0))` when on the ground: the lift
        // stops at a ceiling.
        let lift = datapack_game
            .player
            .as_ref()
            .filter(|p| p.ground.on_ground)
            .map(|p| p.bounds());
        if let Some(bounds) = lift {
            let mut scene = SceneCollisions {
                world: &datapack_game.world,
                binding: datapack_game.collision,
                subject: None,
            };
            let up = Vec3::new(0.0, f64::from(1.1999999f32), 0.0);
            let moved = scene.resolve(bounds, up, 0.0, true).unwrap_or(Vec3::ZERO);
            if let Some(p) = datapack_game.player.as_mut() {
                p.position.y += moved.y;
            }
        }
        if !server_client {
            let sound = format!("minecraft:item.trident.riptide_{}", riptide.min(3));
            datapack_game.play_player_bound_sound(&sound, 7, 1.0, 1.0, false);
            if let (Some(player), Some(name)) = (
                datapack_game.lan_acting_uuid,
                datapack_game.lan_acting_name.clone(),
            ) {
                datapack_game.native_player_riptide(player, &name);
            }
        }
        return;
    }
    // The server throws the trident.
    if datapack_game.remote.is_some() {
        return;
    }
    // hurtWithoutBreaking (Unbreaking applies), then the thrown copy.
    datapack_game.hurt_held_without_breaking(1);
    let thrown = datapack_game.held().cloned().unwrap_or(stack);
    if !datapack_game.creative {
        *datapack_game.held_mut() = None;
    }
    let start = Vec3::new(eye[0], eye[1] - 0.1, eye[2]);
    let mut projectile = horizon_client::projectiles::Projectile::new(
        horizon_client::projectiles::ProjectileKind::Snowball,
        start,
        Some(Who::Player),
    );
    let (v, on_ground) = datapack_game
        .player
        .as_ref()
        .map_or((Vec3::ZERO, true), |p| {
            (datapack_game.known_player_movement(), p.ground.on_ground)
        });
    projectile.shoot_from_rotation(
        &mut datapack_game.world.random,
        datapack_game.pitch,
        datapack_game.yaw,
        0.0,
        2.5,
        1.0,
        v,
        on_ground,
    );
    let id = datapack_game.take_entity_id();
    datapack_game.tridents.push(ThrownTrident {
        join: Default::default(),
        id,
        loyalty: thrown.enchantment_level("minecraft:loyalty"),
        stack: thrown,
        position: start,
        previous: start,
        velocity: projectile.velocity,
        yaw: projectile.yaw,
        pitch: projectile.pitch,
        in_ground: false,
        in_ground_time: 0,
        shake: 0,
        dealt_damage: false,
        no_physics: false,
        returning: 0,
        creative_only: datapack_game.creative,
        no_gravity: false,
        fire_ticks: 0,
        was_touching_water: false,
        random: horizon_core::random::LegacyRandom::new(i64::from(id)),
        age: 0,
        owner: 0,
        guest: datapack_game.lan_acting,
        deflected_by: None,
    });
    datapack_game.player_projectile_shot();
    datapack_game.audio.play_bound(
        "minecraft:item.trident.throw",
        7,
        1.0,
        1.0,
        horizon_client::sound_engine::SoundEntity::new(id, [start.x, start.y, start.z], false),
        None,
    );
}
