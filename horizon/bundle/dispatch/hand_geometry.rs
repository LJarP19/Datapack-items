// Adapted from Horizon. See LICENSE-HORIZON.
fn hand_geometry(datapack_game: &mut Game<'_>, alpha: f64) -> (Vec<Vertex>, Vec<(u32, i32)>) {
    let mut out = Vec::new();
    let mut runs = Vec::new();
    // F1 hides both; a native HUD mode may keep the hands visible. A
    // studio replay never draws them.
    if datapack_game.studio_replay.is_some()
        || !datapack_game.ui.hands_drawn(
            datapack_game.spectator(),
            datapack_game.sleeping.is_some(),
            datapack_game.camera_type.first_person(),
            datapack_game
                .player
                .as_ref()
                .is_some_and(|p| !p.health.dead_or_dying()),
            datapack_game.screen == Screen::Dead,
        )
    {
        return (out, runs);
    }
    let a = alpha as f32;
    // FirstPersonHandsAndItemsRenderer: the swing goes to the hand that
    // swings; each hand has its inverse arm height (the swap scale is 1
    // for every item but spears).
    let swing = datapack_game.swing.animation(a);
    let attacks = Hand::BOTH.map(|h| {
        if datapack_game.swing.attack_hand() == h {
            swing
        } else {
            0.0
        }
    });
    let heights = datapack_game.heights.interpolated(a);
    // The hand sway: both hands turn by a tenth of the bobs' lag.
    let to_world = datapack_game.sway.to_world(a, &datapack_game.view);
    let eye = datapack_game.eye_position().unwrap_or_default();
    let light = datapack_game.world.light(
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
    let shown = datapack_game.hands_to_render();
    let used_hand = datapack_game.used_hand();
    let spinning = datapack_game
        .player
        .as_ref()
        .is_some_and(|p| p.auto_spin_attack_ticks > 0);
    let items = datapack_game.visible_hand_items();
    let off_hand_empty = items[1].is_none();
    // Combat feel Legacy: a sword is held up while use is held, as 1.8.9's block looked.
    // Only the picture changes: the clicks and what they send stay 26.3's.
    let legacy_block = datapack_game.settings.extras.pvp.combat.legacy
        && datapack_game.right
        && datapack_game.screen == Screen::Playing
        && items[0]
            .as_ref()
            .is_some_and(|s| s.item.ends_with("_sword"))
        && match used_hand {
            None => true,
            Some(Hand::Off) => items[1]
                .as_ref()
                .is_some_and(|s| &*s.item == "minecraft:shield"),
            Some(Hand::Main) => false,
        };
    for (i, (hand, item)) in Hand::BOTH.into_iter().zip(items).enumerate() {
        if !shown[i] {
            continue;
        }
        let scale = item.as_ref().map_or(1.0, |stack| {
            datapack_game
                .pack
                .item_renderer
                .models
                .swap_animation_scale(&horizon_client::item_render::stack_view(stack))
        });
        let attack = attacks[i];
        let inverse_height = horizon_client::first_person::equip_displacement(heights[i], scale);
        let mut canceled = false;
        datapack_game.native_render_hand(
            hand,
            item.as_ref(),
            a,
            attack,
            inverse_height,
            &mut canceled,
        );
        if canceled {
            continue;
        }
        let (mut x, mut y, mut z, mut pitch, mut yaw, mut roll, mut pose_scale) =
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0);
        datapack_game.native_render_hand_pose(
            hand,
            item.as_ref(),
            a,
            attack,
            inverse_height,
            &mut x,
            &mut y,
            &mut z,
            &mut pitch,
            &mut yaw,
            &mut roll,
            &mut pose_scale,
        );
        // No mod moved the hand (always so without one): no matrices to build.
        let pose = [x, y, z, pitch, yaw, roll, pose_scale];
        let to_world = if pose == [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0] {
            to_world
        } else {
            to_world * native_hooks::hand_pose_matrix(pose)
        };
        // The main hand on its arm, the off hand on the other one.
        let left = datapack_game.settings.main_hand_left != (hand == Hand::Off);
        // A Legacy sword held up hides the off hand's shield.
        if hand == Hand::Off && legacy_block {
            continue;
        }
        let Some(stack) = item else {
            // renderArmWithItem: only the main hand's empty arm shows,
            // on the main arm (the left one with the main hand set to
            // left), and not while the player is invisible.
            if hand == Hand::Off || datapack_game.own_invisible() {
                continue;
            }
            // renderPlayerArm
            let m = to_world
                * horizon_client::first_person::player_arm_pose(left, inverse_height, attack);
            runs.push((out.len() as u32, 0));
            datapack_game.first_person_arm(left, m, packed, &mut out);
            continue;
        };
        let item_id = datapack_game.rendered_item_id(&stack.item);
        if let Some(id) = maps::map_id(&stack) {
            use horizon_client::first_person::{MapHold, map_arm_poses, one_handed_map_pose};
            let hold = MapHold::of(hand, off_hand_empty);
            // renderOneHandedMap and renderTwoHandedMap: the arms under
            // the map, unless the player is invisible.
            if !datapack_game.own_invisible() {
                runs.push((out.len() as u32, 0));
                for (arm, pose) in
                    map_arm_poses(hold, left, datapack_game.pitch, inverse_height, attack)
                {
                    datapack_game.first_person_arm(arm, to_world * pose, packed, &mut out);
                }
            }
            runs.push((out.len() as u32, item_id));
            match hold {
                MapHold::TwoHanded => datapack_game.two_handed_map_geometry(
                    to_world,
                    attack,
                    inverse_height,
                    id,
                    packed,
                    &mut out,
                ),
                MapHold::OneHanded => datapack_game.held_map(
                    to_world * one_handed_map_pose(left, inverse_height, attack),
                    id,
                    packed,
                    &mut out,
                ),
            }
            continue;
        }
        let mut owner = datapack_game.player_owner(Some(&stack));
        // The other hand may hold an equal stack: only the used
        // hand's item is in use, only the main hand's selected.
        owner.using_this_item &= used_hand == Some(hand);
        if hand == Hand::Off {
            owner.is_selected = false;
            owner.is_carried = false;
        }
        // The hand renderer's copy of the main hand stack.
        owner.fishing_cast_with_this_item =
            datapack_game.main_hand_rod() && datapack_game.cast_rod() == Some(&stack);
        let using = owner.using_this_item && owner.use_item_remaining_ticks > 0;
        let ticks_used =
            owner.use_duration as f32 - (owner.use_item_remaining_ticks as f32 - a + 1.0);
        use horizon_client::first_person::ItemPose;
        // ItemUseAnimation.SPEAR.
        let spear = using
            .then(|| horizon_client::spear::Kinetic::of(&stack.item))
            .flatten()
            .map(|kinetic| ItemPose::Spear {
                kinetic,
                time_held: ticks_used,
                ticks_since_hit: datapack_game.kinetic_hit_ticks(a),
            });
        let pose = match horizon_client::mod_content::datapack_items::behavior_id(&stack.item) {
            _ if let Some(pose) = spear => pose,
            "minecraft:bow" if using => ItemPose::Bow { ticks_used },
            "minecraft:crossbow" => {
                let charged = stack.data().is_some_and(|d| !d.charged.is_empty());
                ItemPose::Crossbow {
                    ticks_used: (using && !charged).then_some(ticks_used),
                    charge_duration: owner.crossbow_charge_duration as f32,
                    // Only the main hand turns a charged crossbow aside.
                    charged: charged && hand == Hand::Main,
                }
            }
            "minecraft:trident" if using => ItemPose::Trident { ticks_used },
            // ItemUseAnimation.BRUSH: applyBrushTransform.
            "minecraft:brush" if using => ItemPose::Brush {
                remaining: owner.use_item_remaining_ticks as f32,
                partial: a,
            },
            _ if using => {
                let components = datapack_game
                    .pack
                    .item_renderer
                    .models
                    .components(&horizon_client::item_render::stack_view(&stack));
                let mut animation = components
                    .get("minecraft:consumable")
                    .map_or(horizon_world::consumable::UseAnimation::None, |c| {
                        horizon_client::first_person::consumable_animation(c)
                    });
                datapack_game.native_use_animation(&stack, &mut animation);
                item_use::use_pose(
                    animation,
                    owner.use_item_remaining_ticks as f32,
                    owner.use_duration as f32,
                    a,
                )
            }
            _ if spinning => ItemPose::SpinAttack,
            // ItemInHandRenderer: a STAB swing of this hand jabs.
            _ if datapack_game
                .swing
                .current
                .is_some_and(|c| c.hand == hand && c.animation.kind == 2) =>
            {
                ItemPose::Stab
            }
            _ => ItemPose::Swing,
        };
        let mut m =
            to_world * horizon_client::first_person::item_pose(left, inverse_height, attack, pose);
        // PvP & HUD's shield size (100% is vanilla's), toward the hand holding it.
        let shield_size = datapack_game.settings.extras.pvp.tweaks.shield_size;
        if shield_size != 100 && &*stack.item == "minecraft:shield" {
            m *= glam::Mat4::from_scale(glam::Vec3::splat(f32::from(shield_size) / 100.0));
        }
        // Seeded by the player id plus the context ordinal.
        let (context, seed) = if left {
            (
                horizon_assets::item_model::DisplayContext::FirstPersonLeftHand,
                3,
            )
        } else {
            (
                horizon_assets::item_model::DisplayContext::FirstPersonRightHand,
                4,
            )
        };
        let cit_hand = if hand == Hand::Off {
            horizon_client::cit::Hand::Off
        } else {
            horizon_client::cit::Hand::Main
        };
        let state =
            datapack_game.resolve_item_in_hand(&stack, context, Some(&owner), seed, cit_hand);
        // Combat feel Legacy: 1.8.9's pose for a flat item drawn with vanilla's display.
        if datapack_game.settings.extras.pvp.combat.legacy
            && !state.layers.is_empty()
            && state
                .layers
                .iter()
                .all(|l| horizon_client::first_person::is_modern_flat_display(&l.matrix, left))
            && let Some(legacy) = horizon_client::first_person::legacy_item_pose(
                left,
                inverse_height,
                attack,
                pose,
                hand == Hand::Main && legacy_block,
            )
        {
            m = to_world * legacy;
        }
        runs.push((out.len() as u32, item_id));
        let light = datapack_game.world.light(
            eye[0].floor() as i32,
            eye[1].floor() as i32,
            eye[2].floor() as i32,
        );
        datapack_game.submit_item_world(
            &state,
            m,
            block_entity_render::vertex_light(light),
            &mut out,
        );
    }
    // The hand has its own submit storage, which never uses improved
    // transparency (`LevelRenderer` alone calls `setUseImprovedTransparency`):
    // a held player head stays classic.
    for vertex in &mut out {
        vertex.layer &= !horizon_client::gfx::OIT_ENTITY;
    }
    (out, runs)
}
