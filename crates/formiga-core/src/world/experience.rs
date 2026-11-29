use super::*;

pub(super) const OBSERVATION_INTERVAL_SECS: f32 = 60.0;

/// The share of the way every learned leaning drifts back toward where the companion's own nature
/// rests it, for each minute it spends out and about: about half the way in a day of company.
/// Something that keeps happening keeps a leaning up; something that stops happening lets it go.
pub(super) const FADE_PER_MINUTE: f32 = 1.0 / 2000.0;

/// How readily a companion learns from something, given how far its nature already leans toward
/// what that something teaches, from -1 to 1: from a quarter as readily to one and three quarters.
fn readily(lean: f32) -> f32 {
    (1.0 + lean.clamp(-1.0, 1.0) * 0.75).clamp(0.25, 1.75)
}

/// How far an axis leans from its middle, from -1 to 1.
fn lean(value: f32) -> f32 {
    (value - 0.5) * 2.0
}

impl World {
    pub(super) fn sample_observations(&mut self, dt: f32, desktop: &DesktopSnapshot) {
        if !self.save.settings.visible || self.save.settings.paused {
            return;
        }
        self.observation_elapsed += dt.max(0.0);
        if self.observation_elapsed < OBSERVATION_INTERVAL_SECS {
            return;
        }
        self.observation_elapsed %= OBSERVATION_INTERVAL_SECS;
        // Time passes for what the colony feels wherever it is spending it.
        self.fade_feelings();
        for creature in &self.save.creatures {
            if creature.state.arrival_delay_secs > 0.0 {
                continue;
            }
            let Some((display, region)) = display_region(
                desktop,
                creature.state.surface.monitor_id,
                creature.state.position,
            ) else {
                continue;
            };
            let nearby_creature = self
                .save
                .creatures
                .iter()
                .filter(|other| other.id != creature.id && other.state.arrival_delay_secs <= 0.0)
                .map(|other| {
                    (
                        creature.state.position.distance(other.state.position),
                        other.id,
                    )
                })
                .filter(|(distance, _)| *distance <= 120.0)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, id)| id);
            Self::emit(
                &mut self.events,
                WorldEvent::ObservationElapsed {
                    creature_id: creature.id,
                    display,
                    region,
                    on_ledge: creature.state.surface.kind == SurfaceKind::WindowLedge,
                    riding_window: creature.state.action == ActionKind::RideWindow,
                    nearby_creature,
                    active_seconds: OBSERVATION_INTERVAL_SECS as u8,
                },
            );
        }

        // A home visit seats every companion a step from a neighbour, so who is near whom there
        // says where the village put them rather than who they choose to be beside. The pair
        // timers are left untouched rather than cleared, so an afternoon at home neither builds a
        // bond nor spends the calm minutes a pair had already gathered.
        if self.save.home.is_active() {
            return;
        }

        let mut calm_pairs = BTreeSet::new();
        for (index, first) in self.save.creatures.iter().enumerate() {
            for second in self.save.creatures.iter().skip(index + 1) {
                if first.state.arrival_delay_secs > 0.0
                    || second.state.arrival_delay_secs > 0.0
                    || first.state.surface.monitor_id != second.state.surface.monitor_id
                    || first.state.position.distance(second.state.position) > 120.0
                    || !calm_for_proximity(first.state.action)
                    || !calm_for_proximity(second.state.action)
                {
                    continue;
                }
                let pair = canonical_creature_pair(first.id, second.id).expect("distinct pair");
                calm_pairs.insert(pair);
                let elapsed = self.calm_proximity_seconds.entry(pair).or_default();
                *elapsed = elapsed.saturating_add(OBSERVATION_INTERVAL_SECS as u16);
                if *elapsed >= 5 * 60 {
                    *elapsed -= 5 * 60;
                    Self::emit(
                        &mut self.events,
                        WorldEvent::BondInteraction {
                            a: pair.0,
                            b: pair.1,
                            experience: RelationshipExperience::CalmProximity,
                        },
                    );
                }
            }
        }
        self.calm_proximity_seconds
            .retain(|pair, _| calm_pairs.contains(pair));
    }

    pub(super) fn project_events(&mut self, now: OffsetDateTime) {
        if self.projected_events >= self.events.len() {
            return;
        }
        let pending = self.events[self.projected_events..].to_vec();
        self.projected_events = self.events.len();
        let mut changed_profiles = Vec::new();

        for event in pending {
            // A first find of each trinket goes in the scrapbook, with the finder's name kept so
            // the record still reads if that creature later leaves.
            if let WorldEvent::ActionCompleted {
                creature_id,
                action: ActionKind::PresentDiscovery,
            } = event
                && let Some(finder) = self.save.creatures.iter().find(|c| c.id == creature_id)
            {
                let (variant, name) = (finder.state.activity_variant, finder.name.clone());
                self.save
                    .companion
                    .remember_discovery(variant, creature_id, name, now);
                let day = local_time_or_utc(now).date().to_julian_day();
                self.save.finds_today = FindsToday {
                    day,
                    count: self.save.finds_today.on(day).saturating_add(1),
                };
            }
            self.save.companion.record(&event, now);
            // What a companion's temperament might make something of, for the next tick.
            match &event {
                WorldEvent::CreaturePetted { creature_id } => {
                    self.antics.cue(antics::Cue::Petted(*creature_id));
                }
                WorldEvent::ActionStarted {
                    creature_id,
                    action: ActionKind::Eat,
                } => self.antics.cue(antics::Cue::Eating(*creature_id)),
                WorldEvent::WindowReaction {
                    creature_id,
                    action: ActionKind::ReactToWindow,
                } => self.antics.cue(antics::Cue::Startled(*creature_id)),
                WorldEvent::ActionCompleted {
                    creature_id,
                    action: ActionKind::ClimbWindow,
                } => self.antics.cue(antics::Cue::Climbed(*creature_id)),
                WorldEvent::ActionCompleted {
                    creature_id,
                    action: ActionKind::PresentDiscovery,
                } => self.antics.cue(antics::Cue::Found(*creature_id)),
                _ => {}
            }
            match event {
                WorldEvent::CreaturePetted { creature_id } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        creature.memory.times_petted =
                            creature.memory.times_petted.saturating_add(1);
                        let a = creature.temperament().axes;
                        let warmth = readily(lean(a.affection) - lean(a.suspicion));
                        LearnedTendencies::learn(
                            &mut creature.tendencies.cursor_trust,
                            3.0 * warmth,
                        );
                        LearnedTendencies::learn(
                            &mut creature.tendencies.sociability,
                            1.5 * readily(lean(a.social)),
                        );
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::OfferAnswered {
                    creature_id,
                    accepted,
                    ..
                } => {
                    // Being asked is the kind part, and a creature is allowed to say no. Taking
                    // what was offered is the warmer of the two, so it moves a little further.
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        let a = creature.temperament().axes;
                        let warmth = if accepted { 3.0 } else { 1.0 };
                        LearnedTendencies::learn(
                            &mut creature.tendencies.cursor_trust,
                            warmth * readily(lean(a.affection) - lean(a.suspicion)),
                        );
                        if accepted {
                            LearnedTendencies::learn(
                                &mut creature.tendencies.sociability,
                                1.5 * readily(lean(a.social)),
                            );
                        }
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::DragEnded {
                    creature_id,
                    outcome: DragReleaseKind::Tossed { .. },
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        creature.memory.times_tossed =
                            creature.memory.times_tossed.saturating_add(1);
                        // A suspicious companion holds a toss against you for longer.
                        let a = creature.temperament().axes;
                        LearnedTendencies::learn(
                            &mut creature.tendencies.cursor_trust,
                            -8.0 * readily(lean(a.suspicion)),
                        );
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::CreaturePlaced {
                    creature_id,
                    display,
                    region,
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        creature.memory.placements = creature.memory.placements.saturating_add(1);
                        let a = creature.temperament().axes;
                        match &mut creature.memory.preferred_region {
                            Some(preferred)
                                if preferred.display == display && preferred.cell == region =>
                            {
                                preferred.confidence = preferred.confidence.saturating_add(4);
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.routine,
                                    2.0 * readily(-lean(a.impulsiveness)),
                                );
                            }
                            // Somewhere other than its usual spot: a patient one minds, an
                            // impulsive one learns it can be anywhere.
                            Some(preferred) if preferred.confidence > 2 => {
                                preferred.confidence = preferred.confidence.saturating_sub(2);
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.routine,
                                    -readily(lean(a.impulsiveness)),
                                );
                            }
                            preferred => {
                                *preferred = Some(PreferredRegionMemory {
                                    display,
                                    cell: region.min(8),
                                    confidence: 4,
                                });
                            }
                        }
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::SleepInterrupted { creature_id, .. } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        creature.memory.sleep_interruptions =
                            creature.memory.sleep_interruptions.saturating_add(1);
                        let a = creature.temperament().axes;
                        LearnedTendencies::learn(
                            &mut creature.tendencies.sleep_security,
                            -6.0 * readily(lean(a.suspicion)),
                        );
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::CreatureRested {
                    creature_id,
                    uninterrupted_seconds,
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        creature.memory.longest_sleep_seconds = creature
                            .memory
                            .longest_sleep_seconds
                            .max(uninterrupted_seconds);
                        if uninterrupted_seconds >= 15 * 60 {
                            let a = creature.temperament().axes;
                            LearnedTendencies::learn(
                                &mut creature.tendencies.sleep_security,
                                1.5 * readily(-lean(a.energy)),
                            );
                            changed_profiles.push(creature_id);
                        }
                    }
                }
                WorldEvent::ActionCompleted {
                    creature_id,
                    action,
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        let a = creature.temperament().axes;
                        match action {
                            ActionKind::ClimbWindow => {
                                creature.memory.window_climbs =
                                    creature.memory.window_climbs.saturating_add(1);
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.climbing,
                                    0.6 * readily(lean(a.boldness)),
                                );
                                changed_profiles.push(creature_id);
                            }
                            ActionKind::PresentDiscovery => {
                                creature.memory.discoveries_found =
                                    creature.memory.discoveries_found.saturating_add(1);
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.exploration,
                                    3.0 * readily(lean(a.curiosity)),
                                );
                                changed_profiles.push(creature_id);
                            }
                            ActionKind::SoloPlay | ActionKind::SocialPlay => {
                                creature.memory.play_sessions =
                                    creature.memory.play_sessions.saturating_add(1);
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.play,
                                    0.3 * readily(lean(a.playfulness)),
                                );
                                changed_profiles.push(creature_id);
                            }
                            _ => {}
                        }
                    }
                }
                WorldEvent::ObservationElapsed {
                    creature_id,
                    display,
                    on_ledge,
                    riding_window,
                    active_seconds,
                    region,
                    ..
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        if self
                            .surface_memory
                            .familiar(creature_id, creature.state.surface.window_key)
                        {
                            match &mut creature.memory.preferred_region {
                                Some(place) if place.display == display && place.cell == region => {
                                    place.confidence = place.confidence.saturating_add(1);
                                }
                                Some(place) if place.confidence > 0 => place.confidence -= 1,
                                place => {
                                    *place = Some(PreferredRegionMemory {
                                        display,
                                        cell: region.min(8),
                                        confidence: 1,
                                    })
                                }
                            }
                        } else if let Some(place) = &mut creature.memory.preferred_region {
                            place.confidence = place.confidence.saturating_sub(1);
                        }
                        creature.memory.milestone_cooldown_active_seconds = creature
                            .memory
                            .milestone_cooldown_active_seconds
                            .saturating_add(u32::from(active_seconds));
                        if on_ledge {
                            let previous = creature.memory.ledge_seconds / 300;
                            creature.memory.ledge_seconds = creature
                                .memory
                                .ledge_seconds
                                .saturating_add(u32::from(active_seconds));
                            let earned = creature.memory.ledge_seconds / 300 - previous;
                            let a = creature.temperament().axes;
                            for _ in 0..earned {
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.climbing,
                                    0.5 * readily(lean(a.boldness)),
                                );
                            }
                            if earned > 0 {
                                changed_profiles.push(creature_id);
                            }
                        }
                        if riding_window {
                            creature.memory.window_ride_seconds = creature
                                .memory
                                .window_ride_seconds
                                .saturating_add(u32::from(active_seconds));
                        }
                        // A minute out and about: everything it has learned drifts a little back
                        // toward where its own nature rests it.
                        let rest = LearnedTendencies::baseline(&creature.temperament());
                        creature
                            .tendencies
                            .fade_toward(rest, FADE_PER_MINUTE * f32::from(active_seconds) / 60.0);
                        changed_profiles.push(creature_id);
                        match &mut creature.memory.favorite_display {
                            Some(favorite) if favorite.display == display => {
                                favorite.confidence = favorite.confidence.saturating_add(1);
                            }
                            Some(favorite) if favorite.confidence > 0 => {
                                favorite.confidence = favorite.confidence.saturating_sub(1);
                            }
                            favorite => {
                                *favorite = Some(FavoriteDisplayMemory {
                                    display,
                                    confidence: 1,
                                });
                            }
                        }
                    }
                }
                WorldEvent::BondInteraction { a, b, experience } => {
                    // A friend standing by may make something of it (`bond_moments.rs`).
                    self.bond_moments.notice(a, b, experience);
                    // Warm moments together make both a little more sociable, a sociable one more
                    // readily; a squabble or a stolen toy makes both a little less so, and it is the
                    // solitary one that takes it to heart.
                    let social = match experience {
                        RelationshipExperience::Greeting
                        | RelationshipExperience::SharedRest
                        | RelationshipExperience::PositivePlay
                        | RelationshipExperience::HomecomingGreeting => 0.4,
                        RelationshipExperience::Squabble | RelationshipExperience::StoleToy => -1.5,
                        _ => 0.0,
                    };
                    // Something only the second of them minded makes only that one a little less
                    // sociable.
                    if experience.one_sided()
                        && experience != RelationshipExperience::StoleToy
                        && let Some(creature) = creature_mut(&mut self.save.creatures, b)
                    {
                        let axis = lean(creature.temperament().axes.social);
                        LearnedTendencies::learn(
                            &mut creature.tendencies.sociability,
                            -0.5 * readily(-axis),
                        );
                        changed_profiles.push(b);
                    }
                    if social != 0.0 {
                        for id in [a, b] {
                            if let Some(creature) = creature_mut(&mut self.save.creatures, id) {
                                let axis = lean(creature.temperament().axes.social);
                                let readiness = readily(if social > 0.0 { axis } else { -axis });
                                LearnedTendencies::learn(
                                    &mut creature.tendencies.sociability,
                                    social * readiness,
                                );
                                changed_profiles.push(id);
                            }
                        }
                    }
                    // How it lands is the pair's own: their chemistry scales what is shared, and
                    // says how much the one it happened to minds (`chemistry.rs`).
                    let chemistry = self.chemistry_between(a, b);
                    if experience.warm() {
                        self.feelings.keep_up(a, b);
                    }
                    let feelings = &mut self.feelings;
                    if let Some(relationship) =
                        relationship_mut_or_insert(&mut self.save.relationships, a, b)
                    {
                        let before = *relationship;
                        let actor = relationship.side(a).unwrap_or(0);
                        chemistry.land(relationship, experience, actor, &mut |amount| {
                            feelings.roll(amount)
                        });
                        let after = *relationship;
                        if before.affinity < discovery::CLOSE_FRIENDSHIP_AFFINITY
                            && after.affinity >= discovery::CLOSE_FRIENDSHIP_AFFINITY
                        {
                            self.save.companion.remember(
                                Some(a.min(b)),
                                crate::JournalMoment::Friendship(a.max(b)),
                                now,
                            );
                        }
                        // A falling-out is the moment there is a good deal between them, and a
                        // making-up worth writing down is one that had something to make up.
                        if before.tension() < FEELING_STRONG && after.tension() >= FEELING_STRONG {
                            self.save.companion.remember(
                                Some(a.min(b)),
                                crate::JournalMoment::FellOut(a.max(b)),
                                now,
                            );
                        }
                        if experience == RelationshipExperience::MadeUp
                            && before.tension() >= FEELING_SHOWS
                        {
                            self.save.companion.remember(
                                Some(a),
                                crate::JournalMoment::MadeUp(b),
                                now,
                            );
                        }
                    }
                    match experience {
                        RelationshipExperience::Squabble => {
                            self.antics.cue(antics::Cue::Squabbled(a, b));
                        }
                        RelationshipExperience::StoleToy
                            if chemistry.touchiness[usize::from(a < b)] >= 0.35 =>
                        {
                            self.antics.cue(antics::Cue::Robbed(b, a));
                            self.bond_moments.robbed(a, b);
                        }
                        _ => {}
                    }
                    if let Some(pair) = crate::tally_mut_or_insert(&mut self.save.tallies, a, b) {
                        // The event names whoever began it first, so whether that was the pair's
                        // own first member says which way round it went.
                        let a_began = pair.a == a;
                        pair.tally.count(Some(a_began), experience, now);
                    }
                    self.save.day_book.count_pair(
                        local_day(now),
                        a,
                        b,
                        Some(true),
                        experience.shared_kind(),
                        experience.sought_out(),
                    );
                }
                WorldEvent::HomeAppeared => {
                    for creature in self
                        .save
                        .creatures
                        .iter_mut()
                        .filter(|creature| creature.state.arrival_delay_secs <= 0.0)
                    {
                        creature.memory.home_visits = creature.memory.home_visits.saturating_add(1);
                        let a = creature.temperament().axes;
                        LearnedTendencies::learn(
                            &mut creature.tendencies.home_affinity,
                            1.5 * readily(lean(a.affection) - lean(a.curiosity)),
                        );
                        changed_profiles.push(creature.id);
                    }
                }
                // Shying from the cursor teaches a little wariness of it, and going to see what it
                // is doing a little trust; a start at a window makes high places a little less
                // appealing, to a cautious companion most of all.
                WorldEvent::CursorReaction {
                    creature_id,
                    action,
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        let a = creature.temperament().axes;
                        let delta = match action {
                            ActionKind::AvoidCursor => -0.4 * readily(lean(a.suspicion)),
                            ActionKind::InvestigateCursor => 0.3 * readily(lean(a.curiosity)),
                            _ => 0.0,
                        };
                        LearnedTendencies::learn(&mut creature.tendencies.cursor_trust, delta);
                        changed_profiles.push(creature_id);
                    }
                }
                WorldEvent::WindowReaction {
                    creature_id,
                    action: ActionKind::ReactToWindow,
                } => {
                    if let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) {
                        let a = creature.temperament().axes;
                        LearnedTendencies::learn(
                            &mut creature.tendencies.climbing,
                            -0.8 * readily(-lean(a.boldness)),
                        );
                        changed_profiles.push(creature_id);
                    }
                }
                _ => {}
            }
        }

        changed_profiles.sort_unstable();
        changed_profiles.dedup();
        let can_show_milestone = self.save.settings.visible && !self.save.settings.paused;
        for creature_id in changed_profiles {
            let Some(creature) = creature_mut(&mut self.save.creatures, creature_id) else {
                continue;
            };
            let previous_flags = creature.memory.descriptor_flags;
            if !update_descriptor_flags(&mut creature.memory, creature.tendencies) {
                continue;
            }
            let new_descriptor = ProfileDescriptor::ALL.into_iter().find(|descriptor| {
                previous_flags & descriptor.flag() == 0
                    && creature.memory.descriptor_flags & descriptor.flag() != 0
            });
            let bubble_ready = !creature.memory.milestone_bubble_shown
                || creature.memory.milestone_cooldown_active_seconds >= 12 * 60 * 60;
            let show_milestone = can_show_milestone && new_descriptor.is_some() && bubble_ready;
            if show_milestone {
                creature.memory.milestone_bubble_shown = true;
                creature.memory.milestone_cooldown_active_seconds = 0;
            }
            self.save.companion.record(
                &WorldEvent::ProfileChanged {
                    creature_id,
                    new_descriptor,
                    show_milestone,
                },
                now,
            );
            Self::emit(
                &mut self.events,
                WorldEvent::ProfileChanged {
                    creature_id,
                    new_descriptor,
                    show_milestone,
                },
            );
        }
        self.projected_events = self.events.len();
    }
}
