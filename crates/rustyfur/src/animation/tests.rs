mod tests {
    use crate::animation::*;

    fn clip(name: &str, frame: f32, playback: Playback2D, next: Option<&str>) -> AnimationClip2D {
        AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: name.into(),
            animation: Animation::new(vec![[frame; 4], [frame + 0.125; 4]], 0.125).unwrap(),
            playback,
            on_complete: next.map(str::to_owned),
            events: vec![],
            bones: vec![],
            blend: None,
        }
    }

    #[test]
    fn explicit_fade_interpolates_sprite_frames_and_expires() -> Result<()> {
        let animator = Animator2D {
            clips: vec![
                clip("a", 0., Playback2D::Loop, None),
                clip("b", 0.5, Playback2D::Loop, None),
            ],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "a".into(),
            layers: vec![],
            parameters: vec![],
            transitions: vec![],
        };
        let mut p = AnimationPlayer2D::new(&animator)?;
        p.cross_fade_fixed(&animator, "b", 1., 0.)?;
        p.advance(&animator, 0.25);
        assert!(p.in_transition());
        let blend = p.sprite_blend(&animator).unwrap();
        assert_eq!(blend.weight, 0.25);
        assert_ne!(blend.first, blend.second);
        assert_eq!(p.next_clip(&animator).unwrap().0, "b");
        p.advance(&animator, 0.75);
        assert!(!p.in_transition());
        p.rebind(&animator)?;
        assert_eq!(p.current_clip(&animator), "a");
        Ok(())
    }
    #[test]
    fn named_ecs_playback_switches_and_carries_time_into_follow_up() -> Result<()> {
        let animator = Animator2D {
            clips: vec![
                clip("Idle", 0.0, Playback2D::Loop, None),
                clip("Attack", 0.5, Playback2D::Once, Some("Idle")),
            ],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "Idle".into(),
            parameters: vec![],
            transitions: vec![],
        };
        let mut world = World::new();
        let player = AnimationPlayer2D::new(&animator)?;
        let entity = world.spawn((Sprite::solid(glam::Vec2::ONE, [1.0; 4]), animator, player));
        assert!(play_clip(&world, entity, "Attack", false)?);
        assert!(!play_clip(&world, entity, "Attack", false)?);
        assert_eq!(world.get::<&Sprite>(entity)?.uv, [0.5; 4]);
        update_animators(&mut world, 0.375);
        let animator = world.get::<&Animator2D>(entity)?;
        let player = world.get::<&AnimationPlayer2D>(entity)?;
        assert_eq!(player.current_clip(&animator), "Idle");
        assert_eq!(world.get::<&Sprite>(entity)?.uv, [0.125; 4]);
        Ok(())
    }

    #[test]
    fn once_holds_last_frame_until_explicit_restart() -> Result<()> {
        let animator = Animator2D {
            clips: vec![clip("Attack", 0.5, Playback2D::Once, None)],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "Attack".into(),
            parameters: vec![],
            transitions: vec![],
        };
        let mut player = AnimationPlayer2D::new(&animator)?;
        assert_eq!(player.advance(&animator, 2.0), [0.625; 4]);
        assert!(player.is_finished());
        assert!(!player.play(&animator, "Attack", false)?);
        assert!(player.play(&animator, "Attack", true)?);
        assert!(!player.is_finished());
        assert_eq!(player.frame(&animator), [0.5; 4]);
        assert!(player.play(&animator, "Missing", false).is_err());
        assert_eq!(player.current_clip(&animator), "Attack");
        Ok(())
    }

    #[test]
    fn chained_once_clips_skip_whole_cycles_in_long_steps() -> Result<()> {
        let animator = Animator2D {
            clips: vec![
                clip("First", 0.0, Playback2D::Once, Some("Second")),
                clip("Second", 0.5, Playback2D::Once, Some("First")),
            ],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "First".into(),
            parameters: vec![],
            transitions: vec![],
        };
        let mut player = AnimationPlayer2D::new(&animator)?;
        assert_eq!(player.advance(&animator, 1000.375), [0.625; 4]);
        assert_eq!(player.current_clip(&animator), "Second");
        assert!(!player.is_finished());
        Ok(())
    }

    #[test]
    fn renaming_and_removing_clips_maintains_start_and_transition_references() -> Result<()> {
        let mut animator = Animator2D {
            clips: vec![
                clip("First", 0.0, Playback2D::Once, Some("Second")),
                clip("Second", 0.5, Playback2D::Loop, None),
            ],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "Second".into(),
            parameters: vec![],
            transitions: vec![],
        };
        assert!(animator.rename_clip(1, "First").is_err());
        animator.rename_clip(1, "Idle")?;
        assert_eq!(animator.start_clip, "Idle");
        assert_eq!(animator.clips[0].on_complete.as_deref(), Some("Idle"));
        animator.remove_clip(1);
        assert_eq!(animator.start_clip, "First");
        assert_eq!(animator.clips[0].on_complete, None);
        animator.validate()
    }
}

mod parameter_tests {
    use crate::animation::*;

    fn controller() -> Animator2D {
        let new_clip = |name: &str, value: f32| AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: name.into(),
            animation: Animation::new(vec![[value; 4]], 0.125).unwrap(),
            playback: Playback2D::Loop,
            on_complete: None,
            events: vec![],
            bones: vec![],
            blend: None,
        };
        let mut attack = new_clip("Attack", 1.0);
        attack.playback = Playback2D::Once;
        attack.on_complete = Some("Idle".into());
        let condition = |parameter: &str, test| AnimatorCondition2D {
            parameter: parameter.into(),
            test,
        };
        Animator2D {
            clips: vec![new_clip("Idle", 0.0), new_clip("Walk", 0.5), attack],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: "Idle".into(),
            parameters: vec![
                AnimatorParameter2D {
                    name: "Moving".into(),
                    kind: AnimatorParameterKind2D::Bool { default: false },
                },
                AnimatorParameter2D {
                    name: "Attack".into(),
                    kind: AnimatorParameterKind2D::Trigger,
                },
            ],
            transitions: vec![
                AnimatorTransition2D {
                    from: "Idle".into(),
                    to: "Attack".into(),
                    conditions: vec![
                        condition("Attack", AnimatorTest2D::Triggered),
                        condition("Moving", AnimatorTest2D::IsTrue),
                    ],
                },
                AnimatorTransition2D {
                    from: "Idle".into(),
                    to: "Walk".into(),
                    conditions: vec![condition("Moving", AnimatorTest2D::IsTrue)],
                },
                AnimatorTransition2D {
                    from: "Walk".into(),
                    to: "Idle".into(),
                    conditions: vec![condition("Moving", AnimatorTest2D::IsFalse)],
                },
            ],
        }
    }

    #[test]
    fn rebind_restores_start_pose_without_advancing_other_controllers() -> Result<()> {
        use crate::components::Transform;
        let mut c = controller();
        c.transitions.clear();
        c.parameters.push(AnimatorParameter2D {
            name: "factor".into(), kind: AnimatorParameterKind2D::Float { default: 0. },
        });
        for (clip, speed) in c.clips.iter_mut().zip([2., -0.5]) {
            clip.sprite_curve_cleared = true;
            clip.properties.push(ClipPropertyCurve2D {
                path: String::new(), property: ClipProperty2D::LocalX,
                curve: AnimationCurve2D::linear([0., 0.], [2., 1.]).unwrap(),
            });
            c.state_speeds.insert(clip.name.clone(), StateSpeed2D {
                speed, parameter: (speed < 0.).then(|| "factor".into()),
            });
        }
        let mut player = AnimationPlayer2D::new(&c)?;
        player.set_float(&c, "factor", 3.)?;
        player.play_named_state(&c, "Walk", Some(0), Some(StateTime2D::Normalized(0.5)))?;
        player.cross_fade_fixed(&c, "Idle", 1., 0.)?;
        let mut world = World::new();
        let other = world.spawn((Transform::default(), c.clone(), player.clone()));
        let actor = world.spawn((Transform::default(), c.clone(), player));
        update_animator(&world, actor, 0.)?;
        update_animator(&world, actor, 0.125)?;
        assert_eq!(world.get::<&Transform>(actor)?.position.x, 0.37109375);
        update_animator(&world, actor, -0.0625)?;
        assert_eq!(world.get::<&Transform>(actor)?.position.x, 0.42871094);
        rebind_animator(&world, actor)?;
        assert_eq!(world.get::<&Transform>(actor)?.position.x, 0.);
        assert!(!world.get::<&AnimationPlayer2D>(actor)?.in_transition());
        assert_eq!(world.get::<&AnimationPlayer2D>(actor)?.parameter_number(&c, "factor"), Some(0.));
        update_animator(&world, actor, 0.125)?;
        assert_eq!(world.get::<&Transform>(actor)?.position.x, 0.125);
        update_animator(&world, actor, -0.0625)?;
        assert_eq!(world.get::<&Transform>(actor)?.position.x, 0.0625);
        update_animator(&world, actor, -0.3)?;
        let phase = world.get::<&AnimationPlayer2D>(actor)?.state_info(&c, 0, false).unwrap().normalized_time;
        assert!((phase + 0.2375).abs() < 0.000001);
        assert_eq!(world.get::<&Transform>(other)?.position.x, 0.);
        assert_eq!(world.get::<&AnimationPlayer2D>(other)?.next_clip(&c).unwrap().2, 0.);
        update_animator(&world, other, 0.125)?;
        assert_eq!(world.get::<&Transform>(other)?.position.x, 0.35546875);
        Ok(())
    }

    #[test]
    fn state_info_matches_unity_at_zero_negative_and_variable_speed() -> Result<()> {
        let mut c = controller();
        c.transitions.clear();
        c.parameters.push(AnimatorParameter2D {
            name: "factor".into(), kind: AnimatorParameterKind2D::Float { default: 1. },
        });
        for (clip, (speed, tag)) in c.clips.iter_mut().zip([(2., "IdleTag"), (-0.5, "JumpTag")]) {
            clip.animation.frame_seconds = 2.;
            clip.playback = Playback2D::Once;
            c.state_tags.insert(clip.name.clone(), tag.into());
            c.state_speeds.insert(clip.name.clone(), StateSpeed2D {
                speed, parameter: Some("factor".into()),
            });
        }
        for row in include_str!("testdata/unity_state_info.tsv").lines().skip(1) {
            let fields: Vec<_> = row.split_whitespace().collect();
            let mut player = AnimationPlayer2D::new(&c)?;
            player.set_float(&c, "factor", fields[1].parse()?)?;
            let which = fields[0];
            let next = which == "next";
            if next {
                player.cross_fade_fixed(&c, "Walk", 2., 1.)?;
            } else if which == "current" {
                player.play_named_state(&c, "Idle", Some(0), Some(StateTime2D::Normalized(0.5)))?;
                player.advance(&c, 0.125);
            } else {
                let name = if which.starts_with("Idle") { "Idle" } else { "Walk" };
                player.play(&c, name, true)?;
                if which.ends_with("after") { player.advance(&c, 2.5); }
            }
            let info = player.state_info(&c, 0, next).unwrap();
            let length = fields[2].parse::<f64>()?;
            assert!(info.length == length || (info.length - length).abs() < 1e-6, "{row}");
            assert_eq!(info.speed, fields[3].parse::<f32>()?);
            assert_eq!(info.speed_multiplier, fields[4].parse::<f32>()?);
            assert_eq!(info.normalized_time, fields[5].parse::<f64>()?, "{row}");
            assert_eq!(info.tag_hash, fields[6].parse::<i32>()?);
        }
        Ok(())
    }

    #[test]
    fn state_rates_follow_unity_when_multiplier_changes_during_a_fade() -> Result<()> {
        let mut c = controller();
        c.transitions.clear();
        c.parameters.push(AnimatorParameter2D {
            name: "factor".into(), kind: AnimatorParameterKind2D::Float { default: 1. },
        });
        use crate::components::Transform;
        let rows: Vec<_> = include_str!("testdata/unity_transition_speeds.tsv").lines().skip(1).collect();
        assert_eq!(rows.len(), 30);
        for group in rows.chunks_exact(5) {
            let fields: Vec<_> = group[0].split_whitespace().collect();
            let fixed = fields[1] == "True";
            for (clip, speed) in c.clips.iter_mut().zip([2., -0.5]) {
                clip.sprite_curve_cleared = true;
                clip.properties = vec![ClipPropertyCurve2D {
                    path: String::new(),
                    property: ClipProperty2D::LocalX,
                    curve: AnimationCurve2D::linear([0., 0.], [2., 1.]).unwrap(),
                }];
                clip.playback = Playback2D::Once;
                let bound = fields[0] == "both" || (fields[0] == "source") == (speed > 0.);
                c.state_speeds.insert(clip.name.clone(), StateSpeed2D {
                    speed, parameter: bound.then(|| "factor".into()),
                });
            }
            let controller: Animator2D = ron::from_str(&ron::to_string(&c)?)?;
            let mut player = AnimationPlayer2D::new(&controller)?;
            let duration = if fixed { StateTime2D::Seconds(1.) } else { StateTime2D::Normalized(1.) };
            player.cross_fade_state(&controller, Animator2D::string_to_hash("Walk"), Some(0),
                duration, StateTime2D::Seconds(1.), 0.)?;
            let mut world = World::new();
            let actor = world.spawn((Transform::default(), controller, player));
            update_animator(&world, actor, 0.)?;
            for row in group {
                let data: Vec<f64> = row.split_whitespace().skip(2).map(|v| v.parse().unwrap()).collect();
                world.get::<&mut AnimationPlayer2D>(actor)?.set_float(&c, "factor", data[0] as f32)?;
                update_animators(&mut world, 0.125);
                let p = world.get::<&AnimationPlayer2D>(actor)?;
                let a = p.state_info(&c, 0, false).unwrap();
                let b = p.state_info(&c, 0, true).unwrap();
                assert_eq!((a.normalized_time, b.normalized_time), (data[1], data[2]), "{row}");
                assert_eq!((a.speed, b.speed), (2., -0.5));
                assert_eq!(b.speed_multiplier, if fields[0] == "source" { 1. } else { data[0] as f32 });
                assert_eq!(p.clip_info(&c, 0, true)[0].weight, data[3] as f32);
                let x = world.get::<&Transform>(actor)?.position.x;
                assert!((x - data[4] as f32).abs() < 0.000001, "{row}: {x}");
                assert_eq!((a.length, b.length), (data[5], data[6]));
            }
        }
        Ok(())
    }

    #[test]
    fn discrete_sprite_transition_retains_the_selected_reference_across_interruptions() -> Result<()> {
        let mut c = controller();
        c.transitions.clear();
        for clip in &mut c.clips {
            clip.animation.frame_seconds = 2.;
        }
        let mut p = AnimationPlayer2D::new(&c)?;
        p.discrete_sprite_transitions = true;
        p.cross_fade_fixed(&c, "Walk", 1., 0.)?;
        p.advance(&c, 0.25);
        p.cross_fade_fixed(&c, "Attack", 1., 0.)?;
        p.advance(&c, 0.25);
        p.cross_fade_fixed(&c, "Walk", 1., 0.)?;
        assert_eq!(p.advance(&c, 0.5), [0.; 4]);
        assert!(p.sprite_blend(&c).is_none());
        assert_eq!(p.advance(&c, 0.1), [0.5; 4]);
        Ok(())
    }

    #[test]
    fn normalized_crossfade_switches_duration_reference_on_interruption() -> Result<()> {
        let mut c = controller();
        c.transitions.clear();
        for (clip, duration) in c.clips.iter_mut().zip([2., 4., 6.]) {
            clip.animation.frame_seconds = duration;
        }
        let mut p = AnimationPlayer2D::new(&c)?;
        p.cross_fade(&c, "Walk", 0.5, 0.)?;
        p.advance(&c, 0.25);
        assert_eq!(p.clip_info(&c, 0, true)[0].weight, 0.25);
        p.cross_fade_state(&c, Animator2D::string_to_hash("Attack"), Some(0),
            StateTime2D::Normalized(0.5), StateTime2D::Normalized(0.), 0.)?;
        p.advance(&c, 1.);
        assert_eq!(p.clip_info(&c, 0, true)[0].weight, 1. / 3.);
        Ok(())
    }

    #[test]
    fn interrupted_fade_keeps_the_sampled_pose_and_freezes_the_original_clock() -> Result<()> {
        use crate::components::Transform;
        let mut c = controller();
        c.transitions.clear();
        for (i, clip) in c.clips.iter_mut().enumerate() {
            let x = i as f32 * 12.;
            clip.animation = Animation::new(vec![[i as f32 * 0.5; 4]], 2.)?;
            clip.properties.push(ClipPropertyCurve2D {
                path: String::new(),
                property: ClipProperty2D::LocalX,
                curve: AnimationCurve2D::linear([0., x], [0., x]).unwrap(),
            });
        }
        let mut player = AnimationPlayer2D::new(&c)?;
        player.cross_fade_fixed(&c, "Walk", 1., 0.)?;
        player.advance(&c, 0.25);
        player.cross_fade_state(&c, Animator2D::string_to_hash("Attack"), Some(0),
            StateTime2D::Seconds(1.), StateTime2D::Seconds(0.), 0.)?;
        let mut world = World::new();
        let entity = world.spawn((Transform::default(), c.clone(), player));
        for (dt, x) in [(0., 3.), (0.25, 8.25), (0.25, 13.5), (0.5, 24.)] {
            update_animators(&mut world, dt);
            assert_eq!(world.get::<&Transform>(entity)?.position.x, x);
            let p = world.get::<&AnimationPlayer2D>(entity)?;
            let info = p.state_info(&c, 0, false).unwrap();
            if x < 24. {
                assert_eq!((info.name, info.normalized_time), ("Idle", 0.125));
                assert!(p.clip_info(&c, 0, false).is_empty());
                let blend = p.sprite_blend(&c).unwrap();
                assert_eq!(blend.third_weight * 12. + blend.weight * 24., x);
            } else {
                assert_eq!(info.name, "Attack");
            }
        }
        Ok(())
    }

    #[test]
    fn state_clock_keeps_running_past_a_non_looping_clips_last_frame() -> Result<()> {
        let mut c = controller();
        c.clips[0].playback = Playback2D::Once;
        let mut p = AnimationPlayer2D::new(&c)?;
        let duration = c.clips[0].duration();
        let final_frame = p.advance(&c, (2.5 * duration) as f32);
        assert_eq!(p.state_info(&c, 0, false).unwrap().normalized_time, 2.5);
        assert_eq!(p.advance(&c, duration as f32), final_frame);
        assert_eq!(p.state_info(&c, 0, false).unwrap().normalized_time, 3.5);
        Ok(())
    }

    #[test]
    fn state_info_remembers_completed_cycles_including_crossfade_source() -> Result<()> {
        let mut c = controller();
        c.state_tags.insert("Idle".into(), "IdleTag".into());
        c.state_tags.insert("Walk".into(), "JumpTag".into());
        let mut p = AnimationPlayer2D::new(&c)?;
        p.play_named_state(&c, "Idle", Some(0), Some(StateTime2D::Normalized(2.5)))?;
        p.advance(&c, 0.125);
        assert_eq!(p.state_info(&c, 0, false).unwrap().normalized_time, 3.5);
        p.cross_fade_state(
            &c,
            Animator2D::string_to_hash("Walk"),
            Some(0),
            StateTime2D::Seconds(2.),
            StateTime2D::Normalized(1.5),
            0.,
        )?;
        p.advance(&c, 0.125);
        assert_eq!(p.state_info(&c, 0, false).unwrap().normalized_time, 4.5);
        assert_eq!(p.state_info(&c, 0, false).unwrap().tag_hash, 1260722068);
        let next = p.state_info(&c, 0, true).unwrap();
        assert_eq!((next.tag, next.tag_hash), ("JumpTag", -387952086));
        assert_eq!(next.normalized_time, 2.5);
        assert_eq!(
            next.full_path_hash,
            Animator2D::string_to_hash("Base Layer.Walk")
        );
        Ok(())
    }

    #[test]
    fn overlay_fade_updates_sprite_weights_without_interrupting_the_base() -> Result<()> {
        let mut c = controller();
        c.layers.push(AnimationLayer2D {
            name: "Upper".into(),
            clip: "Walk".into(),
            weight: 1.,
            state_speeds: Default::default(),
            state_tags: Default::default(),
            extended_bone_mask: Default::default(),
            bone_mask: 1,
            additive: false,
            sprite_frames: true,
            transitions: vec![],
        });
        let mut p = AnimationPlayer2D::new(&c)?;
        p.cross_fade_state(
            &c,
            Animator2D::string_to_hash("Upper.Attack"),
            None,
            StateTime2D::Seconds(1.),
            StateTime2D::Seconds(0.),
            0.25,
        )?;
        assert!(p.layer_in_transition(1) && !p.layer_in_transition(0));
        let source = p.clip_info(&c, 1, false);
        assert_eq!(
            (source[0].clip.name.as_str(), source[0].weight),
            ("Walk", 0.75)
        );
        assert_eq!(p.state_info(&c, 1, true).unwrap().name, "Attack");
        let blend = p.sprite_blend(&c).unwrap();
        assert_eq!(
            (blend.first, blend.second, blend.weight),
            ([0.5; 4], [1.; 4], 0.25)
        );
        p.advance(&c, 0.25);
        assert_eq!(p.sprite_blend(&c).unwrap().weight, 0.5);
        assert_eq!(p.current_clip(&c), "Idle");
        p.advance(&c, 0.5);
        assert!(!p.layer_in_transition(1));
        assert!(p.sprite_blend(&c).is_none());
        Ok(())
    }

    #[test]
    fn full_path_play_uses_the_named_layer_and_seeks_the_current_state() -> Result<()> {
        let mut c = controller();
        c.layers.push(AnimationLayer2D {
            name: "Upper".into(),
            clip: "Idle".into(),
            weight: 0.5,
            state_speeds: Default::default(),
            state_tags: Default::default(),
            extended_bone_mask: Default::default(),
            bone_mask: 1,
            additive: false,
            sprite_frames: false,
            transitions: vec![],
        });
        let mut p = AnimationPlayer2D::new(&c)?;
        let hash = Animator2D::string_to_hash("Upper.Attack");
        assert!(c.has_state(1, hash) && !c.has_state(0, hash));
        p.play_state(&c, hash, None, Some(StateTime2D::Normalized(0.25)))?;
        assert_eq!(p.current_layer_clip(&c, "Upper"), Some("Attack"));
        assert_eq!(p.current_clip(&c), "Idle");
        p.play_named_state(&c, "Base Layer.Walk", None, None)?;
        p.play_state(&c, 0, Some(0), Some(StateTime2D::Seconds(0.05)))?;
        assert_eq!(p.current_clip(&c), "Walk");
        Ok(())
    }

    #[test]
    fn float_damping_matches_editor_samples_for_positive_and_negative_frame_time() -> Result<()> {
        let mut c = controller();
        c.parameters.push(AnimatorParameter2D {
            name: "Speed".into(),
            kind: AnimatorParameterKind2D::Float { default: 2. },
        });
        let mut p = AnimationPlayer2D::new(&c)?;
        for (damp, dt, expected) in [
            (0.25, 0.1, 4.285714),
            (0.25, -0.1, 4.285714),
            (0.01, 0.01, 6.0),
            (1., 0., 2.),
            (0., 0., 10.),
        ] {
            p.set_float(&c, "Speed", 2.)?;
            p.set_float_damped_by_hash(&c, Animator2D::string_to_hash("Speed"), 10., damp, dt)?;
            assert!((p.parameter_number(&c, "Speed").unwrap() - expected).abs() < 2e-6);
        }
        Ok(())
    }

    #[test]
    fn hashed_parameters_feed_the_same_transition_conditions_as_names() -> Result<()> {
        let c = controller();
        let mut p = AnimationPlayer2D::new(&c)?;
        let moving = Animator2D::string_to_hash("Moving");
        p.set_parameter_by_hash(&c, moving, AnimatorValue2D::Bool(true))?;
        assert_eq!(p.parameter_value(&c, "Moving"), Some(true));
        assert_eq!(
            p.parameter_by_hash(&c, moving),
            Some(AnimatorValue2D::Bool(true))
        );
        assert!(p
            .set_parameter_by_hash(&c, moving, AnimatorValue2D::Integer(2))
            .is_err());
        p.advance(&c, 0.01);
        assert_eq!(p.current_clip(&c), "Walk");
        Ok(())
    }

    #[test]
    fn layers_choose_independent_destinations_from_one_trigger() -> Result<()> {
        let mut controller = controller();
        let mut rule = controller.transitions[0].clone();
        rule.conditions.truncate(1);
        rule.to = "Walk".into();
        controller.layers.push(AnimationLayer2D {
            name: "Face".into(),
            clip: "Idle".into(),
            transitions: vec![rule],
            sprite_frames: true,
            additive: false,
            state_speeds: Default::default(),
            state_tags: Default::default(),
            extended_bone_mask: Default::default(),
            bone_mask: 0,
            weight: 1.0,
        });
        let mut player = AnimationPlayer2D::new(&controller)?;
        player.set_bool(&controller, "Moving", true)?;
        player.set_trigger(&controller, "Attack", true)?;
        player.advance(&controller, 0.01);
        assert_eq!(player.current_clip(&controller), "Attack");
        assert_eq!(player.current_layer_clip(&controller, "Face"), Some("Walk"));
        assert_eq!(player.parameter_value(&controller, "Attack"), Some(false));
        controller.rename_parameter(1, "Fire")?;
        controller.rename_clip(1, "Run")?;
        let loaded: Animator2D = ron::from_str(&ron::to_string(&controller)?)?;
        assert_eq!(loaded.layers[0].transitions[0].to, "Run");
        assert_eq!(
            loaded.layers[0].transitions[0].conditions[0].parameter,
            "Fire"
        );
        controller.layers[0].transitions[0].to = "Missing".into();
        assert!(controller.validate().is_err());
        controller.remove_parameter(1);
        assert!(controller.layers[0].transitions.is_empty());
        controller.validate()
    }

    #[test]
    fn triggers_wait_for_all_conditions_and_are_consumed_only_by_the_winning_rule() -> Result<()> {
        let animator = controller();
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.set_trigger(&animator, "Attack", true)?;
        assert_eq!(player.advance(&animator, 0.0625), [0.0; 4]);
        assert_eq!(player.parameter_value(&animator, "Attack"), Some(true));
        player.set_bool(&animator, "Moving", true)?;
        assert_eq!(player.advance(&animator, 0.0625), [1.0; 4]);
        assert_eq!(player.parameter_value(&animator, "Attack"), Some(false));
        assert_eq!(player.advance(&animator, 0.0625), [0.0; 4]);
        assert_eq!(player.advance(&animator, 0.0625), [0.5; 4]);
        player.set_bool(&animator, "Moving", false)?;
        assert_eq!(player.advance(&animator, 0.0625), [0.0; 4]);
        Ok(())
    }

    #[test]
    fn editing_rules_updates_links_and_loads_old_controllers() -> Result<()> {
        let mut animator = controller();
        animator.rename_clip(0, "Rest")?;
        animator.rename_parameter(1, "Swing")?;
        assert_eq!(animator.start_clip, "Rest");
        assert_eq!(animator.transitions[0].from, "Rest");
        assert_eq!(animator.transitions[2].to, "Rest");
        assert_eq!(animator.transitions[0].conditions[0].parameter, "Swing");
        animator.remove_parameter(1);
        assert_eq!(animator.transitions.len(), 2);
        animator.remove_clip(1);
        assert!(animator.transitions.is_empty());
        animator.validate()?;
        let old = r#"(clips: [(name: "Idle", animation: (frames: [(0.0, 0.0, 1.0, 1.0)], frame_seconds: 0.125))], start_clip: "Idle")"#;
        let loaded: Animator2D = ron::from_str(old)?;
        assert!(loaded.parameters.is_empty() && loaded.transitions.is_empty());
        loaded.validate()
    }

    #[test]
    fn runtime_api_checks_types_and_updates_the_ecs_sprite() -> Result<()> {
        let animator = controller();
        let player = AnimationPlayer2D::new(&animator)?;
        let mut world = World::new();
        let entity = world.spawn((Sprite::solid(glam::Vec2::ONE, [1.0; 4]), animator, player));
        assert!(set_animator_bool(&world, entity, "Attack", true).is_err());
        assert!(fire_animator_trigger(&world, entity, "Moving").is_err());
        set_animator_bool(&world, entity, "Moving", true)?;
        fire_animator_trigger(&world, entity, "Attack")?;
        update_animators(&mut world, 0.0625);
        assert_eq!(world.get::<&Sprite>(entity)?.uv, [1.0; 4]);
        Ok(())
    }
}

mod frame_event_tests {
    use crate::animation::*;

    fn event(frame: usize, name: &str) -> AnimationEvent2D {
        AnimationEvent2D {
            seconds: None,
            parameters: Default::default(),
            frame,
            name: name.into(),
            payload: String::new(),
        }
    }

    fn names(player: &mut AnimationPlayer2D) -> Vec<String> {
        player.drain_events().map(|item| item.event.name).collect()
    }

    fn single_clip(frame_count: usize) -> Animator2D {
        Animator2D::from_clip(Animation::new(vec![[0.0; 4]; frame_count], 0.125).unwrap())
    }

    #[test]
    fn reversed_state_samples_events_in_pose_order_and_can_retrace_them() -> Result<()> {
        let mut animator = single_clip(4);
        animator.clips[0].events = vec![event(1, "Early"), event(3, "Late")];
        animator.parameters.push(AnimatorParameter2D {
            name: "rate".into(),
            kind: AnimatorParameterKind2D::Float { default: 1. },
        });
        animator.state_speeds.insert("Default".into(), StateSpeed2D {
            speed: -1., parameter: Some("rate".into()),
        });
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.advance(&animator, 0.4375);
        assert_eq!(names(&mut player), ["Late", "Early"]);
        player.set_float(&animator, "rate", -1.)?;
        player.advance(&animator, 0.375);
        assert_eq!(names(&mut player), ["Early", "Late"]);
        Ok(())
    }

    #[test]
    fn frame_events_keep_order_across_frame_boundaries_and_loop_restart() -> Result<()> {
        let mut animator = single_clip(4);
        animator.clips[0].events = vec![
            event(2, "Hit"),
            event(0, "Start"),
            event(2, "Sound"),
            event(3, "End"),
        ];
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.advance(&animator, 0.0);
        assert!(names(&mut player).is_empty());
        player.advance(&animator, 0.125);
        assert_eq!(names(&mut player), ["Start"]);
        player.advance(&animator, 0.125);
        assert_eq!(names(&mut player), ["Hit", "Sound"]);
        player.advance(&animator, 0.375);
        assert_eq!(names(&mut player), ["End", "Start"]);
        Ok(())
    }

    #[test]
    fn finishing_a_clip_delivers_last_event_then_destination_entry() -> Result<()> {
        let mut animator = single_clip(2);
        animator.clips[0].playback = Playback2D::Once;
        animator.clips[0].events = vec![event(0, "Wind-up"), event(1, "Hit")];
        animator.clips[0].on_complete = Some("Idle".into());
        let mut idle = single_clip(1).clips.remove(0);
        idle.name = "Idle".into();
        idle.events = vec![event(0, "Rest")];
        animator.clips.push(idle);
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.advance(&animator, 0.25);
        assert_eq!(names(&mut player), ["Wind-up", "Hit", "Rest"]);
        assert_eq!(player.current_clip(&animator), "Idle");
        Ok(())
    }

    #[test]
    fn huge_steps_keep_event_generation_bounded_for_chained_clips() -> Result<()> {
        let mut animator = single_clip(1);
        animator.clips[0].playback = Playback2D::Once;
        animator.clips[0].events = vec![event(0, "First")];
        animator.clips[0].on_complete = Some("Second".into());
        let mut next = animator.clips[0].clone();
        next.name = "Second".into();
        next.events = vec![event(0, "Second")];
        next.on_complete = Some("Default".into());
        animator.clips.push(next);
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.advance(&animator, 100_000.0);
        assert_eq!(player.current_clip(&animator), "Default");
        let queued = names(&mut player);
        assert_eq!(queued.len(), EVENT_CAPACITY);
        assert_eq!(&queued[..4], &["First", "Second", "First", "Second"]);
        Ok(())
    }

    #[test]
    fn observer_sees_new_events_without_draining_gameplay_queue() -> Result<()> {
        let mut animator = single_clip(2);
        animator.clips[0].events = vec![AnimationEvent2D {
            seconds: None,
            parameters: Default::default(),
            frame: 0,
            name: "Step".into(),
            payload: "left".into(),
        }];
        let player = AnimationPlayer2D::new(&animator)?;
        let mut world = World::new();
        let entity = world.spawn((
            Sprite::solid(glam::Vec2::ONE, [1.0; 4]),
            "Fox".to_owned(),
            animator,
            player,
        ));
        let mut observed = Vec::new();
        update_animators_with_events(&mut world, 0.0625, |actor, name, event| {
            assert_eq!(actor, entity);
            assert_eq!(name, Some("Fox"));
            observed.push(event.clone());
        });
        update_animators_with_events(&mut world, 0.0625, |_, _, _| {
            panic!("Repeated an old event")
        });
        let queued = world
            .get::<&mut AnimationPlayer2D>(entity)?
            .drain_events()
            .collect::<Vec<_>>();
        assert_eq!(queued, observed);
        assert_eq!(queued[0].event.payload, "left");
        Ok(())
    }

    #[test]
    fn markers_follow_reordered_frames_and_disappear_with_removed_frames() -> Result<()> {
        let mut animator = single_clip(3);
        let clip = &mut animator.clips[0];
        clip.events = vec![event(0, "Intro"), event(1, "Hit"), event(2, "Finish")];
        clip.swap_frames(0, 2);
        clip.remove_frame(1);
        let events = &clip.events;
        assert_eq!(events, &[event(1, "Intro"), event(0, "Finish")]);
        let encoded = ron::to_string(&animator)?;
        let loaded: Animator2D = ron::from_str(&encoded)?;
        assert_eq!(loaded, animator);
        loaded.validate()
    }
}

#[test]
fn cartesian_triangle_blends_frames_and_clamps_outside() -> anyhow::Result<()> {
    use crate::animation::*;
    let mut controller =
        Animator2D::from_clip(crate::components::Animation::new(vec![[0.0; 4]], 1.0)?);
    for name in ["East", "North"] {
        let mut clip = controller.clips[0].clone();
        clip.name = name.into();
        clip.animation.frames[0] = [if name == "East" { 0.25 } else { 0.75 }; 4];
        controller.clips.push(clip);
    }
    for name in ["X", "Y"] {
        controller.parameters.push(AnimatorParameter2D {
            name: name.into(),
            kind: AnimatorParameterKind2D::Float { default: 0.25 },
        });
    }
    controller.clips[0].blend = Some(BlendTree2D {
        points: [
            ("Default", 0.0, 0.0),
            ("East", 1.0, 0.0),
            ("North", 0.0, 1.0),
        ]
        .map(|(name, value, y)| BlendPoint2D {
            clip: name.into(),
            value,
            y,
        })
        .to_vec(),
        parameter: "X".into(),
        plane: Some(BlendPlane2D {
            parameter_y: "Y".into(),
            triangles: vec![[0, 1, 2]],
        }),
    });
    let mut player = AnimationPlayer2D::new(&controller)?;
    let blend = player.sprite_blend(&controller).unwrap();
    assert_eq!((blend.weight, blend.third_weight), (0.25, 0.25));
    assert_eq!((blend.second, blend.third), ([0.25; 4], [0.75; 4]));
    player.set_float(&controller, "X", 3.0)?;
    assert_eq!(player.sprite_blend(&controller).unwrap().weight, 1.0);
    Ok(())
}

#[test]
fn sprite_layer_switches_without_resetting_base_playback() -> anyhow::Result<()> {
    use crate::animation::*;
    let mut animator = Animator2D::from_clip(crate::components::Animation::new(
        vec![[0.0; 4], [0.25; 4]],
        1.0,
    )?);
    let mut extra = animator.clips[0].clone();
    extra.name = "Overlay".into();
    extra.animation.frames = vec![[0.5; 4]];
    animator.clips.push(extra);
    animator.layers.push(AnimationLayer2D {
        transitions: vec![],
        sprite_frames: true,
        name: "Face".into(),
        clip: "Overlay".into(),
        additive: false,
        state_speeds: Default::default(),
        state_tags: Default::default(),
        extended_bone_mask: Default::default(),
        bone_mask: 0,
        weight: 1.0,
    });
    let mut player = AnimationPlayer2D::new(&animator)?;
    assert_eq!(player.advance(&animator, 1.1), [0.5; 4]);
    player.set_layer_weight(&animator, "Face", 0.2)?;
    assert_eq!(player.frame(&animator), [0.25; 4]);
    assert!(player.play_layer(&animator, "Face", "Default", false)?);
    player.set_layer_weight(&animator, "Face", 1.0)?;
    assert_eq!(player.frame(&animator), [0.0; 4]);
    assert!(!player.play_layer(&animator, "Face", "Default", false)?);
    Ok(())
}
