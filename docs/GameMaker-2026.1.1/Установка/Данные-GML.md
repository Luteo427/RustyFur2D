# Переменные, константы и структуры

[На главную](../README.md)

Доступ Get и Set показывает возможность чтения и записи по спецификации. Instance обозначает принадлежность переменной экземпляру. У каталогов констант приведены тип и класс. Числовые значения перечислений приведены там, где их задаёт runtime.

## Переменные

| Name | Type | Deprecated | Get | Set | Instance | Locale | FeatureFlag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| font_texture_page_size | Real | false | true | true | false | — | — |
| instance_count | Real | false | true | false | false | — | — |
| instance_id | Array[Id.Instance] | false | true | false | false | — | — |
| alarm | Array[Real] | false | true | true | true | — | — |
| depth | Real | false | true | true | true | — | — |
| direction | Real | false | true | true | true | — | — |
| friction | Real | false | true | true | true | — | — |
| gravity | Real | false | true | true | true | — | — |
| gravity_direction | Real | false | true | true | true | — | — |
| hspeed | Real | false | true | true | true | — | — |
| id | Id.Instance | false | true | false | true | — | — |
| layer | Id.Layer | false | true | true | true | — | — |
| on_ui_layer | Bool | false | true | false | true | — | — |
| persistent | Bool | false | true | true | true | — | — |
| solid | Bool | false | true | true | true | — | — |
| speed | Real | false | true | true | true | — | — |
| visible | Bool | false | true | true | false | — | — |
| vspeed | Real | false | true | true | true | — | — |
| x | Real | false | true | true | true | — | — |
| xprevious | Real | false | true | true | true | — | — |
| xstart | Real | false | true | true | true | — | — |
| y | Real | false | true | true | true | — | — |
| yprevious | Real | false | true | true | true | — | — |
| ystart | Real | false | true | true | true | — | — |
| object_index | Asset.GMObject | false | true | false | true | — | — |
| event_number | Constant.EventNumber | false | true | false | true | — | — |
| event_object | Asset.GMObject | false | true | false | true | — | — |
| event_type | Constant.EventType | false | true | false | true | — | — |
| path_endaction | Constant.PathAction | false | true | true | true | — | — |
| path_index | Asset.GMPath | false | true | false | false | — | — |
| path_orientation | Real | false | true | true | true | — | — |
| path_position | Real | false | true | true | true | — | — |
| path_positionprevious | Real | false | true | true | true | — | — |
| path_scale | Real | false | true | true | true | — | — |
| path_speed | Real | false | true | true | true | — | — |
| room | Asset.GMRoom | false | true | true | false | — | — |
| room_first | Asset.GMRoom | false | true | false | false | — | — |
| room_height | Real | false | true | true | false | — | — |
| room_last | Asset.GMRoom | false | true | false | false | — | — |
| room_persistent | Bool | false | true | true | false | — | — |
| room_width | Real | false | true | true | false | — | — |
| in_sequence | Bool | false | true | true | true | — | — |
| sequence_instance | Struct.SequenceInstance | false | true | false | true | — | — |
| drawn_by_sequence | Bool | false | true | true | true | — | — |
| bbox_bottom | Real | false | true | false | true | — | — |
| bbox_left | Real | false | true | false | true | — | — |
| bbox_right | Real | false | true | false | true | — | — |
| bbox_top | Real | false | true | false | true | — | — |
| collision_space | colspace | false | true | false | true | — | — |
| image_alpha | Real | false | true | true | true | — | — |
| image_angle | Real | false | true | true | true | — | — |
| image_blend | Constant.Color | false | true | true | true | — | — |
| image_index | Real | false | true | true | true | — | — |
| image_number | Real | false | true | false | true | — | — |
| image_speed | Real | false | true | true | true | — | — |
| image_xscale | Real | false | true | true | true | — | — |
| image_yscale | Real | false | true | true | true | — | — |
| mask_index | Asset.GMSprite | false | true | true | true | — | — |
| sprite_height | Real | false | true | false | true | — | — |
| sprite_index | Asset.GMSprite | false | true | true | true | — | — |
| sprite_width | Real | false | true | false | true | — | — |
| sprite_xoffset | Real | false | true | false | true | — | — |
| sprite_yoffset | Real | false | true | false | true | — | — |
| timeline_index | Asset.GMTimeline | false | true | true | true | — | — |
| timeline_loop | Bool | false | true | true | true | — | — |
| timeline_position | Real | false | true | true | true | — | — |
| timeline_running | Bool | false | true | true | true | — | — |
| timeline_speed | Real | false | true | true | true | — | — |
| view_camera | Array[Id.Camera] | false | true | true | false | — | — |
| view_current | Real | false | true | false | false | — | — |
| view_enabled | Bool | false | true | true | false | — | — |
| view_hport | Array[Real] | false | true | true | false | — | — |
| view_surface_id | Array[Id.Surface] | false | true | true | false | — | — |
| view_visible | Array[Bool] | false | true | true | false | — | — |
| view_wport | Array[Real] | false | true | true | false | — | — |
| view_xport | Array[Real] | false | true | true | false | — | — |
| view_yport | Array[Real] | false | true | true | false | — | — |
| view_angle | Array[Real] | true | false | false | false | — | — |
| view_xview | Array[Real] | true | false | false | false | — | — |
| view_yview | Array[Real] | true | false | false | false | — | — |
| view_wview | Array[Real] | true | false | false | false | — | — |
| view_hview | Array[Real] | true | false | false | false | — | — |
| view_hborder | Array[Real] | true | false | false | false | — | — |
| view_vborder | Array[Real] | true | false | false | false | — | — |
| view_hspeed | Array[Real] | true | false | false | false | — | — |
| view_vspeed | Array[Real] | true | false | false | false | — | — |
| view_object | Array[Real] | true | false | false | false | — | — |
| debug_mode | Bool | false | true | false | false | — | — |
| fps | Real | false | true | false | false | — | — |
| fps_real | Real | false | true | false | false | — | — |
| application_surface | Id.Surface | false | true | false | false | — | — |
| program_directory | String | false | true | false | false | — | — |
| temp_directory | String | false | true | false | false | — | — |
| cache_directory | String | false | true | false | false | — | — |
| working_directory | String | false | true | false | false | — | — |
| event_data | Id.DsMap | false | true | false | false | — | — |
| keyboard_key | Constant.VirtualKey | false | true | true | false | — | — |
| keyboard_lastchar | String | false | true | true | false | — | — |
| keyboard_lastkey | Constant.VirtualKey | false | true | true | false | — | — |
| keyboard_string | String | false | true | true | false | — | — |
| mouse_button | Constant.MouseButton | false | true | true | false | — | — |
| mouse_lastbutton | Constant.MouseButton | false | true | true | false | — | — |
| mouse_x | Real | false | true | false | false | — | — |
| mouse_y | Real | false | true | false | false | — | — |
| cursor_sprite | Asset.GMSprite | false | true | true | false | — | — |
| game_display_name | String | false | true | false | false | — | — |
| game_id | Real | true | true | false | false | — | — |
| game_project_name | String | false | true | false | false | — | — |
| game_save_id | String | false | true | false | false | — | — |
| current_day | Real | false | true | false | false | — | — |
| current_hour | Real | false | true | false | false | — | — |
| current_minute | Real | false | true | false | false | — | — |
| current_month | Real | false | true | false | false | — | — |
| current_second | Real | false | true | false | false | — | — |
| current_time | Real | false | true | false | false | — | — |
| current_weekday | Real | false | true | false | false | — | — |
| current_year | Real | false | true | false | false | — | — |
| delta_time | Real | false | true | false | false | — | — |
| os_browser | Constant.BrowserType | false | true | false | false | — | — |
| os_device | Constant.DeviceType | true | true | false | false | — | — |
| os_type | Constant.OperatingSystem | false | true | false | false | — | — |
| os_version | Real | false | true | false | false | — | — |
| phy_active | Bool | false | true | true | true | — | — |
| phy_angular_damping | Real | false | true | true | true | — | — |
| phy_angular_velocity | Real | false | true | true | true | — | — |
| phy_bullet | Bool | false | true | true | true | — | — |
| phy_collision_points | Real | false | true | false | true | — | — |
| phy_collision_x | Array[Real] | false | true | false | true | — | — |
| phy_collision_y | Array[Real] | false | true | false | true | — | — |
| phy_col_normal_x | Real | false | true | false | true | — | — |
| phy_col_normal_y | Real | false | true | false | true | — | — |
| phy_com_x | Real | false | true | false | true | — | — |
| phy_com_y | Real | false | true | false | true | — | — |
| phy_dynamic | Bool | false | true | false | true | — | — |
| phy_fixed_rotation | Bool | false | true | true | true | — | — |
| phy_inertia | Real | false | true | false | true | — | — |
| phy_kinematic | Bool | false | true | false | true | — | — |
| phy_linear_damping | Real | false | true | true | true | — | — |
| phy_linear_velocity_x | Real | false | true | true | true | — | — |
| phy_linear_velocity_y | Real | false | true | true | true | — | — |
| phy_mass | Real | false | true | false | true | — | — |
| phy_position_x | Real | false | true | true | true | — | — |
| phy_position_xprevious | Real | false | true | false | true | — | — |
| phy_position_y | Real | false | true | true | true | — | — |
| phy_position_yprevious | Real | false | true | false | true | — | — |
| phy_rotation | Real | false | true | true | true | — | — |
| phy_sleeping | Bool | false | true | false | true | — | — |
| phy_speed | Real | false | true | false | true | — | — |
| phy_speed_x | Real | false | true | true | true | — | — |
| phy_speed_y | Real | false | true | true | true | — | — |
| browser_height | Real | false | true | false | false | — | — |
| browser_width | Real | false | true | false | false | — | — |
| webgl_enabled | Bool | false | true | false | false | — | — |
| argument_relative | Real | true | true | false | false | — | — |
| argument | ArgumentIdentity | false | true | true | false | — | — |
| argument0 | ArgumentIdentity | false | true | true | false | — | — |
| argument1 | ArgumentIdentity | false | true | true | false | — | — |
| argument2 | ArgumentIdentity | false | true | true | false | — | — |
| argument3 | ArgumentIdentity | false | true | true | false | — | — |
| argument4 | ArgumentIdentity | false | true | true | false | — | — |
| argument5 | ArgumentIdentity | false | true | true | false | — | — |
| argument6 | ArgumentIdentity | false | true | true | false | — | — |
| argument7 | ArgumentIdentity | false | true | true | false | — | — |
| argument8 | ArgumentIdentity | false | true | true | false | — | — |
| argument9 | ArgumentIdentity | false | true | true | false | — | — |
| argument10 | ArgumentIdentity | false | true | true | false | — | — |
| argument11 | ArgumentIdentity | false | true | true | false | — | — |
| argument12 | ArgumentIdentity | false | true | true | false | — | — |
| argument13 | ArgumentIdentity | false | true | true | false | — | — |
| argument14 | ArgumentIdentity | false | true | true | false | — | — |
| argument15 | ArgumentIdentity | false | true | true | false | — | — |
| argument_count | Real | false | true | false | false | — | — |
| in_collision_tree | Bool | false | true | false | true | — | — |
| room_speed | Real | true | true | true | false | — | — |
| room_caption | String | true | true | true | false | — | — |
| score | Real | true | true | true | false | — | — |
| lives | Real | true | true | true | false | — | — |
| health | Real | true | true | true | false | — | — |
| show_score | Bool | true | true | true | false | — | — |
| show_lives | Bool | true | true | true | false | — | — |
| show_health | Bool | true | true | true | false | — | — |
| caption_score | String | true | true | true | false | — | — |
| caption_lives | String | true | true | true | false | — | — |
| caption_health | String | true | true | true | false | — | — |
| event_action | Real | true | true | false | false | — | — |
| gamemaker_pro | Bool | true | true | false | false | — | — |
| gamemaker_registered | Bool | true | true | false | false | — | — |
| error_occurred | Bool | true | true | true | false | — | — |
| error_last | Bool | true | true | true | false | — | — |
| background_colour | Constant.Color | true | true | true | false | GB | — |
| background_showcolour | Real | true | true | true | false | GB | — |
| background_color | Constant.Color | true | true | true | false | US | — |
| background_showcolor | Bool | true | true | true | false | US | — |
| display_aa | Real | false | true | false | false | — | — |
| async_load | Id.DsMap | false | true | false | false | — | — |
| iap_data | Undefined | true | true | false | false | — | — |
| rollback_current_frame | Real | false | true | false | false | — | rollback |
| rollback_confirmed_frame | Real | false | true | false | false | — | rollback |
| rollback_event_id | Real | false | true | false | false | — | rollback |
| rollback_event_param | Asset.GMObject | false | true | false | false | — | rollback |
| rollback_game_running | Bool | false | true | false | false | — | rollback |
| rollback_api_server | String | false | true | false | false | — | rollback |
| player_id | Real | false | true | false | true | — | rollback |
| player_local | Bool | false | true | false | true | — | rollback |
| player_avatar_url | String | false | true | false | true | — | rollback |
| player_avatar_sprite | Asset.GMSprite | false | true | false | true | — | rollback |
| player_type | String | false | true | false | true | — | rollback |
| player_user_id | String | false | true | false | true | — | rollback |
| wallpaper_config | Asset.GMObject | false | true | false | false | — | rollback |

## Константы

| Name | Type | Class | Deprecated | Locale | FeatureFlag |
| --- | --- | --- | --- | --- | --- |
| $$implicit_argument$$ | Undefined | — | — | — | — |
| asset_object | Real | AssetType | false | — | — |
| asset_sprite | Real | AssetType | false | — | — |
| asset_sound | Real | AssetType | false | — | — |
| asset_room | Real | AssetType | false | — | — |
| asset_tiles | Real | AssetType | false | — | — |
| asset_path | Real | AssetType | false | — | — |
| asset_script | Real | AssetType | false | — | — |
| asset_font | Real | AssetType | false | — | — |
| asset_timeline | Real | AssetType | false | — | — |
| asset_shader | Real | AssetType | false | — | — |
| asset_animationcurve | Real | AssetType | false | — | — |
| asset_particlesystem | Real | AssetType | false | — | — |
| asset_sequence | Real | AssetType | false | — | — |
| asset_unknown | Real | AssetType | false | — | — |
| layer_type_unknown | Real | LayerType | false | — | — |
| layer_type_room | Real | LayerType | false | — | — |
| layer_type_ui_viewports | Real | LayerType | false | — | — |
| layer_type_ui_display | Real | LayerType | false | — | — |
| audio_falloff_exponent_distance | Real | AudioFalloff | false | — | — |
| audio_falloff_exponent_distance_clamped | Real | AudioFalloff | false | — | — |
| audio_falloff_exponent_distance_scaled | Real | AudioFalloff | false | — | — |
| audio_falloff_inverse_distance | Real | AudioFalloff | false | — | — |
| audio_falloff_inverse_distance_clamped | Real | AudioFalloff | false | — | — |
| audio_falloff_inverse_distance_scaled | Real | AudioFalloff | false | — | — |
| audio_falloff_linear_distance | Real | AudioFalloff | false | — | — |
| audio_falloff_linear_distance_clamped | Real | AudioFalloff | false | — | — |
| audio_falloff_none | Real | AudioFalloff | false | — | — |
| audio_mono | Real | AudioChannelType | false | — | — |
| audio_stereo | Real | AudioChannelType | false | — | — |
| audio_3d | Real | AudioChannelType | false | — | — |
| ev_create | Real | EventType | false | — | — |
| ev_destroy | Real | EventType | false | — | — |
| ev_cleanup | Real | EventType | false | — | — |
| ev_step | Real | EventType | false | — | — |
| ev_step_normal | Real | EventNumber | false | — | — |
| ev_step_begin | Real | EventNumber | false | — | — |
| ev_step_end | Real | EventNumber | false | — | — |
| ev_alarm | Real | EventType | false | — | — |
| ev_keyboard | Real | EventType | false | — | — |
| ev_mouse | Real | EventType | false | — | — |
| ev_left_button | Real | EventNumber | false | — | — |
| ev_right_button | Real | EventNumber | false | — | — |
| ev_middle_button | Real | EventNumber | false | — | — |
| ev_no_button | Real | EventNumber | false | — | — |
| ev_left_press | Real | EventNumber | false | — | — |
| ev_right_press | Real | EventNumber | false | — | — |
| ev_middle_press | Real | EventNumber | false | — | — |
| ev_left_release | Real | EventNumber | false | — | — |
| ev_right_release | Real | EventNumber | false | — | — |
| ev_middle_release | Real | EventNumber | false | — | — |
| ev_mouse_enter | Real | EventNumber | false | — | — |
| ev_mouse_leave | Real | EventNumber | false | — | — |
| ev_mouse_wheel_up | Real | EventNumber | false | — | — |
| ev_mouse_wheel_down | Real | EventNumber | false | — | — |
| ev_global_left_button | Real | EventNumber | false | — | — |
| ev_global_right_button | Real | EventNumber | false | — | — |
| ev_global_middle_button | Real | EventNumber | false | — | — |
| ev_global_left_press | Real | EventNumber | false | — | — |
| ev_global_right_press | Real | EventNumber | false | — | — |
| ev_global_middle_press | Real | EventNumber | false | — | — |
| ev_global_left_release | Real | EventNumber | false | — | — |
| ev_global_right_release | Real | EventNumber | false | — | — |
| ev_global_middle_release | Real | EventNumber | false | — | — |
| ev_gesture | Real | EventType | false | — | — |
| ev_gesture_tap | Real | EventNumber | false | — | — |
| ev_gesture_double_tap | Real | EventNumber | false | — | — |
| ev_gesture_drag_start | Real | EventNumber | false | — | — |
| ev_gesture_dragging | Real | EventNumber | false | — | — |
| ev_gesture_drag_end | Real | EventNumber | false | — | — |
| ev_gesture_flick | Real | EventNumber | false | — | — |
| ev_gesture_pinch_start | Real | EventNumber | false | — | — |
| ev_gesture_pinch_in | Real | EventNumber | false | — | — |
| ev_gesture_pinch_out | Real | EventNumber | false | — | — |
| ev_gesture_pinch_end | Real | EventNumber | false | — | — |
| ev_gesture_rotate_start | Real | EventNumber | false | — | — |
| ev_gesture_rotating | Real | EventNumber | false | — | — |
| ev_gesture_rotate_end | Real | EventNumber | false | — | — |
| ev_global_gesture_tap | Real | EventNumber | false | — | — |
| ev_global_gesture_double_tap | Real | EventNumber | false | — | — |
| ev_global_gesture_drag_start | Real | EventNumber | false | — | — |
| ev_global_gesture_dragging | Real | EventNumber | false | — | — |
| ev_global_gesture_drag_end | Real | EventNumber | false | — | — |
| ev_global_gesture_flick | Real | EventNumber | false | — | — |
| ev_global_gesture_pinch_start | Real | EventNumber | false | — | — |
| ev_global_gesture_pinch_in | Real | EventNumber | false | — | — |
| ev_global_gesture_pinch_out | Real | EventNumber | false | — | — |
| ev_global_gesture_pinch_end | Real | EventNumber | false | — | — |
| ev_global_gesture_rotate_start | Real | EventNumber | false | — | — |
| ev_global_gesture_rotating | Real | EventNumber | false | — | — |
| ev_global_gesture_rotate_end | Real | EventNumber | false | — | — |
| ev_collision | Real | EventType | false | — | — |
| ev_other | Real | EventType | false | — | — |
| ev_outside | Real | EventNumber | false | — | — |
| ev_boundary | Real | EventNumber | false | — | — |
| ev_outside_view0 | Real | EventNumber | false | — | — |
| ev_boundary_view0 | Real | EventNumber | false | — | — |
| ev_game_start | Real | EventNumber | false | — | — |
| ev_game_end | Real | EventNumber | false | — | — |
| ev_room_start | Real | EventNumber | false | — | — |
| ev_room_end | Real | EventNumber | false | — | — |
| ev_animation_end | Real | EventNumber | false | — | — |
| ev_animation_update | Real | EventNumber | false | — | — |
| ev_animation_event | Real | EventNumber | false | — | — |
| ev_end_of_path | Real | EventNumber | false | — | — |
| ev_user0 | Real | EventNumber | false | — | — |
| ev_broadcast_message | Real | EventNumber | false | — | — |
| ev_draw | Real | EventType | false | — | — |
| ev_draw_begin | Real | EventNumber | false | — | — |
| ev_draw_end | Real | EventNumber | false | — | — |
| ev_draw_pre | Real | EventNumber | false | — | — |
| ev_draw_normal | Real | EventNumber | false | — | — |
| ev_draw_post | Real | EventNumber | false | — | — |
| ev_gui | Real | EventNumber | false | — | — |
| ev_gui_begin | Real | EventNumber | false | — | — |
| ev_gui_end | Real | EventNumber | false | — | — |
| ev_async_web_image_load | Real | AsyncEventType | false | — | — |
| ev_async_web_iap | Real | AsyncEventType | false | — | — |
| ev_async_web_cloud | Real | AsyncEventType | false | — | — |
| ev_async_web_networking | Real | AsyncEventType | false | — | — |
| ev_async_web_steam | Real | AsyncEventType | false | — | — |
| ev_async_social | Real | AsyncEventType | false | — | — |
| ev_async_push_notification | Real | AsyncEventType | false | — | — |
| ev_async_save_load | Real | AsyncEventType | false | — | — |
| ev_async_audio_recording | Real | AsyncEventType | false | — | — |
| ev_async_audio_playback | Real | AsyncEventType | false | — | — |
| ev_async_audio_playback_ended | Real | AsyncEventType | false | — | — |
| ev_async_system_event | Real | AsyncEventType | false | — | — |
| ev_async_dialog | Real | AsyncEventType | false | — | — |
| ev_async_web | Real | AsyncEventType | false | — | — |
| path_action_stop | Real | PathAction | false | — | — |
| path_action_restart | Real | PathAction | false | — | — |
| path_action_continue | Real | PathAction | false | — | — |
| path_action_reverse | Real | PathAction | false | — | — |
| layerelementtype_background | Real | LayerElementType | false | — | — |
| layerelementtype_instance | Real | LayerElementType | false | — | — |
| layerelementtype_sprite | Real | LayerElementType | false | — | — |
| layerelementtype_tilemap | Real | LayerElementType | false | — | — |
| layerelementtype_particlesystem | Real | LayerElementType | false | — | — |
| layerelementtype_tile | Real | LayerElementType | false | — | — |
| layerelementtype_sequence | Real | LayerElementType | false | — | — |
| layerelementtype_text | Real | LayerElementType | false | — | — |
| tile_rotate | Real | TileMask | false | — | — |
| tile_mirror | Real | TileMask | false | — | — |
| tile_flip | Real | TileMask | false | — | — |
| tile_index_mask | Real | TileMask | false | — | — |
| textalign_left | Real | TextAlign | false | — | — |
| textalign_right | Real | TextAlign | false | — | — |
| textalign_center | Real | TextAlign | false | — | — |
| textalign_justify | Real | TextAlign | false | — | — |
| textalign_top | Real | TextAlign | false | — | — |
| textalign_bottom | Real | TextAlign | false | — | — |
| textalign_middle | Real | TextAlign | false | — | — |
| textwrap_default | Real | TextWrap | false | — | — |
| textwrap_splitwords | Real | TextWrap | false | — | — |
| origin_topleft | Real | TextOrigin | false | — | — |
| origin_topcentre | Real | TextOrigin | false | — | — |
| origin_topright | Real | TextOrigin | false | — | — |
| origin_middleleft | Real | TextOrigin | false | — | — |
| origin_middlecentre | Real | TextOrigin | false | — | — |
| origin_middleright | Real | TextOrigin | false | — | — |
| origin_bottomleft | Real | TextOrigin | false | — | — |
| origin_bottomcentre | Real | TextOrigin | false | — | — |
| origin_bottomright | Real | TextOrigin | false | — | — |
| seqtracktype_graphic | Real | SequenceTrackType | false | — | — |
| seqtracktype_audio | Real | SequenceTrackType | false | — | — |
| seqtracktype_audioeffect | Real | SequenceTrackType | false | — | — |
| seqtracktype_instance | Real | SequenceTrackType | false | — | — |
| seqtracktype_sequence | Real | SequenceTrackType | false | — | — |
| seqtracktype_clipmask | Real | SequenceTrackType | false | — | — |
| seqtracktype_clipmask_mask | Real | SequenceTrackType | false | — | — |
| seqtracktype_clipmask_subject | Real | SequenceTrackType | false | — | — |
| seqtracktype_group | Real | SequenceTrackType | false | — | — |
| seqtracktype_colour | Real | SequenceTrackType | false | GB | — |
| seqtracktype_real | Real | SequenceTrackType | false | — | — |
| seqtracktype_message | Real | SequenceTrackType | false | — | — |
| seqtracktype_moment | Real | SequenceTrackType | false | — | — |
| seqtracktype_text | Real | SequenceTrackType | false | — | — |
| seqtracktype_particlesystem | Real | SequenceTrackType | false | — | — |
| seqtracktype_bool | Real | SequenceTrackType | false | — | — |
| seqtracktype_string | Real | SequenceTrackType | false | — | — |
| seqtracktype_spriteframes | Real | SequenceTrackType | false | — | — |
| seqtracktype_empty | Real | SequenceTrackType | false | — | — |
| seqaudiokey_loop | Real | SequenceAudioKey | false | — | — |
| seqaudiokey_oneshot | Real | SequenceAudioKey | false | — | — |
| seqtextkey_left | Real | SequenceTextKey | false | — | — |
| seqtextkey_center | Real | SequenceTextKey | false | — | — |
| seqtextkey_right | Real | SequenceTextKey | false | — | — |
| seqtextkey_justify | Real | SequenceTextKey | false | — | — |
| seqtextkey_top | Real | SequenceTextKey | false | — | — |
| seqtextkey_middle | Real | SequenceTextKey | false | — | — |
| seqtextkey_bottom | Real | SequenceTextKey | false | — | — |
| seqdir_right | Real | SequenceDirection | false | — | — |
| seqdir_left | Real | SequenceDirection | false | — | — |
| seqplay_oneshot | Real | SequencePlay | false | — | — |
| seqplay_loop | Real | SequencePlay | false | — | — |
| seqplay_pingpong | Real | SequencePlay | false | — | — |
| spritespeed_framespersecond | Real | SpriteSpeed | false | — | — |
| spritespeed_framespergameframe | Real | SpriteSpeed | false | — | — |
| nineslice_left | Real | NineSlice | false | — | — |
| nineslice_top | Real | NineSlice | false | — | — |
| nineslice_right | Real | NineSlice | false | — | — |
| nineslice_bottom | Real | NineSlice | false | — | — |
| nineslice_centre | Real | NineSlice | false | GB | — |
| nineslice_stretch | Real | NineSlice | false | — | — |
| nineslice_repeat | Real | NineSlice | false | — | — |
| nineslice_mirror | Real | NineSlice | false | — | — |
| nineslice_blank | Real | NineSlice | false | — | — |
| nineslice_hide | Real | NineSlice | false | — | — |
| texturegroup_status_unloaded | Real | NineSlice | false | — | — |
| texturegroup_status_loading | Real | NineSlice | false | — | — |
| texturegroup_status_loaded | Real | NineSlice | false | — | — |
| texturegroup_status_fetched | Real | NineSlice | false | — | — |
| surface_rgba8unorm | Real | SurfaceFormatType | false | — | — |
| surface_r16float | Real | SurfaceFormatType | false | — | — |
| surface_r32float | Real | SurfaceFormatType | false | — | — |
| surface_rgba4unorm | Real | SurfaceFormatType | false | — | — |
| surface_r8unorm | Real | SurfaceFormatType | false | — | — |
| surface_rg8unorm | Real | SurfaceFormatType | false | — | — |
| surface_rgba16float | Real | SurfaceFormatType | false | — | — |
| surface_rgba32float | Real | SurfaceFormatType | false | — | — |
| bboxmode_automatic | Real | BBoxMode | false | — | — |
| bboxmode_fullimage | Real | BBoxMode | false | — | — |
| bboxmode_manual | Real | BBoxMode | false | — | — |
| bboxkind_rectangular | Real | CollisionMask | false | — | — |
| bboxkind_ellipse | Real | CollisionMask | false | — | — |
| bboxkind_diamond | Real | CollisionMask | false | — | — |
| bboxkind_precise | Real | CollisionMask | false | — | — |
| bboxkind_spine | Real | CollisionMask | false | — | — |
| buffer_fixed | Real | BufferType | false | — | — |
| buffer_grow | Real | BufferType | false | — | — |
| buffer_wrap | Real | BufferType | false | — | — |
| buffer_fast | Real | BufferType | false | — | — |
| buffer_vbuffer | Real | BufferType | false | — | — |
| buffer_u8 | Real | BufferDataType | false | — | — |
| buffer_s8 | Real | BufferDataType | false | — | — |
| buffer_u16 | Real | BufferDataType | false | — | — |
| buffer_s16 | Real | BufferDataType | false | — | — |
| buffer_u32 | Real | BufferDataType | false | — | — |
| buffer_s32 | Real | BufferDataType | false | — | — |
| buffer_u64 | Real | BufferDataType | false | — | — |
| buffer_f16 | Real | BufferDataType | false | — | — |
| buffer_f32 | Real | BufferDataType | false | — | — |
| buffer_f64 | Real | BufferDataType | false | — | — |
| buffer_bool | Real | BufferDataType | false | — | — |
| buffer_string | Real | BufferDataType | false | — | — |
| buffer_text | Real | BufferDataType | false | — | — |
| buffer_seek_start | Real | SeekOffset | false | — | — |
| buffer_seek_relative | Real | SeekOffset | false | — | — |
| buffer_seek_end | Real | SeekOffset | false | — | — |
| buffer_error_general | Real | BufferErrorType | false | — | — |
| buffer_error_out_of_space | Real | BufferErrorType | false | — | — |
| buffer_error_invalid_type | Real | BufferErrorType | false | — | — |
| display_landscape | Real | — | false | — | — |
| display_landscape_flipped | Real | — | false | — | — |
| display_portrait | Real | — | false | — | — |
| display_portrait_flipped | Real | — | false | — | — |
| tm_sleep | Real | TimingMethod | false | — | — |
| tm_countvsyncs | Real | TimingMethod | false | — | — |
| tm_systemtiming | Real | TimingMethod | false | — | — |
| tm_countvsyncs_winalt | Real | TimingMethod | false | — | — |
| cr_none | Real | Cursor | false | — | — |
| cr_default | Real | Cursor | false | — | — |
| cr_arrow | Real | Cursor | false | — | — |
| cr_cross | Real | Cursor | false | — | — |
| cr_beam | Real | Cursor | false | — | — |
| cr_size_nesw | Real | Cursor | false | — | — |
| cr_size_ns | Real | Cursor | false | — | — |
| cr_size_nwse | Real | Cursor | false | — | — |
| cr_size_we | Real | Cursor | false | — | — |
| cr_uparrow | Real | Cursor | false | — | — |
| cr_hourglass | Real | Cursor | false | — | — |
| cr_drag | Real | Cursor | false | — | — |
| cr_appstart | Real | Cursor | false | — | — |
| cr_handpoint | Real | Cursor | false | — | — |
| cr_size_all | Real | Cursor | false | — | — |
| ds_type_map | Real | DsType | false | — | — |
| ds_type_list | Real | DsType | false | — | — |
| ds_type_stack | Real | DsType | false | — | — |
| ds_type_grid | Real | DsType | false | — | — |
| ds_type_queue | Real | DsType | false | — | — |
| ds_type_priority | Real | DsType | false | — | — |
| c_aqua | Real | Color | false | — | — |
| c_black | Real | Color | false | — | — |
| c_blue | Real | Color | false | — | — |
| c_dkgray | Real | Color | false | — | — |
| c_fuchsia | Real | Color | false | — | — |
| c_gray | Real | Color | false | — | — |
| c_green | Real | Color | false | — | — |
| c_lime | Real | Color | false | — | — |
| c_ltgray | Real | Color | false | — | — |
| c_maroon | Real | Color | false | — | — |
| c_navy | Real | Color | false | — | — |
| c_olive | Real | Color | false | — | — |
| c_orange | Real | Color | false | — | — |
| c_purple | Real | Color | false | — | — |
| c_red | Real | Color | false | — | — |
| c_silver | Real | Color | false | — | — |
| c_teal | Real | Color | false | — | — |
| c_white | Real | Color | false | — | — |
| c_yellow | Real | Color | false | — | — |
| c_dkgrey | Real | Color | false | — | — |
| c_grey | Real | Color | false | — | — |
| c_ltgrey | Real | Color | false | — | — |
| bm_normal | Real | BlendMode | false | — | — |
| bm_add | Real | BlendMode | false | — | — |
| bm_subtract | Real | BlendMode | false | — | — |
| bm_max | Real | BlendMode | false | — | — |
| bm_min | Real | BlendMode | false | — | — |
| bm_reverse_subtract | Real | BlendMode | false | — | — |
| bm_zero | Real | BlendModeFactor | false | — | — |
| bm_one | Real | BlendModeFactor | false | — | — |
| bm_src_colour | Real | BlendModeFactor | false | GB | — |
| bm_src_color | Real | BlendModeFactor | false | US | — |
| bm_inv_src_colour | Real | BlendModeFactor | false | GB | — |
| bm_inv_src_color | Real | BlendModeFactor | false | US | — |
| bm_src_alpha | Real | BlendModeFactor | false | — | — |
| bm_inv_src_alpha | Real | BlendModeFactor | false | — | — |
| bm_dest_alpha | Real | BlendModeFactor | false | — | — |
| bm_inv_dest_alpha | Real | BlendModeFactor | false | — | — |
| bm_dest_colour | Real | BlendModeFactor | false | GB | — |
| bm_dest_color | Real | BlendModeFactor | false | US | — |
| bm_inv_dest_colour | Real | BlendModeFactor | false | GB | — |
| bm_inv_dest_color | Real | BlendModeFactor | false | US | — |
| bm_src_alpha_sat | Real | BlendModeFactor | false | — | — |
| bm_eq_add | Real | BlendModeEquation | false | — | — |
| bm_eq_subtract | Real | BlendModeEquation | false | — | — |
| bm_eq_max | Real | BlendModeEquation | false | — | — |
| bm_eq_min | Real | BlendModeEquation | false | — | — |
| bm_eq_reverse_subtract | Real | BlendModeEquation | false | — | — |
| cull_noculling | Real | CullMode | false | — | — |
| cull_clockwise | Real | CullMode | false | — | — |
| cull_counterclockwise | Real | CullMode | false | — | — |
| lighttype_dir | Real | LightType | false | — | — |
| lighttype_point | Real | LightType | false | — | — |
| mip_off | Real | — | false | — | — |
| mip_on | Real | — | false | — | — |
| mip_markedonly | Real | — | false | — | — |
| tf_point | Real | — | false | — | — |
| tf_linear | Real | — | false | — | — |
| tf_anisotropic | Real | — | false | — | — |
| ef_cloud | Real | EffectType | false | — | — |
| ef_ellipse | Real | EffectType | false | — | — |
| ef_explosion | Real | EffectType | false | — | — |
| ef_firework | Real | EffectType | false | — | — |
| ef_flare | Real | EffectType | false | — | — |
| ef_rain | Real | EffectType | false | — | — |
| ef_ring | Real | EffectType | false | — | — |
| ef_smoke | Real | EffectType | false | — | — |
| ef_smokeup | Real | EffectType | false | — | — |
| ef_snow | Real | EffectType | false | — | — |
| ef_spark | Real | EffectType | false | — | — |
| ef_star | Real | EffectType | false | — | — |
| ps_mode_stream | Real | ParticleEmitterMode | false | — | — |
| ps_mode_burst | Real | ParticleEmitterMode | false | — | — |
| ps_shape_rectangle | Real | ParticleRegionShape | false | — | — |
| ps_shape_ellipse | Real | ParticleRegionShape | false | — | — |
| ps_shape_diamond | Real | ParticleRegionShape | false | — | — |
| ps_shape_line | Real | ParticleRegionShape | false | — | — |
| ps_distr_linear | Real | ParticleDistribution | false | — | — |
| ps_distr_gaussian | Real | ParticleDistribution | false | — | — |
| ps_distr_invgaussian | Real | ParticleDistribution | false | — | — |
| pt_shape_pixel | Real | ParticleShape | false | — | — |
| pt_shape_disk | Real | ParticleShape | false | — | — |
| pt_shape_square | Real | ParticleShape | false | — | — |
| pt_shape_line | Real | ParticleShape | false | — | — |
| pt_shape_star | Real | ParticleShape | false | — | — |
| pt_shape_circle | Real | ParticleShape | false | — | — |
| pt_shape_ring | Real | ParticleShape | false | — | — |
| pt_shape_sphere | Real | ParticleShape | false | — | — |
| pt_shape_flare | Real | ParticleShape | false | — | — |
| pt_shape_spark | Real | ParticleShape | false | — | — |
| pt_shape_explosion | Real | ParticleShape | false | — | — |
| pt_shape_cloud | Real | ParticleShape | false | — | — |
| pt_shape_smoke | Real | ParticleShape | false | — | — |
| pt_shape_snow | Real | ParticleShape | false | — | — |
| vertex_type_float1 | Real | VertexType | false | — | — |
| vertex_type_float2 | Real | VertexType | false | — | — |
| vertex_type_float3 | Real | VertexType | false | — | — |
| vertex_type_float4 | Real | VertexType | false | — | — |
| vertex_type_colour | Real | VertexType | false | GB | — |
| vertex_type_ubyte4 | Real | VertexType | false | — | — |
| vertex_usage_position | Real | VertexUsage | false | — | — |
| vertex_usage_colour | Real | VertexUsage | false | GB | — |
| vertex_usage_normal | Real | VertexUsage | false | — | — |
| vertex_usage_textcoord | Real | VertexUsage | true | — | — |
| vertex_usage_blendweight | Real | VertexUsage | false | — | — |
| vertex_usage_blendindices | Real | VertexUsage | false | — | — |
| vertex_usage_depth | Real | VertexUsage | false | — | — |
| vertex_usage_tangent | Real | VertexUsage | false | — | — |
| vertex_usage_binormal | Real | VertexUsage | false | — | — |
| vertex_usage_fog | Real | VertexUsage | false | — | — |
| vertex_usage_sample | Real | VertexUsage | false | — | — |
| pr_pointlist | Real | PrimitiveType | false | — | — |
| pr_linelist | Real | PrimitiveType | false | — | — |
| pr_linestrip | Real | PrimitiveType | false | — | — |
| pr_trianglelist | Real | PrimitiveType | false | — | — |
| pr_trianglestrip | Real | PrimitiveType | false | — | — |
| pr_trianglefan | Real | PrimitiveType | false | — | — |
| fa_left | Real | HAlign | false | — | — |
| fa_center | Real | HAlign | false | — | — |
| fa_right | Real | HAlign | false | — | — |
| fa_top | Real | VAlign | false | — | — |
| fa_middle | Real | VAlign | false | — | — |
| fa_bottom | Real | VAlign | false | — | — |
| fa_none | Real | FileAttribute | false | — | — |
| fa_readonly | Real | FileAttribute | false | — | — |
| fa_hidden | Real | FileAttribute | false | — | — |
| fa_sysfile | Real | FileAttribute | false | — | — |
| fa_volumeid | Real | FileAttribute | false | — | — |
| fa_directory | Real | FileAttribute | false | — | — |
| fa_archive | Real | FileAttribute | false | — | — |
| mb_left | Real | MouseButton | false | — | — |
| mb_middle | Real | MouseButton | false | — | — |
| mb_right | Real | MouseButton | false | — | — |
| mb_side1 | Real | MouseButton | false | — | — |
| mb_side2 | Real | MouseButton | false | — | — |
| mb_any | Real | MouseButton | false | — | — |
| mb_none | Real | MouseButton | false | — | — |
| gp_face1 | Real | GamepadButton | false | — | — |
| gp_face2 | Real | GamepadButton | false | — | — |
| gp_face3 | Real | GamepadButton | false | — | — |
| gp_face4 | Real | GamepadButton | false | — | — |
| gp_shoulderl | Real | GamepadButton | false | — | — |
| gp_shoulderlb | Real | GamepadButton | false | — | — |
| gp_shoulderr | Real | GamepadButton | false | — | — |
| gp_shoulderrb | Real | GamepadButton | false | — | — |
| gp_select | Real | GamepadButton | false | — | — |
| gp_start | Real | GamepadButton | false | — | — |
| gp_stickl | Real | GamepadButton | false | — | — |
| gp_stickr | Real | GamepadButton | false | — | — |
| gp_padu | Real | GamepadButton | false | — | — |
| gp_padd | Real | GamepadButton | false | — | — |
| gp_padl | Real | GamepadButton | false | — | — |
| gp_padr | Real | GamepadButton | false | — | — |
| gp_axislh | Real | GamepadAxis | false | — | — |
| gp_axislv | Real | GamepadAxis | false | — | — |
| gp_axisrh | Real | GamepadAxis | false | — | — |
| gp_axisrv | Real | GamepadAxis | false | — | — |
| gp_axis_acceleration_x | Real | GamepadAxis | false | — | — |
| gp_axis_acceleration_y | Real | GamepadAxis | false | — | — |
| gp_axis_acceleration_z | Real | GamepadAxis | false | — | — |
| gp_axis_angular_velocity_x | Real | GamepadAxis | false | — | — |
| gp_axis_angular_velocity_y | Real | GamepadAxis | false | — | — |
| gp_axis_angular_velocity_z | Real | GamepadAxis | false | — | — |
| gp_axis_orientation_x | Real | GamepadAxis | false | — | — |
| gp_axis_orientation_y | Real | GamepadAxis | false | — | — |
| gp_axis_orientation_z | Real | GamepadAxis | false | — | — |
| gp_axis_orientation_w | Real | GamepadAxis | false | — | — |
| gp_home | Real | GamepadButton | false | — | — |
| gp_extra1 | Real | GamepadButton | false | — | — |
| gp_extra2 | Real | GamepadButton | false | — | — |
| gp_extra3 | Real | GamepadButton | false | — | — |
| gp_extra4 | Real | GamepadButton | false | — | — |
| gp_extra5 | Real | GamepadButton | false | — | — |
| gp_extra6 | Real | GamepadButton | false | — | — |
| gp_paddler | Real | GamepadButton | false | — | — |
| gp_paddlel | Real | GamepadButton | false | — | — |
| gp_paddlerb | Real | GamepadButton | false | — | — |
| gp_paddlelb | Real | GamepadButton | false | — | — |
| gp_touchpadbutton | Real | GamepadButton | false | — | — |
| vk_nokey | Real | VirtualKey | false | — | — |
| vk_anykey | Real | VirtualKey | false | — | — |
| vk_left | Real | VirtualKey | false | — | — |
| vk_right | Real | VirtualKey | false | — | — |
| vk_up | Real | VirtualKey | false | — | — |
| vk_down | Real | VirtualKey | false | — | — |
| vk_enter | Real | VirtualKey | false | — | — |
| vk_escape | Real | VirtualKey | false | — | — |
| vk_space | Real | VirtualKey | false | — | — |
| vk_shift | Real | VirtualKey | false | — | — |
| vk_control | Real | VirtualKey | false | — | — |
| vk_alt | Real | VirtualKey | false | — | — |
| vk_backspace | Real | VirtualKey | false | — | — |
| vk_tab | Real | VirtualKey | false | — | — |
| vk_home | Real | VirtualKey | false | — | — |
| vk_end | Real | VirtualKey | false | — | — |
| vk_delete | Real | VirtualKey | false | — | — |
| vk_insert | Real | VirtualKey | false | — | — |
| vk_pageup | Real | VirtualKey | false | — | — |
| vk_pagedown | Real | VirtualKey | false | — | — |
| vk_pause | Real | VirtualKey | false | — | — |
| vk_printscreen | Real | VirtualKey | false | — | — |
| vk_f1 | Real | VirtualKey | false | — | — |
| vk_numpad0 | Real | VirtualKey | false | — | — |
| vk_multiply | Real | VirtualKey | false | — | — |
| vk_divide | Real | VirtualKey | false | — | — |
| vk_add | Real | VirtualKey | false | — | — |
| vk_subtract | Real | VirtualKey | false | — | — |
| vk_decimal | Real | VirtualKey | false | — | — |
| vk_lshift | Real | VirtualKey | false | — | — |
| vk_lcontrol | Real | VirtualKey | false | — | — |
| vk_lalt | Real | VirtualKey | false | — | — |
| vk_rshift | Real | VirtualKey | false | — | — |
| vk_rcontrol | Real | VirtualKey | false | — | — |
| vk_ralt | Real | VirtualKey | false | — | — |
| gamespeed_fps | Real | GameSpeed | false | — | — |
| gamespeed_microseconds | Real | GameSpeed | false | — | — |
| true | Bool | — | false | — | — |
| false | Bool | — | false | — | — |
| pi | Real | — | false | — | — |
| timezone_local | Real | — | false | — | — |
| timezone_utc | Real | — | false | — | — |
| matrix_view | Real | MatrixType | false | — | — |
| matrix_projection | Real | MatrixType | false | — | — |
| matrix_world | Real | MatrixType | false | — | — |
| network_socket_tcp | Real | SocketType | false | — | — |
| network_socket_udp | Real | SocketType | false | — | — |
| network_socket_wss | Real | SocketType | false | — | — |
| network_socket_ws | Real | SocketType | false | — | — |
| network_socket_bluetooth | Real | SocketType | false | — | — |
| network_config_connect_timeout | Real | NetworkConfig | false | — | — |
| network_config_use_non_blocking_socket | Real | NetworkConfig | false | — | — |
| network_config_enable_reliable_udp | Real | NetworkConfig | false | — | — |
| network_config_disable_reliable_udp | Real | NetworkConfig | false | — | — |
| network_config_avoid_time_wait | Real | NetworkConfig | false | — | — |
| network_config_websocket_protocol | Real | NetworkConfig | false | — | — |
| network_config_enable_multicast | Real | NetworkConfig | false | — | — |
| network_config_disable_multicast | Real | NetworkConfig | false | — | — |
| network_config_message_size_limit | Real | NetworkConfig | false | — | — |
| network_send_binary | Real | SendOption | false | — | — |
| network_send_text | Real | SendOption | false | — | — |
| dll_cdecl | Real | ExternalCallType | false | — | — |
| dll_stdcall | Real | ExternalCallType | false | — | — |
| ty_real | Real | ExternalArgumentType | false | — | — |
| ty_string | Real | ExternalArgumentType | false | — | — |
| browser_not_a_browser | Real | BrowserType | false | — | — |
| browser_unknown | Real | BrowserType | false | — | — |
| browser_ie | Real | BrowserType | false | — | — |
| browser_ie_mobile | Real | BrowserType | false | — | — |
| browser_firefox | Real | BrowserType | false | — | — |
| browser_chrome | Real | BrowserType | false | — | — |
| browser_safari | Real | BrowserType | false | — | — |
| browser_safari_mobile | Real | BrowserType | false | — | — |
| browser_opera | Real | BrowserType | false | — | — |
| browser_tizen | Real | BrowserType | false | — | — |
| browser_windows_store | Real | BrowserType | false | — | — |
| os_permission_granted | Real | — | false | — | — |
| os_permission_denied | Real | — | false | — | — |
| os_permission_denied_dont_request | Real | — | false | — | — |
| device_ios_ipad | Real | DeviceType | false | — | — |
| device_ios_ipad_retina | Real | DeviceType | false | — | — |
| device_ios_iphone6 | Real | DeviceType | false | — | — |
| device_ios_iphone6plus | Real | DeviceType | false | — | — |
| device_ios_iphone5 | Real | DeviceType | false | — | — |
| device_ios_iphone | Real | DeviceType | false | — | — |
| device_ios_iphone_retina | Real | DeviceType | false | — | — |
| device_emulator | Real | DeviceType | false | — | — |
| device_tablet | Real | DeviceType | false | — | — |
| device_ios_unknown | Real | DeviceType | false | — | — |
| os_windows | Real | OperatingSystem | false | — | — |
| os_uwp | Real | OperatingSystem | true | — | — |
| os_linux | Real | OperatingSystem | false | — | — |
| os_macosx | Real | OperatingSystem | false | — | — |
| os_ios | Real | OperatingSystem | false | — | — |
| os_tvos | Real | OperatingSystem | false | — | — |
| os_android | Real | OperatingSystem | false | — | — |
| os_ps4 | Real | OperatingSystem | false | — | — |
| os_ps5 | Real | OperatingSystem | false | — | — |
| os_xboxone | Real | OperatingSystem | true | — | — |
| os_xboxseriesxs | Real | OperatingSystem | false | — | — |
| os_gdk | Real | OperatingSystem | false | — | — |
| os_switch | Real | OperatingSystem | false | — | — |
| os_switch2 | Real | OperatingSystem | false | — | — |
| os_operagx | Real | OperatingSystem | false | — | — |
| os_gxgames | Real | OperatingSystem | false | — | — |
| os_unknown | Real | OperatingSystem | false | — | — |
| phy_joint_anchor_1_x | Real | PhysicsJointProperty | false | — | — |
| phy_joint_anchor_1_y | Real | PhysicsJointProperty | false | — | — |
| phy_joint_anchor_2_x | Real | PhysicsJointProperty | false | — | — |
| phy_joint_anchor_2_y | Real | PhysicsJointProperty | false | — | — |
| phy_joint_reaction_force_x | Real | PhysicsJointProperty | false | — | — |
| phy_joint_reaction_force_y | Real | PhysicsJointProperty | false | — | — |
| phy_joint_reaction_torque | Real | PhysicsJointProperty | false | — | — |
| phy_joint_max_motor_force | Real | PhysicsJointProperty | false | — | — |
| phy_joint_max_motor_torque | Real | PhysicsJointProperty | false | — | — |
| phy_joint_motor_force | Real | PhysicsJointProperty | false | — | — |
| phy_joint_motor_speed | Real | PhysicsJointProperty | false | — | — |
| phy_joint_motor_torque | Real | PhysicsJointProperty | false | — | — |
| phy_joint_angle | Real | PhysicsJointProperty | false | — | — |
| phy_joint_angle_limits | Real | PhysicsJointProperty | false | — | — |
| phy_joint_upper_angle_limit | Real | PhysicsJointProperty | false | — | — |
| phy_joint_lower_angle_limit | Real | PhysicsJointProperty | false | — | — |
| phy_joint_translation | Real | PhysicsJointProperty | false | — | — |
| phy_joint_speed | Real | PhysicsJointProperty | false | — | — |
| phy_joint_damping_ratio | Real | PhysicsJointProperty | false | — | — |
| phy_joint_frequency | Real | PhysicsJointProperty | false | — | — |
| phy_joint_length_1 | Real | PhysicsJointProperty | false | — | — |
| phy_joint_length_2 | Real | PhysicsJointProperty | false | — | — |
| phy_joint_max_torque | Real | PhysicsJointProperty | false | — | — |
| phy_joint_max_force | Real | PhysicsJointProperty | false | — | — |
| phy_joint_max_length | Real | PhysicsJointProperty | false | — | — |
| phy_particle_flag_water | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_zombie | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_wall | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_spring | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_elastic | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_viscous | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_powder | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_tensile | Real | PhysicsParticleFlag | false | — | — |
| phy_particle_flag_colourmixing | Real | PhysicsParticleFlag | false | GB | — |
| phy_particle_data_flag_typeflags | Real | PhysicsParticleDataFlag | false | — | — |
| phy_particle_data_flag_position | Real | PhysicsParticleDataFlag | false | — | — |
| phy_particle_data_flag_velocity | Real | PhysicsParticleDataFlag | false | — | — |
| phy_particle_data_flag_colour | Real | PhysicsParticleDataFlag | false | GB | — |
| phy_particle_data_flag_category | Real | PhysicsParticleDataFlag | false | — | — |
| phy_particle_group_flag_solid | Real | PhysicsParticleGroupFlag | false | — | — |
| phy_particle_group_flag_rigid | Real | PhysicsParticleGroupFlag | false | — | — |
| self | Id.Instance | — | false | — | — |
| other | Id.Instance | — | false | — | — |
| all | Id.Instance | All | false | — | — |
| noone | Id.Instance | — | false | — | — |
| global | Real | — | false | — | — |
| undefined | Undefined | — | false | — | — |
| pointer_invalid | Pointer | — | false | — | — |
| pointer_null | Pointer | — | false | — | — |
| NaN | Real | — | false | — | — |
| infinity | Real | — | false | — | — |
| GM_build_date | Real | — | false | — | — |
| GM_version | String | — | false | — | — |
| GM_runtime_type | String | — | false | — | — |
| GM_runtime_version | String | — | false | — | — |
| GM_project_filename | String | — | false | — | — |
| GM_build_type | String | — | false | — | — |
| GM_is_sandboxed | Bool | — | false | — | — |
| _GMLINE_ | Real | — | false | — | — |
| _GMFUNCTION_ | String | — | false | — | — |
| _GMFILE_ | String | — | false | — | — |
| ev_keypress | Real | EventType | false | — | — |
| ev_keyrelease | Real | EventType | false | — | — |
| ev_trigger | Real | EventType | true | — | — |
| ev_joystick1_left | Real | EventNumber | true | — | — |
| ev_joystick1_right | Real | EventNumber | true | — | — |
| ev_joystick1_up | Real | EventNumber | true | — | — |
| ev_joystick1_down | Real | EventNumber | true | — | — |
| ev_joystick1_button1 | Real | EventNumber | true | — | — |
| ev_joystick1_button2 | Real | EventNumber | true | — | — |
| ev_joystick1_button3 | Real | EventNumber | true | — | — |
| ev_joystick1_button4 | Real | EventNumber | true | — | — |
| ev_joystick1_button5 | Real | EventNumber | true | — | — |
| ev_joystick1_button6 | Real | EventNumber | true | — | — |
| ev_joystick1_button7 | Real | EventNumber | true | — | — |
| ev_joystick1_button8 | Real | EventNumber | true | — | — |
| ev_joystick2_left | Real | EventNumber | true | — | — |
| ev_joystick2_right | Real | EventNumber | true | — | — |
| ev_joystick2_up | Real | EventNumber | true | — | — |
| ev_joystick2_down | Real | EventNumber | true | — | — |
| ev_joystick2_button1 | Real | EventNumber | true | — | — |
| ev_joystick2_button2 | Real | EventNumber | true | — | — |
| ev_joystick2_button3 | Real | EventNumber | true | — | — |
| ev_joystick2_button4 | Real | EventNumber | true | — | — |
| ev_joystick2_button5 | Real | EventNumber | true | — | — |
| ev_joystick2_button6 | Real | EventNumber | true | — | — |
| ev_joystick2_button7 | Real | EventNumber | true | — | — |
| ev_joystick2_button8 | Real | EventNumber | true | — | — |
| ev_no_more_lives | Real | EventNumber | true | — | — |
| ev_no_more_health | Real | EventNumber | true | — | — |
| ev_user1 | Real | EventNumber | false | — | — |
| ev_user2 | Real | EventNumber | false | — | — |
| ev_user3 | Real | EventNumber | false | — | — |
| ev_user4 | Real | EventNumber | false | — | — |
| ev_user5 | Real | EventNumber | false | — | — |
| ev_user6 | Real | EventNumber | false | — | — |
| ev_user7 | Real | EventNumber | false | — | — |
| ev_user8 | Real | EventNumber | false | — | — |
| ev_user9 | Real | EventNumber | false | — | — |
| ev_user10 | Real | EventNumber | false | — | — |
| ev_user11 | Real | EventNumber | false | — | — |
| ev_user12 | Real | EventNumber | false | — | — |
| ev_user13 | Real | EventNumber | false | — | — |
| ev_user14 | Real | EventNumber | false | — | — |
| ev_user15 | Real | EventNumber | false | — | — |
| ev_outside_view1 | Real | EventNumber | false | — | — |
| ev_outside_view2 | Real | EventNumber | false | — | — |
| ev_outside_view3 | Real | EventNumber | false | — | — |
| ev_outside_view4 | Real | EventNumber | false | — | — |
| ev_outside_view5 | Real | EventNumber | false | — | — |
| ev_outside_view6 | Real | EventNumber | false | — | — |
| ev_outside_view7 | Real | EventNumber | false | — | — |
| ev_boundary_view1 | Real | EventNumber | false | — | — |
| ev_boundary_view2 | Real | EventNumber | false | — | — |
| ev_boundary_view3 | Real | EventNumber | false | — | — |
| ev_boundary_view4 | Real | EventNumber | false | — | — |
| ev_boundary_view5 | Real | EventNumber | false | — | — |
| ev_boundary_view6 | Real | EventNumber | false | — | — |
| ev_boundary_view7 | Real | EventNumber | false | — | — |
| ev_web_image_load | Real | EventNumber | true | — | — |
| ev_web_sound_load | Real | EventNumber | true | — | — |
| ev_web_async | Real | EventNumber | true | — | — |
| ev_dialog_async | Real | EventNumber | true | — | — |
| ev_web_iap | Real | EventNumber | true | — | — |
| ev_web_cloud | Real | EventNumber | true | — | — |
| ev_web_networking | Real | EventNumber | true | — | — |
| ev_web_steam | Real | EventNumber | true | — | — |
| ev_social | Real | EventNumber | true | — | — |
| ev_push_notification | Real | EventNumber | true | — | — |
| ev_audio_recording | Real | EventNumber | true | — | — |
| ev_audio_playback | Real | EventNumber | true | — | — |
| ev_audio_playback_ended | Real | EventNumber | true | — | — |
| ev_system_event | Real | EventNumber | true | — | — |
| vk_return | Real | VirtualKey | false | — | — |
| vk_f2 | Real | VirtualKey | false | — | — |
| vk_f3 | Real | VirtualKey | false | — | — |
| vk_f4 | Real | VirtualKey | false | — | — |
| vk_f5 | Real | VirtualKey | false | — | — |
| vk_f6 | Real | VirtualKey | false | — | — |
| vk_f7 | Real | VirtualKey | false | — | — |
| vk_f8 | Real | VirtualKey | false | — | — |
| vk_f9 | Real | VirtualKey | false | — | — |
| vk_f10 | Real | VirtualKey | false | — | — |
| vk_f11 | Real | VirtualKey | false | — | — |
| vk_f12 | Real | VirtualKey | false | — | — |
| vk_numpad1 | Real | VirtualKey | false | — | — |
| vk_numpad2 | Real | VirtualKey | false | — | — |
| vk_numpad3 | Real | VirtualKey | false | — | — |
| vk_numpad4 | Real | VirtualKey | false | — | — |
| vk_numpad5 | Real | VirtualKey | false | — | — |
| vk_numpad6 | Real | VirtualKey | false | — | — |
| vk_numpad7 | Real | VirtualKey | false | — | — |
| vk_numpad8 | Real | VirtualKey | false | — | — |
| vk_numpad9 | Real | VirtualKey | false | — | — |
| audio_old_system | Real | — | true | — | — |
| audio_new_system | Real | — | true | — | — |
| os_win32 | Real | OperatingSystem | true | — | — |
| os_winphone | Real | OperatingSystem | true | — | — |
| os_win8native | Real | OperatingSystem | true | — | — |
| os_psvita | Real | OperatingSystem | true | — | — |
| os_ps3 | Real | OperatingSystem | true | — | — |
| browser_edge | Real | Browser | false | — | — |
| of_challenge_win | Real | — | true | — | — |
| of_challenge_lose | Real | — | true | — | — |
| of_challenge_tie | Real | — | true | — | — |
| leaderboard_type_number | Real | — | true | — | — |
| leaderboard_type_time_mins_secs | Real | — | true | — | — |
| cmpfunc_never | Real | ZFunction | false | — | — |
| cmpfunc_less | Real | ZFunction | false | — | — |
| cmpfunc_equal | Real | ZFunction | false | — | — |
| cmpfunc_lessequal | Real | ZFunction | false | — | — |
| cmpfunc_greater | Real | ZFunction | false | — | — |
| cmpfunc_notequal | Real | ZFunction | false | — | — |
| cmpfunc_greaterequal | Real | ZFunction | false | — | — |
| cmpfunc_always | Real | ZFunction | false | — | — |
| stencilop_keep | Real | StencilOp | false | — | — |
| stencilop_zero | Real | StencilOp | false | — | — |
| stencilop_replace | Real | StencilOp | false | — | — |
| stencilop_incr_wrap | Real | StencilOp | false | — | — |
| stencilop_decr_wrap | Real | StencilOp | false | — | — |
| stencilop_invert | Real | StencilOp | false | — | — |
| stencilop_incr | Real | StencilOp | false | — | — |
| stencilop_decr | Real | StencilOp | false | — | — |
| iap_ev_storeload | Real | — | false | — | — |
| iap_ev_product | Real | — | false | — | — |
| iap_ev_purchase | Real | — | false | — | — |
| iap_ev_consume | Real | — | false | — | — |
| iap_ev_restore | Real | — | false | — | — |
| iap_storeload_ok | Real | — | false | — | — |
| iap_storeload_failed | Real | — | false | — | — |
| iap_status_uninitialised | Real | — | false | — | — |
| iap_status_unavailable | Real | — | false | — | — |
| iap_status_loading | Real | — | false | — | — |
| iap_status_available | Real | — | false | — | — |
| iap_status_processing | Real | — | false | — | — |
| iap_status_restoring | Real | — | false | — | — |
| iap_failed | Real | — | false | — | — |
| iap_unavailable | Real | — | false | — | — |
| iap_available | Real | — | false | — | — |
| iap_purchased | Real | — | false | — | — |
| iap_canceled | Real | — | false | — | — |
| iap_refunded | Real | — | false | — | — |
| phy_debug_render_aabb | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_collision_pairs | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_coms | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_core_shapes | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_joints | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_obb | Real | PhysicsDebugFlag | false | — | — |
| phy_debug_render_shapes | Real | PhysicsDebugFlag | false | — | — |
| phy_particle_flag_colormixing | Real | PhysicsParticleFlag | false | US | — |
| phy_particle_data_flag_color | Real | PhysicsParticleFlag | false | US | — |
| achievement_our_info | Real | — | true | — | — |
| achievement_friends_info | Real | — | true | — | — |
| achievement_leaderboard_info | Real | — | true | — | — |
| achievement_achievement_info | Real | — | true | — | — |
| achievement_pic_loaded | Real | — | true | — | — |
| achievement_show_ui | Real | — | true | — | — |
| achievement_show_profile | Real | — | true | — | — |
| achievement_show_leaderboard | Real | — | true | — | — |
| achievement_show_achievement | Real | — | true | — | — |
| achievement_show_bank | Real | — | true | — | — |
| achievement_show_friend_picker | Real | — | true | — | — |
| achievement_show_purchase_prompt | Real | — | true | — | — |
| network_type_connect | Real | NetworkType | false | — | — |
| network_type_disconnect | Real | NetworkType | false | — | — |
| network_type_data | Real | NetworkType | false | — | — |
| network_type_non_blocking_connect | Real | NetworkType | false | — | — |
| network_type_up | Real | NetworkType | false | — | — |
| network_type_up_failed | Real | NetworkType | false | — | — |
| network_type_down | Real | NetworkType | false | — | — |
| network_connect_none | Real | NetworkConnectType | false | — | — |
| network_connect_blocking | Real | NetworkConnectType | false | — | — |
| network_connect_nonblocking | Real | NetworkConnectType | false | — | — |
| network_connect_active | Real | NetworkConnectType | false | — | — |
| network_connect_passive | Real | NetworkConnectType | false | — | — |
| vertex_usage_color | Real | VertexUsage | false | US | — |
| vertex_usage_texcoord | Real | VertexUsage | false | — | — |
| vertex_usage_psize | Real | VertexUsage | false | — | — |
| vertex_type_color | Real | VertexType | false | US | — |
| layerelementtype_undefined | Real | LayerElementType | false | — | — |
| layerelementtype_oldtilemap | Real | LayerElementType | false | — | — |
| kbv_type_default | Real | VirtualKeyboardType | false | — | — |
| kbv_type_ascii | Real | VirtualKeyboardType | false | — | — |
| kbv_type_url | Real | VirtualKeyboardType | false | — | — |
| kbv_type_email | Real | VirtualKeyboardType | false | — | — |
| kbv_type_numbers | Real | VirtualKeyboardType | false | — | — |
| kbv_type_phone | Real | VirtualKeyboardType | false | — | — |
| kbv_type_phone_name | Real | VirtualKeyboardType | false | — | — |
| kbv_returnkey_default | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_go | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_google | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_join | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_next | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_route | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_search | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_send | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_yahoo | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_done | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_continue | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_returnkey_emergency | Real | VirtualKeyboardReturnType | false | — | — |
| kbv_autocapitalize_none | Real | VirtualKeyboardAutoCapitalizeType | false | — | — |
| kbv_autocapitalize_words | Real | VirtualKeyboardAutoCapitalizeType | false | — | — |
| kbv_autocapitalize_sentences | Real | VirtualKeyboardAutoCapitalizeType | false | — | — |
| kbv_autocapitalize_characters | Real | VirtualKeyboardAutoCapitalizeType | false | — | — |
| nineslice_center | Real | NineSlice | false | US | — |
| seqtracktype_color | Real | SequenceTrackType | false | US | — |
| seqinterpolation_assign | Real | — | false | — | — |
| seqinterpolation_lerp | Real | — | false | — | — |
| animcurvetype_linear | Real | AnimCurveInterpolationType | false | — | — |
| animcurvetype_catmullrom | Real | AnimCurveInterpolationType | false | — | — |
| animcurvetype_bezier | Real | AnimCurveInterpolationType | false | — | — |
| video_format_rgba | Real | VideoFormat | false | — | — |
| video_format_yuv | Real | VideoFormat | false | — | — |
| video_status_closed | Real | VideoStatus | false | — | — |
| video_status_preparing | Real | VideoStatus | false | — | — |
| video_status_playing | Real | VideoStatus | false | — | — |
| video_status_paused | Real | VideoStatus | false | — | — |
| time_source_global | Real | TimeSource | false | — | — |
| time_source_game | Real | TimeSource | false | — | — |
| time_source_units_seconds | Real | TimeSourceUnits | false | — | — |
| time_source_units_frames | Real | TimeSourceUnits | false | — | — |
| time_source_expire_nearest | Real | TimeSourceExpiryType | false | — | — |
| time_source_expire_after | Real | TimeSourceExpiryType | false | — | — |
| time_source_state_initial | Real | TimeSourceState | false | — | — |
| time_source_state_active | Real | TimeSourceState | false | — | — |
| time_source_state_paused | Real | TimeSourceState | false | — | — |
| time_source_state_stopped | Real | TimeSourceState | false | — | — |
| debug_input_filter_keyboard | Real | DebugInputFilter | false | — | — |
| debug_input_filter_mouse | Real | DebugInputFilter | false | — | — |
| debug_input_filter_touch | Real | DebugInputFilter | false | — | — |
| rollback_connected_to_peer | Real | — | false | — | rollback |
| rollback_synchronizing_with_peer | Real | — | false | — | rollback |
| rollback_synchronized_with_peer | Real | — | false | — | rollback |
| rollback_disconnected_from_peer | Real | — | false | — | rollback |
| rollback_game_interrupted | Real | — | false | — | rollback |
| rollback_game_resumed | Real | — | false | — | rollback |
| rollback_game_full | Real | — | false | — | rollback |
| rollback_game_info | Real | — | false | — | rollback |
| rollback_connection_rejected | Real | — | false | — | rollback |
| rollback_protocol_rejected | Real | — | false | — | rollback |
| rollback_end_game | Real | — | false | — | rollback |
| rollback_chat_message | Real | — | false | — | rollback |
| rollback_player_prefs | Real | — | false | — | rollback |
| rollback_high_latency | Real | — | false | — | rollback |
| rollback_connect_info | Real | — | false | — | rollback |
| rollback_connect_error | Real | — | false | — | rollback |
| audio_bus_main | Struct.AudioBus | — | false | — | audio-fx |
| sprite_add_ext_error_unknown | Real | — | false | — | — |
| sprite_add_ext_error_cancelled | Real | — | false | — | — |
| sprite_add_ext_error_spritenotfound | Real | — | false | — | — |
| sprite_add_ext_error_loadfailed | Real | — | false | — | — |
| sprite_add_ext_error_decompressfailed | Real | — | false | — | — |
| sprite_add_ext_error_setupfailed | Real | — | false | — | — |

## Структуры

### Sequence

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| name | String | true | true |
| loopmode | Constant.SeqPlay | true | true |
| playbackSpeed | Real | true | true |
| playbackSpeedType | Constant.SpriteSpeed | true | true |
| length | Real | true | true |
| volume | Real | true | true |
| xorigin | Real | true | true |
| yorigin | Real | true | true |
| messageEventKeyframes | Array | true | true |
| momentKeyframes | Array | true | true |
| tracks | Array | true | true |

### SequenceInstance

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| sequence | Struct.Sequence | true | true |
| headPosition | Real | true | true |
| headDirection | Constant.SequenceDirection | true | true |
| speedScale | Real | true | true |
| volume | Real | true | true |
| paused | Bool | true | true |
| finished | Bool | true | true |
| activeTracks | Array[Struct.ActiveTrack] | true | true |
| elementID | Id.SequenceElement | true | true |

### Track

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| name | String | true | true |
| type | Constant.SequenceTrackType | true | true |
| tracks | Array[Struct.Track] | true | true |
| visible | Bool | true | true |
| keyframes | Array[Struct.Keyframe] | true | true |

### Keyframe

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| frame | Real | true | true |
| length | Real | true | true |
| stretch | Bool | true | true |
| disabled | Bool | true | true |
| channels | Array | true | true |

### KeyChannel

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| channel | Real | true | true |

### GraphicTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| spriteIndex | Asset.GMSprite | true | true |

### SequenceTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| sequence | Undefined | true | true |

### AudioTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| soundIndex | Asset.GMSound | true | true |
| emitterIndex | Id.EmitterIndex | true | true |
| playbackMode | Real | true | true |

### SpriteTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| imageIndex | Real | true | true |

### BoolTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| value | Bool | true | true |

### StringTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| value | String | true | true |

### ColourTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| colour | Constant.Color | true | true |

### ColorTrack

| Name | Type | Get | Set | Locale |
| --- | --- | --- | --- | --- |
| color | Constant.Color | true | true | US |

### RealTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| value | Real | true | true |
| curve | Real | true | true |

### InstanceTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| objectIndex | Asset.GMObject | true | true |

### TextTrack

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| text | String | true | true |
| wrap | Bool | true | true |
| alignmentV | Real | true | true |
| alignmentH | Real | true | true |
| fontIndex | Asset.GMFont | true | true |
| effectsEnabled | Bool | true | true |
| glowEnabled | Bool | true | true |
| outlineEnabled | Bool | true | true |
| dropShadowEnabled | Bool | true | true |

### MessageEvent

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| events | Array | true | true |

### Moment

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| event | Real | true | true |

### AnimCurve

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| name | String | true | true |
| channels | Array | true | true |

### AnimCurveChannel

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| name | String | true | true |
| type | Constant.AnimCurveInterpolationType | true | true |
| iterations | Real | true | true |
| points | Real | true | true |

### AnimCurvePoint

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| posx | Real | true | true |
| value | Real | true | true |

### ActiveTrack

| Name | Type | Get | Set | Locale |
| --- | --- | --- | --- | --- |
| activeTracks | Array[Struct.Track] | true | false | — |
| matrix | Array | true | true | — |
| posx | Real | true | true | — |
| posy | Real | true | true | — |
| scalex | Real | true | true | — |
| scaley | Real | true | true | — |
| xorigin | Real | true | true | — |
| yorigin | Real | true | true | — |
| gain | Real | true | true | — |
| pitch | Real | true | true | — |
| falloffRef | Real | true | true | — |
| falloffMax | Real | true | true | — |
| falloffFactor | Real | true | true | — |
| width | Real | true | true | — |
| height | Real | true | true | — |
| imageindex | Real | true | true | — |
| imagespeed | Real | true | true | — |
| colorMultiply | Array | true | true | US |
| colourMultiply | Array | true | true | GB |
| emitterIndex | Id.AudioEmitter | true | true | — |
| track | Struct.Track | true | true | — |
| parent | Struct.SequenceInstance | true | true | — |
| frameSizeX | Real | true | true | — |
| frameSizeY | Real | true | true | — |
| characterSpacing | Real | true | true | — |
| lineSpacing | Real | true | true | — |
| paragraphSpacing | Real | true | true | — |
| thickness | Real | true | true | — |
| coreColor | Array | true | true | US |
| coreColour | Array | true | true | GB |
| glowStart | Real | true | true | — |
| glowEnd | Real | true | true | — |
| glowColor | Array | true | true | US |
| glowColour | Array | true | true | GB |
| outlineDist | Real | true | true | — |
| outlineColor | Array | true | true | US |
| outlineColour | Array | true | true | GB |
| shadowSoftness | Real | true | true | — |
| shadowOffsetX | Real | true | true | — |
| shadowOffsetY | Real | true | true | — |
| shadowColor | Array | true | true | US |
| shadowColour | Array | true | true | GB |
| effectsEnabled | Bool | true | true | — |
| glowEnabled | Bool | true | true | — |
| outlineEnabled | Bool | true | true | — |
| dropShadowEnabled | Bool | true | true | — |

### GCStats

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| objects_touched | Real | true | true |
| objects_collected | Real | true | true |
| traversal_time | Real | true | true |
| collection_time | Real | true | true |
| gc_frame | Real | true | true |
| generation_collected | Real | true | true |
| num_generations | Real | true | true |
| num_objects_in_generation | Array | true | true |

### WeakRef

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| ref | ArgumentIdentity | true | true |

### FontInfo

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| ascenderOffset | Real | true | false |
| ascender | Real | true | false |
| sdfSpread | Real | true | false |
| sdfEnabled | Bool | true | false |
| freetype | Bool | true | false |
| size | Real | true | false |
| spriteIndex | Asset.GMSprite | true | false |
| texture | Asset.GMTexturePage | true | false |
| name | String | true | false |
| bold | Bool | true | false |
| italic | Bool | true | false |
| effectsEnabled | Bool | true | false |
| effectParams | Struct | true | false |
| glyphs | Struct | true | false |

### FontInfoGlyph

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| char | Real | true | false |
| x | Real | true | false |
| y | Real | true | false |
| w | Real | true | false |
| h | Real | true | false |
| shift | Real | true | false |
| offset | Real | true | false |
| kerning | Array | true | false |

### FontEffectParams

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| thickness | Real | true | true |
| coreColour | Real | true | true |
| coreAlpha | Real | true | true |
| glowEnable | Bool | true | true |
| glowColour | Real | true | true |
| glowAlpha | Real | true | true |
| outlineEnable | Bool | true | true |
| outlineDistance | Real | true | true |
| outlineColour | Real | true | true |
| outlineAlpha | Real | true | true |
| dropShadowEnable | Bool | true | true |
| dropShadowSoftness | Real | true | true |
| dropShadowOffsetX | Real | true | true |
| dropShadowOffsetY | Real | true | true |
| dropShadowColour | Real | true | true |
| dropShadowAlpha | Real | true | true |

### Exception

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| message | String | true | true |
| longMessage | String | true | true |
| script | String | true | true |
| stacktrace | Array.String | true | true |

### AudioBus

Флаг `audio-fx`.

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| bypass | Bool | true | true |
| gain | Real | true | true |
| effects | Array.Struct.AudioEffect | true | true |

### AudioEffect

Флаг `audio-fx`.

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| attack | Real | true | true |
| bypass | Bool | true | true |
| cutoff | Real | true | true |
| damp | Real | true | true |
| eq1 | Struct.AudioEffect | true | false |
| eq2 | Struct.AudioEffect | true | false |
| eq3 | Struct.AudioEffect | true | false |
| eq4 | Struct.AudioEffect | true | false |
| factor | Real | true | true |
| feedback | Real | true | true |
| freq | Real | true | true |
| gain | Real | true | true |
| hicut | Struct.AudioEffect | true | false |
| hishelf | Struct.AudioEffect | true | false |
| ingain | Real | true | true |
| intensity | Real | true | true |
| locut | Struct.AudioEffect | true | false |
| loshelf | Struct.AudioEffect | true | false |
| mix | Real | true | true |
| offset | Real | true | true |
| outgain | Real | true | true |
| q | Real | true | true |
| rate | Real | true | true |
| ratio | Real | true | true |
| release | Real | true | true |
| resolution | Real | true | true |
| shape | Enum.AudioLFOType | true | true |
| size | Real | true | true |
| threshold | Real | true | true |
| time | Real | true | true |
| type | Enum.AudioEffectType | true | false |

### VertexFormatInfo

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| stride | Real | true | false |
| num_elements | Real | true | false |
| elements | array[Struct.VertexElementInfo] | true | false |

### VertexElementInfo

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| usage | Constant.VertexUsage | true | false |
| type | Constant.VertexType | true | false |
| size | Real | true | false |
| offset | Real | true | false |

### TileSetInfo

| Name | Type | Get | Set |
| --- | --- | --- | --- |
| width | Real | true | false |
| height | Real | true | false |
| texture | Real | true | false |
| tile_width | Real | true | false |
| tile_height | Real | true | false |
| tile_horizontal_separator | Real | true | false |
| tile_vertical_separator | Real | true | false |
| tile_columns | Real | true | false |
| tile_count | Real | true | false |
| frame_count | Real | true | false |
| frame_length_ms | Real | true | false |
| frames | Struct | true | false |

## Перечисления

### AudioEffectType

| Name | Value | Deprecated |
| --- | --- | --- |
| Bitcrusher | 0 | false |
| Delay | 1 | false |
| Gain | 2 | false |
| HPF2 | 3 | false |
| LPF2 | 4 | false |
| Reverb1 | 5 | false |
| Tremolo | 6 | false |
| PeakEQ | 7 | false |
| HiShelf | 8 | false |
| LoShelf | 9 | false |
| EQ | 10 | false |
| Compressor | 11 | false |

### AudioLFOType

| Name | Value | Deprecated |
| --- | --- | --- |
| InvSawtooth | 0 | false |
| Sawtooth | 1 | false |
| Sine | 2 | false |
| Square | 3 | false |
| Triangle | 4 | false |

### flexpanel_unit

| Name | Value | Deprecated |
| --- | --- | --- |
| point | 1 | false |
| percent | 2 | false |
| auto | 3 | false |

### flexpanel_position_type

| Name | Value | Deprecated |
| --- | --- | --- |
| static | 0 | false |
| relative | 1 | false |
| absolute | 2 | false |

### flexpanel_justify

| Name | Value | Deprecated |
| --- | --- | --- |
| start | 0 | false |
| center | 1 | false |
| flex_end | 2 | false |
| space_between | 3 | false |
| space_around | 4 | false |
| space_evenly | 5 | false |

### flexpanel_direction

| Name | Value | Deprecated |
| --- | --- | --- |
| inherit | 0 | false |
| LTR | 1 | false |
| RTL | 2 | false |

### flexpanel_gutter

| Name | Value | Deprecated |
| --- | --- | --- |
| column | 0 | false |
| row | 1 | false |
| all_gutters | 2 | false |

### flexpanel_display

| Name | Value | Deprecated |
| --- | --- | --- |
| flex | 0 | false |
| none | 1 | false |

### flexpanel_flex_direction

| Name | Value | Deprecated |
| --- | --- | --- |
| column | 0 | false |
| column_reverse | 1 | false |
| row | 2 | false |
| row_reverse | 3 | false |

### flexpanel_align

| Name | Value | Deprecated |
| --- | --- | --- |
| auto | 0 | false |
| flex_start | 1 | false |
| center | 2 | false |
| flex_end | 3 | false |
| stretch | 4 | false |
| baseline | 5 | false |
| space_between | 6 | false |
| space_around | 7 | false |
| space_evenly | 8 | false |

### flexpanel_wrap

| Name | Value | Deprecated |
| --- | --- | --- |
| no_wrap | 0 | false |
| wrap | 1 | false |
| reverse | 2 | false |

### flexpanel_edge

| Name | Value | Deprecated |
| --- | --- | --- |
| left | 0 | false |
| top | 1 | false |
| right | 2 | false |
| bottom | 3 | false |
| start | 4 | false |
| _end | 5 | false |
| horizontal | 6 | false |
| vertical | 7 | false |
| all_edges | 8 | false |

### colspace

| Name | Value | Deprecated |
| --- | --- | --- |
| room | 0 | false |
| ui_view | 1 | false |
| ui_display | 2 | false |
| colspace_all | 3 | false |

## Дополнительные обозначения fnames

В исходном списке # обозначает константу, * — только чтение, @ — переменную экземпляра, & — устаревшее имя, $ и £ — варианты написания для США и Великобритании, % — свойство, ? — поле структуры, ^ — скрытие из автодополнения. Для одноимённых полей указан контекст.

| Контекст | Запись компилятора |
| --- | --- |
|  | argument_relative& |
|  | argument |
|  | argument0 |
|  | argument1 |
|  | argument2 |
|  | argument3 |
|  | argument4 |
|  | argument5 |
|  | argument6 |
|  | argument7 |
|  | argument8 |
|  | argument9 |
|  | argument10 |
|  | argument11 |
|  | argument12 |
|  | argument13 |
|  | argument14 |
|  | argument15 |
|  | argument_count |
|  | self# |
|  | other# |
|  | all# |
|  | noone# |
|  | global# |
|  | undefined# |
|  | pointer_invalid# |
|  | pointer_null# |
|  | path_action_stop# |
|  | path_action_restart# |
|  | path_action_continue# |
|  | path_action_reverse# |
|  | true# |
|  | false# |
|  | pi# |
|  | NaN# |
|  | infinity# |
|  | GM_build_date# |
|  | GM_version# |
|  | GM_runtime_type# |
|  | GM_runtime_version# |
|  | GM_project_filename# |
|  | GM_build_type# |
|  | GM_is_sandboxed# |
|  | _GMLINE_# |
|  | _GMFILE_# |
|  | _GMFUNCTION_# |
|  | timezone_local# |
|  | timezone_utc# |
|  | gamespeed_fps# |
|  | gamespeed_microseconds# |
|  | x@ |
|  | y@ |
|  | xprevious@ |
|  | yprevious@ |
|  | xstart@ |
|  | ystart@ |
|  | hspeed@ |
|  | vspeed@ |
|  | direction@ |
|  | speed@ |
|  | friction@ |
|  | gravity@ |
|  | gravity_direction@ |
|  | in_collision_tree@ |
|  | path_index*@ |
|  | path_position@ |
|  | path_positionprevious@ |
|  | path_speed@ |
|  | path_scale@ |
|  | path_orientation@ |
|  | path_endaction@ |
|  | object_index*@ |
|  | id*@ |
|  | solid@ |
|  | persistent@ |
|  | mask_index@ |
|  | instance_count*@ |
|  | instance_id*@ |
|  | room_speed |
|  | fps* |
|  | fps_real* |
|  | current_time* |
|  | current_year* |
|  | current_month* |
|  | current_day* |
|  | current_weekday* |
|  | current_hour* |
|  | current_minute* |
|  | current_second* |
|  | alarm[0..11]@ |
|  | timeline_index@ |
|  | timeline_position@ |
|  | timeline_speed@ |
|  | timeline_running@ |
|  | timeline_loop@ |
|  | room |
|  | room_first* |
|  | room_last* |
|  | room_width* |
|  | room_height* |
|  | room_caption& |
|  | room_persistent |
|  | score |
|  | lives |
|  | health |
|  | show_score& |
|  | show_lives& |
|  | show_health& |
|  | caption_score& |
|  | caption_lives& |
|  | caption_health& |
|  | event_type* |
|  | event_number* |
|  | event_object* |
|  | event_action* |
|  | ev_create# |
|  | ev_pre_create# |
|  | ev_destroy# |
|  | ev_step# |
|  | ev_alarm# |
|  | ev_keyboard# |
|  | ev_mouse# |
|  | ev_collision# |
|  | ev_other# |
|  | ev_draw# |
|  | ev_draw_begin# |
|  | ev_draw_end# |
|  | ev_draw_pre# |
|  | ev_draw_post# |
|  | ev_draw_normal# |
|  | ev_keypress# |
|  | ev_keyrelease# |
|  | ev_trigger# |
|  | ev_left_button# |
|  | ev_right_button# |
|  | ev_middle_button# |
|  | ev_no_button# |
|  | ev_left_press# |
|  | ev_right_press# |
|  | ev_middle_press# |
|  | ev_left_release# |
|  | ev_right_release# |
|  | ev_middle_release# |
|  | ev_mouse_enter# |
|  | ev_mouse_leave# |
|  | ev_mouse_wheel_up# |
|  | ev_mouse_wheel_down# |
|  | ev_global_left_button# |
|  | ev_global_right_button# |
|  | ev_global_middle_button# |
|  | ev_global_left_press# |
|  | ev_global_right_press# |
|  | ev_global_middle_press# |
|  | ev_global_left_release# |
|  | ev_global_right_release# |
|  | ev_global_middle_release# |
|  | ev_joystick1_left# |
|  | ev_joystick1_right# |
|  | ev_joystick1_up# |
|  | ev_joystick1_down# |
|  | ev_joystick1_button1# |
|  | ev_joystick1_button2# |
|  | ev_joystick1_button3# |
|  | ev_joystick1_button4# |
|  | ev_joystick1_button5# |
|  | ev_joystick1_button6# |
|  | ev_joystick1_button7# |
|  | ev_joystick1_button8# |
|  | ev_joystick2_left# |
|  | ev_joystick2_right# |
|  | ev_joystick2_up# |
|  | ev_joystick2_down# |
|  | ev_joystick2_button1# |
|  | ev_joystick2_button2# |
|  | ev_joystick2_button3# |
|  | ev_joystick2_button4# |
|  | ev_joystick2_button5# |
|  | ev_joystick2_button6# |
|  | ev_joystick2_button7# |
|  | ev_joystick2_button8# |
|  | ev_outside# |
|  | ev_boundary# |
|  | ev_game_start# |
|  | ev_game_end# |
|  | ev_room_start# |
|  | ev_room_end# |
|  | ev_no_more_lives# |
|  | ev_animation_end# |
|  | ev_end_of_path# |
|  | ev_no_more_health# |
|  | ev_close_button& |
|  | ev_user0# |
|  | ev_user1# |
|  | ev_user2# |
|  | ev_user3# |
|  | ev_user4# |
|  | ev_user5# |
|  | ev_user6# |
|  | ev_user7# |
|  | ev_user8# |
|  | ev_user9# |
|  | ev_user10# |
|  | ev_user11# |
|  | ev_user12# |
|  | ev_user13# |
|  | ev_user14# |
|  | ev_user15# |
|  | ev_outside_view0# |
|  | ev_outside_view1# |
|  | ev_outside_view2# |
|  | ev_outside_view3# |
|  | ev_outside_view4# |
|  | ev_outside_view5# |
|  | ev_outside_view6# |
|  | ev_outside_view7# |
|  | ev_boundary_view0# |
|  | ev_boundary_view1# |
|  | ev_boundary_view2# |
|  | ev_boundary_view3# |
|  | ev_boundary_view4# |
|  | ev_boundary_view5# |
|  | ev_boundary_view6# |
|  | ev_boundary_view7# |
|  | ev_animation_update# |
|  | ev_animation_event# |
|  | ev_web_image_load# |
|  | ev_web_sound_load# |
|  | ev_web_async# |
|  | ev_dialog_async# |
|  | ev_web_iap# |
|  | ev_web_cloud# |
|  | ev_web_networking# |
|  | ev_web_steam# |
|  | ev_social# |
|  | ev_push_notification# |
|  | ev_async_save_load# |
|  | ev_audio_recording# |
|  | ev_audio_playback# |
|  | ev_audio_playback_ended# |
|  | ev_system_event# |
|  | ev_broadcast_message# |
|  | ev_step_normal# |
|  | ev_step_begin# |
|  | ev_step_end# |
|  | ev_gui# |
|  | ev_gui_begin# |
|  | ev_gui_end# |
|  | ev_cleanup# |
|  | ev_gesture# |
|  | ev_gesture_tap# |
|  | ev_gesture_double_tap# |
|  | ev_gesture_drag_start# |
|  | ev_gesture_dragging# |
|  | ev_gesture_drag_end# |
|  | ev_gesture_flick# |
|  | ev_gesture_pinch_start# |
|  | ev_gesture_pinch_in# |
|  | ev_gesture_pinch_out# |
|  | ev_gesture_pinch_end# |
|  | ev_gesture_rotate_start# |
|  | ev_gesture_rotating# |
|  | ev_gesture_rotate_end# |
|  | ev_global_gesture_tap# |
|  | ev_global_gesture_double_tap# |
|  | ev_global_gesture_drag_start# |
|  | ev_global_gesture_dragging# |
|  | ev_global_gesture_drag_end# |
|  | ev_global_gesture_flick# |
|  | ev_global_gesture_pinch_start# |
|  | ev_global_gesture_pinch_in# |
|  | ev_global_gesture_pinch_out# |
|  | ev_global_gesture_pinch_end# |
|  | ev_global_gesture_rotate_start# |
|  | ev_global_gesture_rotating# |
|  | ev_global_gesture_rotate_end# |
|  | ev_async_web_image_load# |
|  | ev_async_web# |
|  | ev_async_dialog# |
|  | ev_async_web_iap# |
|  | ev_async_web_cloud# |
|  | ev_async_web_networking# |
|  | ev_async_web_steam# |
|  | ev_async_social# |
|  | ev_async_push_notification# |
|  | ev_async_audio_recording# |
|  | ev_async_audio_playback# |
|  | ev_async_audio_playback_ended# |
|  | ev_async_system_event# |
|  | application_surface* |
|  | gamemaker_pro& |
|  | gamemaker_registered& |
|  | gamemaker_version& |
|  | error_occurred& |
|  | error_last& |
|  | debug_mode |
|  | debug_input_filter_keyboard# |
|  | debug_input_filter_mouse# |
|  | debug_input_filter_touch# |
|  | font_texture_page_size |
|  | keyboard_key |
|  | keyboard_lastkey |
|  | keyboard_lastchar |
|  | keyboard_string |
|  | vk_nokey# |
|  | vk_anykey# |
|  | vk_enter# |
|  | vk_return# |
|  | vk_shift# |
|  | vk_control# |
|  | vk_alt# |
|  | vk_escape# |
|  | vk_space# |
|  | vk_backspace# |
|  | vk_tab# |
|  | vk_pause# |
|  | vk_printscreen# |
|  | vk_left# |
|  | vk_right# |
|  | vk_up# |
|  | vk_down# |
|  | vk_home# |
|  | vk_end# |
|  | vk_delete# |
|  | vk_insert# |
|  | vk_pageup# |
|  | vk_pagedown# |
|  | vk_f1# |
|  | vk_f2# |
|  | vk_f3# |
|  | vk_f4# |
|  | vk_f5# |
|  | vk_f6# |
|  | vk_f7# |
|  | vk_f8# |
|  | vk_f9# |
|  | vk_f10# |
|  | vk_f11# |
|  | vk_f12# |
|  | vk_numpad0# |
|  | vk_numpad1# |
|  | vk_numpad2# |
|  | vk_numpad3# |
|  | vk_numpad4# |
|  | vk_numpad5# |
|  | vk_numpad6# |
|  | vk_numpad7# |
|  | vk_numpad8# |
|  | vk_numpad9# |
|  | vk_divide# |
|  | vk_multiply# |
|  | vk_subtract# |
|  | vk_add# |
|  | vk_decimal# |
|  | vk_lshift# |
|  | vk_lcontrol# |
|  | vk_lalt# |
|  | vk_rshift# |
|  | vk_rcontrol# |
|  | vk_ralt# |
|  | mouse_x* |
|  | mouse_y* |
|  | mouse_button |
|  | mouse_lastbutton |
|  | mb_any# |
|  | mb_none# |
|  | mb_left# |
|  | mb_right# |
|  | mb_middle# |
|  | mb_side1# |
|  | mb_side2# |
|  | cursor_sprite |
|  | visible@ |
|  | sprite_index@ |
|  | sprite_width*@ |
|  | sprite_height*@ |
|  | sprite_xoffset*@ |
|  | sprite_yoffset*@ |
|  | image_number*@ |
|  | image_index@ |
|  | image_speed@ |
|  | depth@ |
|  | image_xscale@ |
|  | image_yscale@ |
|  | image_angle@ |
|  | image_alpha@ |
|  | image_blend@ |
|  | bbox_left*@ |
|  | bbox_right*@ |
|  | bbox_top*@ |
|  | bbox_bottom*@ |
|  | collision_space*@ |
|  | bboxmode_automatic# |
|  | bboxmode_fullimage# |
|  | bboxmode_manual# |
|  | bboxkind_precise# |
|  | bboxkind_rectangular# |
|  | bboxkind_ellipse# |
|  | bboxkind_diamond# |
|  | bboxkind_spine# |
|  | message*@ |
|  | longMessage*@ |
|  | script*@ |
|  | stacktrace*@ |
|  | layer@ |
|  | on_ui_layer@ |
|  | in_sequence@ |
|  | sequence_instance@ |
|  | drawn_by_sequence@ |
|  | background_colour£ |
|  | background_showcolour£ |
|  | background_color$ |
|  | background_showcolor$ |
|  | c_aqua# |
|  | c_black# |
|  | c_blue# |
|  | c_dkgray# |
|  | c_dkgrey# |
|  | c_fuchsia# |
|  | c_gray# |
|  | c_grey# |
|  | c_green# |
|  | c_lime# |
|  | c_ltgray# |
|  | c_ltgrey# |
|  | c_maroon# |
|  | c_navy# |
|  | c_olive# |
|  | c_purple# |
|  | c_red# |
|  | c_silver# |
|  | c_teal# |
|  | c_white# |
|  | c_yellow# |
|  | c_orange# |
|  | fa_left# |
|  | fa_center# |
|  | fa_right# |
|  | fa_top# |
|  | fa_middle# |
|  | fa_bottom# |
|  | pr_pointlist# |
|  | pr_linelist# |
|  | pr_linestrip# |
|  | pr_trianglelist# |
|  | pr_trianglestrip# |
|  | pr_trianglefan# |
|  | bm_complex& |
|  | bm_normal# |
|  | bm_add# |
|  | bm_max# |
|  | bm_subtract# |
|  | bm_min# |
|  | bm_reverse_subtract# |
|  | bm_zero# |
|  | bm_one# |
|  | bm_src_colour#£ |
|  | bm_inv_src_colour#£ |
|  | bm_src_color#$ |
|  | bm_inv_src_color#$ |
|  | bm_src_alpha# |
|  | bm_inv_src_alpha# |
|  | bm_dest_alpha# |
|  | bm_inv_dest_alpha# |
|  | bm_dest_colour#£ |
|  | bm_inv_dest_colour#£ |
|  | bm_dest_color#$ |
|  | bm_inv_dest_color#$ |
|  | bm_src_alpha_sat# |
|  | bm_eq_add# |
|  | bm_eq_max# |
|  | bm_eq_subtract# |
|  | bm_eq_min# |
|  | bm_eq_reverse_subtract# |
|  | tf_point# |
|  | tf_linear# |
|  | tf_anisotropic# |
|  | mip_off# |
|  | mip_on# |
|  | mip_markedonly# |
|  | audio_falloff_none# |
|  | audio_falloff_inverse_distance# |
|  | audio_falloff_inverse_distance_clamped# |
|  | audio_falloff_inverse_distance_scaled# |
|  | audio_falloff_linear_distance# |
|  | audio_falloff_linear_distance_clamped# |
|  | audio_falloff_exponent_distance# |
|  | audio_falloff_exponent_distance_clamped# |
|  | audio_falloff_exponent_distance_scaled# |
|  | audio_old_system#& |
|  | audio_new_system#& |
|  | audio_mono# |
|  | audio_stereo# |
|  | audio_3d# |
|  | surface_rgba8unorm# |
|  | surface_r16float# |
|  | surface_r32float# |
|  | surface_rgba4unorm# |
|  | surface_r8unorm# |
|  | surface_rg8unorm# |
|  | surface_rgba16float# |
|  | surface_rgba32float# |
|  | video_format_rgba# |
|  | video_format_yuv# |
|  | video_status_closed# |
|  | video_status_preparing# |
|  | video_status_playing# |
|  | video_status_paused# |
|  | cr_default# |
|  | cr_none# |
|  | cr_arrow# |
|  | cr_cross# |
|  | cr_beam# |
|  | cr_size_nesw# |
|  | cr_size_ns# |
|  | cr_size_nwse# |
|  | cr_size_we# |
|  | cr_uparrow# |
|  | cr_hourglass# |
|  | cr_drag# |
|  | cr_appstart# |
|  | cr_handpoint# |
|  | cr_size_all# |
|  | view_enabled |
|  | view_current* |
|  | view_visible[0..7] |
|  | view_xview[0..7]& |
|  | view_yview[0..7]& |
|  | view_wview[0..7]& |
|  | view_hview[0..7]& |
|  | view_xport[0..7] |
|  | view_yport[0..7] |
|  | view_wport[0..7] |
|  | view_hport[0..7] |
|  | view_angle[0..7]& |
|  | view_hborder[0..7]& |
|  | view_vborder[0..7]& |
|  | view_hspeed[0..7]& |
|  | view_vspeed[0..7]& |
|  | view_object[0..7]& |
|  | view_surface_id[0..7] |
|  | view_camera[0..7] |
|  | spritespeed_framespersecond# |
|  | spritespeed_framespergameframe# |
|  | sprite_add_ext_error_unknown# |
|  | sprite_add_ext_error_cancelled# |
|  | sprite_add_ext_error_spritenotfound# |
|  | sprite_add_ext_error_loadfailed# |
|  | sprite_add_ext_error_decompressfailed# |
|  | sprite_add_ext_error_setupfailed# |
|  | asset_object# |
|  | asset_unknown# |
|  | asset_sprite# |
|  | asset_sound# |
|  | asset_room# |
|  | asset_path# |
|  | asset_script# |
|  | asset_font# |
|  | asset_timeline# |
|  | asset_tiles# |
|  | asset_shader# |
|  | asset_sequence# |
|  | asset_animationcurve# |
|  | asset_particlesystem# |
|  | fa_none# |
|  | fa_readonly# |
|  | fa_hidden# |
|  | fa_sysfile# |
|  | fa_volumeid# |
|  | fa_directory# |
|  | fa_archive# |
|  | game_id* |
|  | game_display_name* |
|  | game_project_name* |
|  | game_save_id* |
|  | working_directory* |
|  | temp_directory* |
|  | cache_directory* |
|  | program_directory* |
|  | ds_type_map# |
|  | ds_type_list# |
|  | ds_type_stack# |
|  | ds_type_queue# |
|  | ds_type_grid# |
|  | ds_type_priority# |
|  | ef_explosion# |
|  | ef_ring# |
|  | ef_ellipse# |
|  | ef_firework# |
|  | ef_smoke# |
|  | ef_smokeup# |
|  | ef_star# |
|  | ef_spark# |
|  | ef_flare# |
|  | ef_cloud# |
|  | ef_rain# |
|  | ef_snow# |
|  | pt_shape_pixel# |
|  | pt_shape_disk# |
|  | pt_shape_square# |
|  | pt_shape_line# |
|  | pt_shape_star# |
|  | pt_shape_circle# |
|  | pt_shape_ring# |
|  | pt_shape_sphere# |
|  | pt_shape_flare# |
|  | pt_shape_spark# |
|  | pt_shape_explosion# |
|  | pt_shape_cloud# |
|  | pt_shape_smoke# |
|  | pt_shape_snow# |
|  | ps_distr_linear# |
|  | ps_distr_gaussian# |
|  | ps_distr_invgaussian# |
|  | ps_shape_rectangle# |
|  | ps_shape_ellipse# |
|  | ps_shape_diamond# |
|  | ps_shape_line# |
|  | ps_mode_stream# |
|  | ps_mode_burst# |
|  | ty_real# |
|  | ty_string# |
|  | dll_cdecl# |
|  | dll_stdcall# |
|  | matrix_view# |
|  | matrix_projection# |
|  | matrix_world# |
|  | os_win32#& |
|  | os_windows# |
|  | os_macosx# |
|  | os_ios# |
|  | os_android# |
|  | os_linux# |
|  | os_unknown# |
|  | os_winphone#& |
|  | os_win8native#& |
|  | os_psvita#& |
|  | os_ps4# |
|  | os_xboxone#& |
|  | os_ps3#& |
|  | os_uwp#& |
|  | os_tvos# |
|  | os_switch# |
|  | os_ps5# |
|  | os_xboxseriesxs# |
|  | os_gdk# |
|  | os_operagx# |
|  | os_gxgames# |
|  | os_switch2# |
|  | browser_not_a_browser# |
|  | browser_unknown# |
|  | browser_ie# |
|  | browser_firefox# |
|  | browser_chrome# |
|  | browser_safari# |
|  | browser_safari_mobile# |
|  | browser_opera# |
|  | browser_tizen# |
|  | browser_edge# |
|  | browser_windows_store# |
|  | browser_ie_mobile# |
|  | browser_width* |
|  | browser_height* |
|  | device_ios_unknown# |
|  | device_ios_iphone# |
|  | device_ios_iphone_retina# |
|  | device_ios_ipad# |
|  | device_ios_ipad_retina# |
|  | device_ios_iphone5# |
|  | device_ios_iphone6# |
|  | device_ios_iphone6plus# |
|  | device_emulator# |
|  | device_tablet# |
|  | display_landscape# |
|  | display_landscape_flipped# |
|  | display_portrait# |
|  | display_portrait_flipped# |
|  | os_type* |
|  | os_device* |
|  | os_browser* |
|  | os_version* |
|  | display_aa* |
|  | async_load* |
|  | delta_time* |
|  | webgl_enabled* |
|  | event_data* |
|  | tm_sleep# |
|  | tm_countvsyncs# |
|  | tm_systemtiming# |
|  | tm_countvsyncs_winalt# |
|  | of_challenge_win# |
|  | of_challenge_lose# |
|  | of_challenge_tie# |
|  | leaderboard_type_number# |
|  | leaderboard_type_time_mins_secs# |
|  | cmpfunc_never# |
|  | cmpfunc_less# |
|  | cmpfunc_equal# |
|  | cmpfunc_lessequal# |
|  | cmpfunc_greater# |
|  | cmpfunc_notequal# |
|  | cmpfunc_greaterequal# |
|  | cmpfunc_always# |
|  | stencilop_keep# |
|  | stencilop_zero# |
|  | stencilop_replace# |
|  | stencilop_incr_wrap# |
|  | stencilop_decr_wrap# |
|  | stencilop_invert# |
|  | stencilop_incr# |
|  | stencilop_decr# |
|  | cull_noculling# |
|  | cull_clockwise# |
|  | cull_counterclockwise# |
|  | lighttype_dir# |
|  | lighttype_point# |
|  | iap_data* |
|  | iap_ev_storeload# |
|  | iap_ev_product# |
|  | iap_ev_purchase# |
|  | iap_ev_consume# |
|  | iap_ev_restore# |
|  | iap_storeload_ok# |
|  | iap_storeload_failed# |
|  | iap_status_uninitialised# |
|  | iap_status_unavailable# |
|  | iap_status_loading# |
|  | iap_status_available# |
|  | iap_status_processing# |
|  | iap_status_restoring# |
|  | iap_failed# |
|  | iap_unavailable# |
|  | iap_available# |
|  | iap_purchased# |
|  | iap_canceled# |
|  | iap_refunded# |
|  | phy_rotation@ |
|  | phy_position_x@ |
|  | phy_position_y@ |
|  | phy_angular_velocity@ |
|  | phy_linear_velocity_x@ |
|  | phy_linear_velocity_y@ |
|  | phy_speed_x@ |
|  | phy_speed_y@ |
|  | phy_speed*@ |
|  | phy_angular_damping@ |
|  | phy_linear_damping@ |
|  | phy_bullet@ |
|  | phy_fixed_rotation@ |
|  | phy_active@ |
|  | phy_mass*@ |
|  | phy_inertia*@ |
|  | phy_com_x*@ |
|  | phy_com_y*@ |
|  | phy_dynamic*@ |
|  | phy_kinematic*@ |
|  | phy_sleeping*@ |
|  | phy_collision_points*@ |
|  | phy_collision_x*@ |
|  | phy_collision_y*@ |
|  | phy_col_normal_x*@ |
|  | phy_col_normal_y*@ |
|  | phy_position_xprevious*@ |
|  | phy_position_yprevious*@ |
|  | phy_joint_anchor_1_x# |
|  | phy_joint_anchor_1_y# |
|  | phy_joint_anchor_2_x# |
|  | phy_joint_anchor_2_y# |
|  | phy_joint_reaction_force_x# |
|  | phy_joint_reaction_force_y# |
|  | phy_joint_reaction_torque# |
|  | phy_joint_motor_speed# |
|  | phy_joint_angle# |
|  | phy_joint_motor_torque# |
|  | phy_joint_max_motor_torque# |
|  | phy_joint_translation# |
|  | phy_joint_speed# |
|  | phy_joint_motor_force# |
|  | phy_joint_max_motor_force# |
|  | phy_joint_length_1# |
|  | phy_joint_length_2# |
|  | phy_joint_damping_ratio# |
|  | phy_joint_frequency# |
|  | phy_joint_lower_angle_limit# |
|  | phy_joint_upper_angle_limit# |
|  | phy_joint_angle_limits# |
|  | phy_joint_max_length# |
|  | phy_joint_max_torque# |
|  | phy_joint_max_force# |
|  | phy_debug_render_aabb# |
|  | phy_debug_render_collision_pairs# |
|  | phy_debug_render_coms# |
|  | phy_debug_render_core_shapes# |
|  | phy_debug_render_joints# |
|  | phy_debug_render_obb# |
|  | phy_debug_render_shapes# |
|  | phy_particle_flag_water# |
|  | phy_particle_flag_zombie# |
|  | phy_particle_flag_wall# |
|  | phy_particle_flag_spring# |
|  | phy_particle_flag_elastic# |
|  | phy_particle_flag_viscous# |
|  | phy_particle_flag_powder# |
|  | phy_particle_flag_tensile# |
|  | phy_particle_flag_colourmixing#£ |
|  | phy_particle_flag_colormixing#$ |
|  | phy_particle_group_flag_solid# |
|  | phy_particle_group_flag_rigid# |
|  | phy_particle_data_flag_typeflags# |
|  | phy_particle_data_flag_position# |
|  | phy_particle_data_flag_velocity# |
|  | phy_particle_data_flag_colour#£ |
|  | phy_particle_data_flag_color#$ |
|  | phy_particle_data_flag_category# |
|  | achievement_our_info& |
|  | achievement_friends_info& |
|  | achievement_leaderboard_info& |
|  | achievement_achievement_info& |
|  | achievement_filter_all_players& |
|  | achievement_filter_friends_only& |
|  | achievement_filter_favorites_only& |
|  | achievement_type_achievement_challenge& |
|  | achievement_type_score_challenge& |
|  | achievement_pic_loaded& |
|  | achievement_show_ui& |
|  | achievement_show_profile& |
|  | achievement_show_leaderboard& |
|  | achievement_show_achievement& |
|  | achievement_show_bank& |
|  | achievement_show_friend_picker& |
|  | achievement_show_purchase_prompt& |
|  | network_socket_tcp# |
|  | network_socket_udp# |
|  | network_socket_ws# |
|  | network_socket_wss# |
|  | network_socket_bluetooth# |
|  | network_type_connect# |
|  | network_type_disconnect# |
|  | network_type_data# |
|  | network_type_non_blocking_connect# |
|  | network_type_up# |
|  | network_type_up_failed# |
|  | network_type_down# |
|  | network_send_binary# |
|  | network_send_text# |
|  | network_config_connect_timeout# |
|  | network_config_use_non_blocking_socket# |
|  | network_config_enable_reliable_udp# |
|  | network_config_disable_reliable_udp# |
|  | network_config_avoid_time_wait# |
|  | network_config_websocket_protocol# |
|  | network_config_enable_multicast# |
|  | network_config_disable_multicast# |
|  | network_config_message_size_limit# |
|  | network_connect_none# |
|  | network_connect_blocking# |
|  | network_connect_nonblocking# |
|  | network_connect_active# |
|  | network_connect_passive# |
|  | buffer_fixed# |
|  | buffer_grow# |
|  | buffer_wrap# |
|  | buffer_fast# |
|  | buffer_vbuffer# |
|  | buffer_u8# |
|  | buffer_s8# |
|  | buffer_u16# |
|  | buffer_s16# |
|  | buffer_u32# |
|  | buffer_s32# |
|  | buffer_u64# |
|  | buffer_f16# |
|  | buffer_f32# |
|  | buffer_f64# |
|  | buffer_bool# |
|  | buffer_text# |
|  | buffer_string# |
|  | buffer_surface_copy& |
|  | buffer_seek_start# |
|  | buffer_seek_relative# |
|  | buffer_seek_end# |
|  | buffer_error_general# |
|  | buffer_error_out_of_space# |
|  | buffer_error_invalid_type# |
|  | text_type& |
|  | button_type& |
|  | input_type& |
|  | ANSI_CHARSET& |
|  | DEFAULT_CHARSET& |
|  | EASTEUROPE_CHARSET& |
|  | RUSSIAN_CHARSET& |
|  | SYMBOL_CHARSET& |
|  | SHIFTJIS_CHARSET& |
|  | HANGEUL_CHARSET& |
|  | GB2312_CHARSET& |
|  | CHINESEBIG5_CHARSET& |
|  | JOHAB_CHARSET& |
|  | HEBREW_CHARSET& |
|  | ARABIC_CHARSET& |
|  | GREEK_CHARSET& |
|  | TURKISH_CHARSET& |
|  | VIETNAMESE_CHARSET& |
|  | THAI_CHARSET& |
|  | MAC_CHARSET& |
|  | BALTIC_CHARSET& |
|  | OEM_CHARSET& |
|  | gp_face1# |
|  | gp_face2# |
|  | gp_face3# |
|  | gp_face4# |
|  | gp_shoulderl# |
|  | gp_shoulderr# |
|  | gp_shoulderlb# |
|  | gp_shoulderrb# |
|  | gp_select# |
|  | gp_start# |
|  | gp_stickl# |
|  | gp_stickr# |
|  | gp_padu# |
|  | gp_padd# |
|  | gp_padl# |
|  | gp_padr# |
|  | gp_axislh# |
|  | gp_axislv# |
|  | gp_axisrh# |
|  | gp_axisrv# |
|  | gp_axis_acceleration_x# |
|  | gp_axis_acceleration_y# |
|  | gp_axis_acceleration_z# |
|  | gp_axis_angular_velocity_x# |
|  | gp_axis_angular_velocity_y# |
|  | gp_axis_angular_velocity_z# |
|  | gp_axis_orientation_x# |
|  | gp_axis_orientation_y# |
|  | gp_axis_orientation_z# |
|  | gp_axis_orientation_w# |
|  | gp_home# |
|  | gp_extra1# |
|  | gp_extra2# |
|  | gp_extra3# |
|  | gp_extra4# |
|  | gp_paddler# |
|  | gp_paddlel# |
|  | gp_paddlerb# |
|  | gp_paddlelb# |
|  | gp_touchpadbutton# |
|  | gp_extra5# |
|  | gp_extra6# |
|  | vertex_usage_position# |
|  | vertex_usage_colour#£ |
|  | vertex_usage_color#$ |
|  | vertex_usage_normal# |
|  | vertex_usage_texcoord# |
|  | vertex_usage_textcoord#& |
|  | vertex_usage_blendweight# |
|  | vertex_usage_blendindices# |
|  | vertex_usage_psize# |
|  | vertex_usage_tangent# |
|  | vertex_usage_binormal# |
|  | vertex_usage_fog# |
|  | vertex_usage_depth# |
|  | vertex_usage_sample# |
|  | vertex_type_float1# |
|  | vertex_type_float2# |
|  | vertex_type_float3# |
|  | vertex_type_float4# |
|  | vertex_type_colour#£ |
|  | vertex_type_color#$ |
|  | vertex_type_ubyte4# |
|  | layerelementtype_undefined# |
|  | layerelementtype_background# |
|  | layerelementtype_instance# |
|  | layerelementtype_oldtilemap# |
|  | layerelementtype_sprite# |
|  | layerelementtype_tilemap# |
|  | layerelementtype_particlesystem# |
|  | layerelementtype_tile# |
|  | layerelementtype_sequence# |
|  | layerelementtype_text# |
|  | layer_type_unknown# |
|  | layer_type_room# |
|  | layer_type_ui_viewports# |
|  | layer_type_ui_display# |
|  | tile_rotate# |
|  | tile_flip# |
|  | tile_mirror# |
|  | tile_index_mask# |
|  | kbv_type_default# |
|  | kbv_type_ascii# |
|  | kbv_type_url# |
|  | kbv_type_email# |
|  | kbv_type_numbers# |
|  | kbv_type_phone# |
|  | kbv_type_phone_name# |
|  | kbv_returnkey_default# |
|  | kbv_returnkey_go# |
|  | kbv_returnkey_google# |
|  | kbv_returnkey_join# |
|  | kbv_returnkey_next# |
|  | kbv_returnkey_route# |
|  | kbv_returnkey_search# |
|  | kbv_returnkey_send# |
|  | kbv_returnkey_yahoo# |
|  | kbv_returnkey_done# |
|  | kbv_returnkey_continue# |
|  | kbv_returnkey_emergency# |
|  | kbv_autocapitalize_none# |
|  | kbv_autocapitalize_words# |
|  | kbv_autocapitalize_sentences# |
|  | kbv_autocapitalize_characters# |
|  | os_permission_denied_dont_request# |
|  | os_permission_denied# |
|  | os_permission_granted# |
|  | nineslice_left# |
|  | nineslice_top# |
|  | nineslice_right# |
|  | nineslice_bottom# |
|  | nineslice_centre# |
|  | nineslice_center# |
|  | nineslice_stretch# |
|  | nineslice_repeat# |
|  | nineslice_mirror# |
|  | nineslice_blank# |
|  | nineslice_hide# |
|  | texturegroup_status_unloaded# |
|  | texturegroup_status_loading# |
|  | texturegroup_status_loaded# |
|  | texturegroup_status_fetched# |
|  | textalign_left# |
|  | textalign_center# |
|  | textalign_right# |
|  | textalign_justify# |
|  | textalign_top# |
|  | textalign_middle# |
|  | textalign_bottom# |
|  | origin_topleft# |
|  | origin_topcentre# |
|  | origin_topright# |
|  | origin_middleleft# |
|  | origin_middlecentre# |
|  | origin_middleright# |
|  | origin_bottomleft# |
|  | origin_bottomcentre# |
|  | origin_bottomright# |
|  | textwrap_default# |
|  | textwrap_splitwords# |
| SequenceInstance | sequence? |
| SequenceInstance | headPosition? |
| SequenceInstance | headDirection? |
| SequenceInstance | speedScale? |
| SequenceInstance | volume? |
| SequenceInstance | paused? |
| SequenceInstance | finished? |
| SequenceInstance | activeTracks? |
| SequenceInstance | elementID? |
| Sequence | name? |
| Sequence | loopmode? |
| Sequence | playbackSpeed? |
| Sequence | playbackSpeedType? |
| Sequence | length? |
| Sequence | volume? |
| Sequence | xorigin? |
| Sequence | yorigin? |
| Sequence | tracks? |
| Sequence | messageEventKeyframes? |
| Sequence | momentKeyframes? |
| Sequence | event_create? |
| Sequence | event_destroy? |
| Sequence | event_clean_up? |
| Sequence | event_step? |
| Sequence | event_step_begin? |
| Sequence | event_step_end? |
| Sequence | event_async_system? |
| Sequence | event_broadcast_message? |
| Track | name? |
| Track | type? |
| Track | subType? |
| Track | traits? |
| Track | tracks? |
| Track | interpolation? |
| Track | enabled? |
| Track | visible? |
| Track | linked? |
| Track | linkedTrack? |
| Track | keyframes? |
| Keyframe | frame? |
| Keyframe | length? |
| Keyframe | stretch? |
| Keyframe | disabled? |
| Keyframe | channels? |
| KeyChannel | channel? |
| GraphicTrack | spriteIndex? |
| SequenceTrack | sequence? |
| AudioTrack | soundIndex? |
| AudioTrack | emitterIndex? |
| AudioTrack | playbackMode? |
| SpriteTrack | imageIndex? |
| BoolTrack | value? |
| StringTrack | value? |
| ColourTrack | colour?ColourTrack |
| ColorTrack | color?$ |
| RealTrack | value? |
| RealTrack | curve? |
| InstanceTrack | objectIndex? |
| TextTrack | text? |
| TextTrack | wrap? |
| TextTrack | alignmentV? |
| TextTrack | alignmentH? |
| TextTrack | effectsEnabled? |
| TextTrack | glowEnabled? |
| TextTrack | outlineEnabled? |
| TextTrack | dropShadowEnabled? |
| MessageEvent | events? |
| Moment | event? |
| AnimCurve | name? |
| AnimCurve | graphType? |
| AnimCurve | channels? |
| AnimCurveChannel | type? |
| AnimCurveChannel | iterations? |
| AnimCurveChannel | points? |
| AnimCurvePoint | posx? |
| AnimCurvePoint | value? |
| TrackEvalNode | activeTracks? |
| TrackEvalNode | matrix? |
| TrackEvalNode | posx? |
| TrackEvalNode | posy? |
| TrackEvalNode | rotation? |
| TrackEvalNode | scalex? |
| TrackEvalNode | scaley? |
| TrackEvalNode | xorigin? |
| TrackEvalNode | yorigin? |
| TrackEvalNode | gain? |
| TrackEvalNode | pitch? |
| TrackEvalNode | falloffRef? |
| TrackEvalNode | falloffMax? |
| TrackEvalNode | falloffFactor? |
| TrackEvalNode | width? |
| TrackEvalNode | height? |
| TrackEvalNode | imageindex? |
| TrackEvalNode | imagespeed? |
| TrackEvalNode | colormultiply?$ |
| TrackEvalNode | colourmultiply?£ |
| TrackEvalNode | coloradd?$ |
| TrackEvalNode | colouradd?£ |
| TrackEvalNode | spriteIndex? |
| TrackEvalNode | emitterIndex? |
| TrackEvalNode | soundIndex? |
| TrackEvalNode | instanceID? |
| TrackEvalNode | sequenceID? |
| TrackEvalNode | sequence? |
| TrackEvalNode | frameSizeX? |
| TrackEvalNode | frameSizeY? |
| TrackEvalNode | characterSpacing? |
| TrackEvalNode | lineSpacing? |
| TrackEvalNode | paragraphSpacing? |
| TrackEvalNode | thickness? |
| TrackEvalNode | coreColor?$ |
| TrackEvalNode | coreColour?£ |
| TrackEvalNode | glowStart? |
| TrackEvalNode | glowEnd? |
| TrackEvalNode | glowColor?$ |
| TrackEvalNode | glowColour?£ |
| TrackEvalNode | outlineDist? |
| TrackEvalNode | outlineColor?$ |
| TrackEvalNode | outlineColour?£ |
| TrackEvalNode | shadowSoftness? |
| TrackEvalNode | shadowOffsetX? |
| TrackEvalNode | shadowOffsetY? |
| TrackEvalNode | shadowColor?$ |
| TrackEvalNode | shadowColour?£ |
| TrackEvalNode | effectsEnabled? |
| TrackEvalNode | glowEnabled? |
| TrackEvalNode | outlineEnabled? |
| TrackEvalNode | dropShadowEnabled? |
| TrackEvalNode | track? |
| TrackEvalNode | parent? |
|  | seqtracktype_graphic# |
|  | seqtracktype_audio# |
|  | seqtracktype_real# |
|  | seqtracktype_color# |
|  | seqtracktype_colour# |
|  | seqtracktype_bool# |
|  | seqtracktype_string# |
|  | seqtracktype_sequence# |
|  | seqtracktype_clipmask# |
|  | seqtracktype_clipmask_mask# |
|  | seqtracktype_clipmask_subject# |
|  | seqtracktype_group# |
|  | seqtracktype_empty# |
|  | seqtracktype_spriteframes# |
|  | seqtracktype_instance# |
|  | seqtracktype_message# |
|  | seqtracktype_moment# |
|  | seqtracktype_text# |
|  | seqtracktype_particlesystem# |
|  | seqtracktype_audioeffect# |
|  | seqplay_oneshot# |
|  | seqplay_loop# |
|  | seqplay_pingpong# |
|  | seqdir_right# |
|  | seqdir_left# |
|  | seqinterpolation_assign# |
|  | seqinterpolation_lerp# |
|  | seqaudiokey_loop# |
|  | seqaudiokey_oneshot# |
|  | seqtextkey_left# |
|  | seqtextkey_center# |
|  | seqtextkey_right# |
|  | seqtextkey_justify# |
|  | seqtextkey_top# |
|  | seqtextkey_middle# |
|  | seqtextkey_bottom# |
|  | animcurvetype_linear# |
|  | animcurvetype_catmullrom# |
|  | animcurvetype_bezier# |
| GCStats | objects_touched? |
| GCStats | objects_collected? |
| GCStats | traversal_time? |
| GCStats | collection_time? |
| GCStats | gc_frame? |
| GCStats | generation_collected? |
| GCStats | num_generations? |
| GCStats | num_objects_in_generation? |
| WeakRef | ref? |
|  | time_source_global# |
|  | time_source_game# |
|  | time_source_units_seconds# |
|  | time_source_units_frames# |
|  | time_source_expire_nearest# |
|  | time_source_expire_after# |
|  | time_source_state_initial# |
|  | time_source_state_active# |
|  | time_source_state_paused# |
|  | time_source_state_stopped# |
|  | wallpaper_config^rollback |
|  | wallpaper_subscription_data^live_wallpaper_subscription |
|  | audio_bus_main# |
| AudioBus | bypass? |
| AudioBus | gain? |
| AudioBus | effects? |
| AudioEffect | attack? |
| AudioEffect | bypass? |
| AudioEffect | cutoff? |
| AudioEffect | damp? |
| AudioEffect | eq1?#* |
| AudioEffect | eq2?#* |
| AudioEffect | eq3?#* |
| AudioEffect | eq4?#* |
| AudioEffect | factor? |
| AudioEffect | feedback? |
| AudioEffect | freq? |
| AudioEffect | gain? |
| AudioEffect | hicut?#* |
| AudioEffect | hishelf?#* |
| AudioEffect | ingain? |
| AudioEffect | intensity? |
| AudioEffect | locut?#* |
| AudioEffect | loshelf?#* |
| AudioEffect | mix? |
| AudioEffect | offset? |
| AudioEffect | outgain? |
| AudioEffect | q? |
| AudioEffect | rate? |
| AudioEffect | ratio? |
| AudioEffect | release? |
| AudioEffect | resolution? |
| AudioEffect | shape? |
| AudioEffect | size? |
| AudioEffect | threshold? |
| AudioEffect | time? |
| AudioEffect | type?#* |
|  | AudioEffectType#* |
| AudioEffectType | Bitcrusher?#* |
| AudioEffectType | Delay?#* |
| AudioEffectType | Gain?#* |
| AudioEffectType | HPF2?#* |
| AudioEffectType | LPF2?#* |
| AudioEffectType | Reverb1?#* |
| AudioEffectType | Tremolo?#* |
| AudioEffectType | PeakEQ?#* |
| AudioEffectType | HiShelf?#* |
| AudioEffectType | LoShelf?#* |
| AudioEffectType | EQ?#* |
| AudioEffectType | Compressor?#* |
|  | AudioLFOType#* |
| AudioLFOType | InvSawtooth?#* |
| AudioLFOType | Sawtooth?#* |
| AudioLFOType | Sine?#* |
| AudioLFOType | Square?#* |
| AudioLFOType | Triangle?#* |
|  | flexpanel_unit#* |
| flexpanel_unit | point?#* |
| flexpanel_unit | percent?#* |
| flexpanel_unit | auto?#* |
|  | flexpanel_position_type#* |
| flexpanel_position_type | static?#* |
| flexpanel_position_type | relative?#* |
| flexpanel_position_type | absolute?#* |
|  | flexpanel_justify#* |
| flexpanel_justify | start?#* |
| flexpanel_justify | center?#* |
| flexpanel_justify | flex_end?#* |
| flexpanel_justify | space_between?#* |
| flexpanel_justify | space_around?#* |
| flexpanel_justify | space_evenly?#* |
|  | flexpanel_direction#* |
| flexpanel_direction | inherit?#* |
| flexpanel_direction | LTR?#* |
| flexpanel_direction | RTL?#* |
|  | flexpanel_gutter#* |
| flexpanel_gutter | column?#* |
| flexpanel_gutter | row?#* |
| flexpanel_gutter | all_gutters?#* |
|  | flexpanel_display#* |
| flexpanel_display | flex?#* |
| flexpanel_display | none?#* |
|  | flexpanel_flex_direction#* |
| flexpanel_flex_direction | column?#* |
| flexpanel_flex_direction | column_reverse?#* |
| flexpanel_flex_direction | row?#* |
| flexpanel_flex_direction | row_reverse?#* |
|  | flexpanel_align#* |
| flexpanel_align | auto?#* |
| flexpanel_align | flex_start?#* |
| flexpanel_align | center?#* |
| flexpanel_align | flex_end?#* |
| flexpanel_align | stretch?#* |
| flexpanel_align | baseline?#* |
| flexpanel_align | space_between?#* |
| flexpanel_align | space_around?#* |
| flexpanel_align | space_evenly?#* |
|  | flexpanel_wrap#* |
| flexpanel_wrap | no_wrap?#* |
| flexpanel_wrap | wrap?#* |
| flexpanel_wrap | reverse?#* |
|  | flexpanel_edge#* |
| flexpanel_edge | left?#* |
| flexpanel_edge | top?#* |
| flexpanel_edge | right?#* |
| flexpanel_edge | bottom?#* |
| flexpanel_edge | start?#* |
| flexpanel_edge | _end?#* |
| flexpanel_edge | horizontal?#* |
| flexpanel_edge | vertical?#* |
| flexpanel_edge | all_edges?#* |
|  | colspace#* |
| colspace | room?#* |
| colspace | ui_view?#* |
| colspace | ui_display?#* |
| colspace | colspace_all?#* |
|  | gxc_input_record_mouse# |
|  | gxc_input_record_touch# |
|  | gxc_input_record_keyboard# |
|  | gxc_input_record_gamepad# |
