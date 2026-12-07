// Adapted from Horizon. See LICENSE-HORIZON.
fn use_hand(datapack_game: &mut Game<'_>, block_hit: Option<&Hit>) -> Result<bool> {
    datapack_game.use_failed = false;
    // isSecondaryUseActive with something in either hand keeps blocks
    // from reacting.
    let sneaking = datapack_game.keys.held(Mapping::Sneak);
    let hands_full =
        datapack_game.stack_in(datapack_game.selected).is_some() || datapack_game.offhand.is_some();
    let mut anchor_passed = false;
    // Native mods, where ServerPlayerGameMode.useItemOn starts: a
    // canceled click does nothing (a guest's block is sent back).
    // A slow tick's line names the phase of a use that took it (#8669): the mods' hook,
    // the block's own use, then the item's.
    if let Some(hit) = block_hit {
        let mut canceled = false;
        horizon_client::spans::time("use_mods", || {
            datapack_game.native_right_click_block(hit.pos, hit.face, &mut canceled);
            let hand = datapack_game.hand;
            datapack_game.native_right_click_block_v2(hit.pos, hit.face, hand, &mut canceled);
        });
        if canceled {
            // Nothing was used, so nothing consumed the action.
            datapack_game.use_failed = true;
            return Ok(true);
        }
    }
    // MultiPlayerGameMode.useItemOn: blocks react first.
    let block_phase = horizon_client::spans::guard("use_block");
    if !(sneaking && hands_full)
        && let Some(hit) = block_hit
    {
        let held = datapack_game.held().cloned();
        if datapack_game.use_lectern(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_sign_applicator(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_golem_statue(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_jukebox(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if let Some(swings) = datapack_game.use_shelf(hit) {
            let used = held.unwrap_or_else(|| ItemStack::new("minecraft:air", 0));
            datapack_game.trigger_block("minecraft:item_used_on_block", hit.pos, &used);
            if swings {
                datapack_game.swing_arm();
            }
            return Ok(true);
        }
        if let Some(swings) = datapack_game.use_chiseled_bookshelf(hit, held.as_ref()) {
            if swings {
                datapack_game.swing_arm();
            }
            return Ok(true);
        }
        if datapack_game.use_composter(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_vault(hit.pos, held.as_ref())? {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_decorated_pot(hit.pos, held.as_ref()) {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_pumpkin(hit.pos, hit.face, held.as_ref())? {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_beehive(hit.pos, held.as_ref())? {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_campfire_douse(hit.pos, held.as_ref())? {
            datapack_game.swing_arm();
            return Ok(true);
        }
        if datapack_game.use_redstone_ore(hit.pos, held.as_ref())? {
            datapack_game.swing_arm();
            return Ok(true);
        }
        match datapack_game.use_respawn_anchor(hit.pos, held.as_ref())? {
            respawn_anchor::AnchorUse::Charged => {
                datapack_game.swing_arm();
                return Ok(true);
            }
            // The main hand passes; its item is used, then the off hand's glowstone.
            respawn_anchor::AnchorUse::Pass => anchor_passed = true,
            respawn_anchor::AnchorUse::Other => {}
        }
        // CeilingHangingSignBlock.useItemOn: a hanging sign aimed at the
        // underside passes, so the next sign chains below instead of
        // opening the editor, unless the side has click commands to run
        // (`shouldTryToChainAnotherHangingSign`).
        let chains_sign = hit.face == [0, -1, 0]
            // `instanceof HangingSignItem`, independent of the item's name.
            && held.as_ref().is_some_and(|s| {
                datapack_game.res.behaviours().item_binding(&s.item)
                    .is_some_and(|i| i.kind == horizon_world::level::ItemKind::HangingSign)
            })
            && datapack_game
                .res
                .facts()
                .get(datapack_game.world.block(hit.pos[0], hit.pos[1], hit.pos[2]))
                .has_class("CeilingHangingSignBlock")
            && matches!(
                datapack_game.world
                    .block_entities
                    .get(&(hit.pos[0], hit.pos[1], hit.pos[2])),
                Some(BlockEntity::Sign(_))
            )
            && !datapack_game.sign_can_execute_click_commands((hit.pos[0], hit.pos[1], hit.pos[2]));
        // TRY_WITH_EMPTY_HAND: only the main hand's turn uses the block
        // itself (useWithoutItem).
        if !anchor_passed && !chains_sign && datapack_game.hand == Hand::Main {
            let face = match hit.face {
                [0, 1, 0] => Direction::Up,
                [0, -1, 0] => Direction::Down,
                [0, 0, -1] => Direction::North,
                [0, 0, 1] => Direction::South,
                [-1, 0, 0] => Direction::West,
                _ => Direction::East,
            };
            let player = datapack_game.use_context();
            let at = Vec3::new(hit.point[0], hit.point[1], hit.point[2]);
            let item = held.as_ref().map(|s| s.item.to_string());
            let cake = datapack_game
                .world
                .block(hit.pos[0], hit.pos[1], hit.pos[2]);
            let adds_candle = datapack_game
                .with_level(|b, _, _| b.cake_candle_state(cake, item.as_deref()).is_some());
            let pots_flower = datapack_game
                .with_level(|b, _, _| b.potted_flower_state(cake, item.as_deref()).is_some());
            let (result, branch) = datapack_game.with_level(|b, level, ticks| {
                b.use_item_on_branch(
                    level,
                    ticks,
                    BlockPos::new(hit.pos[0], hit.pos[1], hit.pos[2]),
                    face,
                    at,
                    player,
                    item.as_deref(),
                )
            });
            datapack_game.process_level_events()?;
            // CakeBlock.useItemOn: the candle is used up and counted.
            if adds_candle
                && result == horizon_world::level::InteractionResult::Success
                && let Some(used) = held.as_ref()
            {
                datapack_game.award_stat("used", &used.item, 1);
                datapack_game.consume_held();
            }
            // FlowerPotBlock.useItemOn: the plant is potted, used up, and counted.
            if pots_flower
                && result == horizon_world::level::InteractionResult::Success
                && let Some(used) = held.as_ref()
            {
                datapack_game.award_stat("used", &used.item, 1);
                datapack_game.award_custom_stat("pot_flower", 1);
                datapack_game.consume_held();
                if let (Some(player), Some(name)) = (
                    datapack_game.lan_acting_uuid,
                    datapack_game.lan_acting_name.clone(),
                ) {
                    datapack_game
                        .native_player_flower_pot_manipulate(player, &name, hit.pos, &used.item);
                }
            }
            // NoteBlock.useWithoutItem (tuned) and BellBlock.onHit (rung).
            if result == horizon_world::level::InteractionResult::Success {
                let name = datapack_game
                    .res
                    .facts()
                    .get(
                        datapack_game
                            .world
                            .block(hit.pos[0], hit.pos[1], hit.pos[2]),
                    )
                    .name
                    .clone();
                match &*name {
                    "minecraft:note_block" => datapack_game.award_custom_stat("tune_noteblock", 1),
                    "minecraft:bell" => datapack_game.award_custom_stat("bell_ring", 1),
                    "minecraft:lever" => datapack_game.lever_puff(hit.pos),
                    _ => {}
                }
            }
            if result.consumes_action() {
                // ServerPlayerGameMode.useItemOn: ITEM_USED_ON_BLOCK with
                // the stack before the use, or DEFAULT_BLOCK_USE.
                match branch {
                    horizon_world::level::UseBranch::ItemOn => {
                        let used = held.unwrap_or_else(|| ItemStack::new("minecraft:air", 0));
                        datapack_game.trigger_block("minecraft:item_used_on_block", hit.pos, &used);
                    }
                    horizon_world::level::UseBranch::WithoutItem => {
                        datapack_game.trigger_default_block_use(hit.pos);
                    }
                }
                if result.should_swing() {
                    // SUCCESS swings on the client too; the beds, light,
                    // respawn anchor and sign's own uses are SUCCESS_SERVER.
                    if server_only_block_use(datapack_game.res.facts().get(cake), branch) {
                        datapack_game.swing_arm();
                    } else {
                        datapack_game.swing_arm_predicted();
                    }
                }
                return Ok(true);
            }
        }
    }
    drop(block_phase);
    let _item_phase = horizon_client::spans::guard("use_item");
    let Some(stack) = datapack_game.held().cloned() else {
        return Ok(false);
    };
    let Some(info) = datapack_game.items().get(&stack.item).cloned() else {
        return Ok(false);
    };
    // ServerPlayerGameMode.useItem and useItemOn: an item on cooldown is
    // not used (PASS, so the other hand may still act).
    if datapack_game
        .cooldowns
        .is_on_cooldown(&horizon_client::cooldowns::group(
            &stack,
            info.use_cooldown.as_ref(),
        ))
    {
        return Ok(false);
    }
    // Native mods, where ItemStack.useOn and Item.use start: the block
    // aimed at had its turn, and the item is off cooldown. A guest's
    // UseItemOn reaches only useOn, its UseItem only use.
    let on_block = matches!(datapack_game.guest_use, Some(GuestUse::OnBlock(_)));
    let mut claimed = false;
    if let Some(hit) = block_hit {
        datapack_game.native_use_item_on(&stack, hit.pos, hit.face, &mut claimed);
    }
    if !claimed && !on_block {
        datapack_game.native_use_item(&stack, &mut claimed);
    }
    if claimed {
        datapack_game.swing_arm();
        return Ok(true);
    }
    // ItemStack.useOn: after the block's own useItemOn/useWithoutItem
    // passed. DebugStickItem.useOn cycles the selected property.
    if let Some(hit) = block_hit
        && let Some(success) = datapack_game.debug_stick_use_on(hit.pos)?
    {
        // `Minecraft.startUseItem`: the stick's client-side `useOn` is
        // SUCCESS, so the actor's hand swings; a remote guest swings in
        // its own client, not on the server.
        if datapack_game.lan_acting.is_none() {
            datapack_game.swing_arm();
        }
        if success {
            // `ServerPlayerGameMode.useItemOn`: a consuming `useOn`
            // triggers ITEM_USED_ON_BLOCK with the stack before the use.
            datapack_game.trigger_block("minecraft:item_used_on_block", hit.pos, &stack);
        } else {
            // DebugStickItem.useOn's FAIL.
            datapack_game.use_failed = true;
        }
        return Ok(true);
    }
    // TntBlock.useItemOn is the block's own: a sneak with something in hand skips it, and
    // the flint and steel or fire charge lights a fire on the TNT instead.
    if block_hit.is_some()
        && (datapack_game.use_bone_meal(&stack)?
            || (!(sneaking && hands_full) && datapack_game.ignite_tnt(&stack)?))
    {
        return Ok(true);
    }
    // ShearsItem.useOn: shears crop a growing plant's head to its top age.
    if let Some(hit) = block_hit
        && datapack_game.shears_crop(hit.pos, &stack)?
    {
        return Ok(true);
    }
    // A guest's UseItemOn stops at ItemStack.useOn: what Item.use does
    // (throw, drink, eat, raise, equip) waits for its UseItem.
    let spawn_egg = stack.item.ends_with("_spawn_egg");
    use horizon_client::first_person::UseResult;
    let swings = datapack_game.swings_started;
    match datapack_game.use_tool(&stack, block_hit.is_some())? {
        UseResult::Success { swing } => {
            if (UseResult::Success { swing }).should_swing(swings, datapack_game.swings_started) {
                datapack_game.swing_arm();
            }
            return Ok(true);
        }
        UseResult::Fail => {
            datapack_game.use_failed = true;
            return Ok(true);
        }
        UseResult::Pass => {}
    }
    // PotionItem.useOn comes before PotionItem.use's drink.
    if let Some(hit) = block_hit
        && datapack_game.use_water_bottle_on_block(hit.pos, hit.face, &stack)?
    {
        return Ok(true);
    }
    // a mod's item used over time: its Item.use, once a block item's
    // useOn had its turn.
    if !on_block
        && (info.block.is_none() || block_hit.is_none())
        && datapack_game.start_mod_use(&stack)
    {
        return Ok(true);
    }
    if (!on_block && datapack_game.use_potion_item(&stack)?)
        || ((!on_block || (spawn_egg && block_hit.is_some()))
            && datapack_game.throw_item(&stack)?)
    {
        return Ok(true);
    }
    // BrushItem.useOn: brushing starts on the block aimed at (CONSUME).
    if block_hit.is_some()
        && horizon_client::mod_content::datapack_items::behavior_id(&stack.item)
            == "minecraft:brush"
    {
        datapack_game.start_using_item();
        return Ok(true);
    }
    if !on_block
        && (datapack_game.raise_shield(datapack_game.held_slot())
            || datapack_game.use_fishing_rod(&stack)
        || datapack_game.use_crossbow(&stack)
        || datapack_game.use_trident(&stack)
        || datapack_game.use_spear(&stack)
        || datapack_game.boost_firework(&stack)
        || datapack_game.use_empty_map(&stack)
            || datapack_game.use_book(&stack)
            // KnowledgeBookItem.use: the recipes it names become known.
            || datapack_game.use_knowledge_book(&stack)
            // Block items (heads, carved pumpkins) aimed at a block are
            // placed first (useItemOn before useItem).
            || (!(info.block.is_some() && block_hit.is_some())
                && datapack_game.equip_from_hand(&stack)))
    {
        return Ok(true);
    }
    if !on_block
        && horizon_client::mod_content::datapack_items::behavior_id(&stack.item)
            == "minecraft:spyglass"
    {
        datapack_game.use_spyglass();
        return Ok(true);
    }
    // FoodOnAStickItem.use with no boost (not riding its mount, or the
    // mount refused): PASS, but counted as a use of the stick.
    if !on_block
        && matches!(
            &*stack.item,
            "minecraft:carrot_on_a_stick" | "minecraft:warped_fungus_on_a_stick"
        )
    {
        datapack_game.award_stat("used", &stack.item, 1);
    }
    // BundleItem.use: startUsingItem, then onUseTick empties it.
    if !on_block && info.bundle {
        datapack_game.start_using_item();
        datapack_game.swing_arm();
        return Ok(true);
    }
    if !on_block
        && horizon_client::mod_content::datapack_items::behavior_id(&stack.item)
            == "minecraft:goat_horn"
    {
        datapack_game.use_instrument(&stack);
        return Ok(true);
    }
    if !on_block
        && horizon_client::mod_content::datapack_items::behavior_id(&stack.item) == "minecraft:bow"
    {
        // BowItem.use: ArrowNockEvent, then FAIL without ammunition.
        let found_projectile = datapack_game.get_projectile(&stack).is_some();
        let has_ammo = found_projectile || datapack_game.creative;
        let player = horizon_client::lan::playerdata::ints_uuid(datapack_game.acting_player_uuid());
        let name = datapack_game.acting_player_name().to_owned();
        let (hand, mut cancel) = (datapack_game.hand, false);
        datapack_game.native_arrow_nock(player, &name, &stack, hand, has_ammo, &mut cancel);
        if has_ammo && !cancel {
            datapack_game.start_using_item();
        }
        return Ok(true);
    }
    // Block foods attempt placement before starting consumption.
    if !on_block
        && (info.block.is_none() || block_hit.is_none())
        && datapack_game.start_eating(&info)
    {
        return Ok(true);
    }
    // BoatItem.use also performs its own fluid/block raycast.
    if !on_block && datapack_game.place_boat(&stack) {
        return Ok(true);
    }
    if let Some(hit) = block_hit
        && (datapack_game.launch_firework(hit, &stack)
            || datapack_game.place_minecart(hit, &stack)
            || datapack_game.place_painting(hit, &stack)
            || datapack_game.place_item_frame(hit, &stack)
            || datapack_game.use_lodestone_compass(hit, &stack)
            || datapack_game.use_map_on_banner(hit, &stack)
            || datapack_game.place_armor_stand(hit, &stack)
            || datapack_game.place_cushion(hit, &stack)
            || datapack_game.place_end_crystal(hit, &stack))
    {
        return Ok(true);
    }
    if datapack_game.use_ender_eye(&stack, block_hit.is_some())? {
        return Ok(true);
    }
    // PlaceOnWaterBlockItem.use: the lily pad and frogspawn aim at the block
    // or water source the SOURCE_ONLY ray meets and are placed on the
    // position above it.
    let water_hit;
    let hit = if matches!(&*stack.item, "minecraft:lily_pad" | "minecraft:frogspawn") {
        let Some(h) = datapack_game.pick_fluid() else {
            return Ok(false);
        };
        water_hit = Hit {
            pos: [h.pos[0], h.pos[1] + 1, h.pos[2]],
            ..h
        };
        &water_hit
    } else {
        let Some(hit) = block_hit else {
            return Ok(false);
        };
        hit
    };
    if info.block.is_none() {
        return Ok(false);
    }
    if !datapack_game.may_build() && !datapack_game.can_place_on_in_adventure(hit.pos) {
        // ItemStack.useOn passes in adventure mode; useItem eats.
        return Ok(!on_block && datapack_game.start_eating(&info));
    }
    let face = match hit.face {
        [0, 1, 0] => Direction::Up,
        [0, -1, 0] => Direction::Down,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        _ => Direction::East,
    };
    // BlockItem.place through the vanilla placement rules.
    let ctx = PlaceContext {
        clicked_pos: BlockPos::new(hit.pos[0], hit.pos[1], hit.pos[2]),
        face,
        hit: Vec3::new(hit.point[0], hit.point[1], hit.point[2]),
        inside: false,
        yaw: datapack_game.yaw,
        pitch: datapack_game.pitch,
        sneaking: datapack_game.keys.held(Mapping::Sneak),
        item: stack.item.to_string(),
        can_use_game_master_blocks: datapack_game.can_use_game_master_blocks(),
    };
    // The mods, once the position and state are known: a canceled
    // placement is a failed one, and the client's prediction is undone.
    if datapack_game.block_place_canceled(&stack, &ctx) {
        datapack_game.use_failed = true;
        datapack_game.guest_inventory_resend = true;
        return Ok(true);
    }
    let outcome = datapack_game.with_level(|b, level, ticks| b.place_block(level, ticks, &ctx));
    let PlaceOutcome::Placed { pos, state } = outcome else {
        datapack_game.process_level_events()?;
        // BlockItem.useOn: a consumable that could not be placed is used,
        // which ItemStack.useOn counts as a use of the item.
        if datapack_game.start_eating(&info) {
            datapack_game.award_stat("used", &stack.item, 1);
        } else {
            // BlockItem.place's FAIL.
            datapack_game.use_failed = true;
        }
        return Ok(true);
    };
    let target = [pos.x, pos.y, pos.z];
    let state = datapack_game.apply_item_block_state(target, state, &stack)?;
    let name = datapack_game.res.facts().get(state).name.clone();
    if let Some(entity) = datapack_game.new_block_entity(&name) {
        let key = (target[0], target[1], target[2]);
        datapack_game.world.block_entities.insert(key, entity);
        let game_master = datapack_game.can_use_game_master_blocks();
        datapack_game.apply_placed_item(target, &stack, game_master);
        // Block.setPlacedBy.
        match datapack_game.world.block_entities.get(&key) {
            Some(BlockEntity::CommandBlock(_)) => {
                let data = stack.data().is_some_and(|d| {
                    d.other(horizon_client::block_entity_item::BLOCK_ENTITY_DATA)
                        .is_some()
                });
                datapack_game.command_block_placed(key, !data);
            }
            Some(BlockEntity::StructureBlock(_)) => datapack_game.structure_block_placed(key),
            Some(BlockEntity::JigsawBlock(_)) => datapack_game.jigsaw_block_placed(key),
            Some(BlockEntity::TestBlock(_)) => datapack_game.test_block_placed(key),
            Some(BlockEntity::Jukebox(_)) => datapack_game.jukebox_placed(target, &stack),
            Some(BlockEntity::Sign(sign)) if !sign.waxed => {
                datapack_game.open_sign_editor(key, true)
            }
            _ => {}
        }
    }
    // BlockItem.place's SUCCESS: the client swings with its own prediction.
    datapack_game.swing_arm_predicted();
    // BlockItem.place's sound is among the level events;
    // SolidBucketItem.getPlaceSound replaces it with the bucket's own.
    let solid_bucket = &*stack.item == "minecraft:powder_snow_bucket";
    if solid_bucket {
        for event in &mut datapack_game.level_events {
            if let LevelEvent::Sound { pos: at, sound, .. } = event
                && *at == pos
            {
                *sound = "minecraft:item.bucket.empty_powder_snow".into();
            }
        }
    }
    datapack_game.process_level_events()?;
    // BlockItem.place: the used statistic and the placed_block trigger.
    datapack_game.award_stat("used", &stack.item, 1);
    datapack_game.trigger_block("minecraft:placed_block", target, &stack);
    datapack_game.native_place_block(&stack, target, state);
    datapack_game.check_wither_spawn(target)?;
    datapack_game.check_golem_spawn(target)?;
    datapack_game.consume_held();
    // SolidBucketItem.useOn: BucketItem.getEmptySuccessItem in hand.
    if solid_bucket && !datapack_game.creative {
        *datapack_game.held_mut() = Some(ItemStack::new("minecraft:bucket", 1));
    }
    Ok(true)
}
