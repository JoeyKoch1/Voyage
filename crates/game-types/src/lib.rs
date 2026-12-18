//! Replicated Fortnite class types generated from the 28.30 SDK dump.
//!
//! Regenerate with:
//! cargo run -p schema-gen --bin render -- schema-28.30.json <names_dump.txt> crates/game-types/src/lib.rs <class...>

use ue_rep::{FName, NetGuid};

/// Replicates `AFortPlayerControllerAthena` (extends `AFortPlayerControllerZone`).
#[derive(Default)]
pub struct AFortPlayerControllerAthena {
    /// StructProperty (array dim 1)
    pub primary_actor_tick: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_net_temporary: bool,
    /// BoolProperty (array dim 1)
    pub b_only_relevant_to_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_always_relevant: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_movement: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication_for_replay: bool,
    /// BoolProperty (array dim 1)
    pub b_hidden: bool,
    /// BoolProperty (array dim 1)
    pub b_tear_off: bool,
    /// BoolProperty (array dim 1)
    pub b_force_net_addressable: bool,
    /// BoolProperty (array dim 1)
    pub b_exchanged_roles: bool,
    /// BoolProperty (array dim 1)
    pub b_net_load_on_client: bool,
    /// BoolProperty (array dim 1)
    pub b_net_use_owner_relevancy: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_network_replays: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_level_bounds: bool,
    /// BoolProperty (array dim 1)
    pub b_replay_rewindable: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_tick_before_begin_play: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_destroy_when_finished: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_damaged: bool,
    /// BoolProperty (array dim 1)
    pub b_block_input: bool,
    /// BoolProperty (array dim 1)
    pub b_collide_when_placing: bool,
    /// BoolProperty (array dim 1)
    pub b_find_camera_component_when_view_target: bool,
    /// BoolProperty (array dim 1)
    pub b_generate_overlap_events_during_level_streaming: bool,
    /// BoolProperty (array dim 1)
    pub b_ignores_origin_shifting: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_auto_l_o_d_generation: bool,
    /// BoolProperty (array dim 1)
    pub b_is_editor_only_actor: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_seamless_traveled: bool,
    /// BoolProperty (array dim 1)
    pub b_replicates: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_in_cluster: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_receive_tick_event_on_dedicated_server: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_using_registered_sub_object_list: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_enable_collision: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_is_being_destroyed: bool,
    /// BoolProperty (array dim 1)
    pub b_async_physics_tick_enabled: bool,
    /// RawProperty (array dim 1)
    pub update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub remote_role: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub initial_life_span: f32,
    /// FloatProperty (array dim 1)
    pub custom_time_dilation: f32,
    /// RawProperty (array dim 1)
    pub ray_tracing_group_id: Vec<u8>,
    /// StructProperty (array dim 1)
    pub attachment_replication: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_movement: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub owner: NetGuid,
    /// NameProperty (array dim 1)
    pub net_driver_name: FName,
    /// RawProperty (array dim 1)
    pub role: Vec<u8>,
    /// RawProperty (array dim 1)
    pub net_dormancy: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_collision_handling_method: Vec<u8>,
    /// RawProperty (array dim 1)
    pub auto_receive_input: Vec<u8>,
    /// RawProperty (array dim 1)
    pub input_priority: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub input_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub net_cull_distance_squared: f32,
    /// RawProperty (array dim 1)
    pub net_tag: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub min_net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub net_priority: f32,
    /// RawProperty (array dim 1)
    pub physics_replication_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub instigator: NetGuid,
    /// ArrayProperty (array dim 1)
    pub children: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub root_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub layers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub parent_component: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_any_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_point_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_radial_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_begin_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_end_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_clicked: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_released: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_begin: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_end: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_enter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_leave: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_hit: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_destroyed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_play: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub instance_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub blueprint_created_components: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub player_state: NetGuid,
    /// StructProperty (array dim 1)
    pub on_instigated_any_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_possessed_pawn_changed: Vec<u8>,
    /// NameProperty (array dim 1)
    pub state_name: FName,
    /// ObjectProperty (array dim 1)
    pub pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub character: NetGuid,
    /// ObjectProperty (array dim 1)
    pub transform_component: NetGuid,
    /// StructProperty (array dim 1)
    pub control_rotation: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_attach_to_pawn: bool,
    /// ObjectProperty (array dim 1)
    pub player: NetGuid,
    /// ObjectProperty (array dim 1)
    pub acknowledged_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub my_h_u_d: NetGuid,
    /// ObjectProperty (array dim 1)
    pub player_camera_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub player_camera_manager_class: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_auto_manage_active_camera_target: bool,
    /// StructProperty (array dim 1)
    pub target_view_rotation: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub smooth_target_view_rotation_speed: f32,
    /// ArrayProperty (array dim 1)
    pub hidden_actors: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub hidden_primitive_components: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_spectator_state_synch_time: f32,
    /// StructProperty (array dim 1)
    pub last_spectator_sync_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub last_spectator_sync_rotation: Vec<u8>,
    /// RawProperty (array dim 1)
    pub client_cap: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub cheat_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub cheat_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub player_input: NetGuid,
    /// ArrayProperty (array dim 1)
    pub active_force_feedback_effects: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub async_physics_data_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub async_physics_data_component_d_e_p_r_e_c_a_r_e_d: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_player_is_waiting: bool,
    /// ByteProperty (array dim 1)
    pub net_player_index: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub pending_swap_connection: NetGuid,
    /// ObjectProperty (array dim 1)
    pub net_connection: NetGuid,
    /// FloatProperty (array dim 1)
    pub input_yaw_scale: f32,
    /// FloatProperty (array dim 1)
    pub input_pitch_scale: f32,
    /// FloatProperty (array dim 1)
    pub input_roll_scale: f32,
    /// BoolProperty (array dim 1)
    pub b_show_mouse_cursor: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_click_events: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_touch_events: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_mouse_over_events: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_touch_over_events: bool,
    /// BoolProperty (array dim 1)
    pub b_force_feedback_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_motion_controls: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_streaming_source: bool,
    /// BoolProperty (array dim 1)
    pub b_streaming_source_should_activate: bool,
    /// BoolProperty (array dim 1)
    pub b_streaming_source_should_block_on_slow_streaming: bool,
    /// RawProperty (array dim 1)
    pub streaming_source_priority: Vec<u8>,
    /// StructProperty (array dim 1)
    pub streaming_source_debug_color: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub streaming_source_shapes: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub force_feedback_scale: f32,
    /// ArrayProperty (array dim 1)
    pub click_event_keys: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_mouse_cursor: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_mouse_cursor: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_click_trace_channel: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_click_trace_channel: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub hit_result_trace_distance: f32,
    /// RawProperty (array dim 1)
    pub seamless_travel_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub last_completed_seamless_travel_count: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub inactive_state_input_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_should_perform_full_tick_when_paused: bool,
    /// ObjectProperty (array dim 1)
    pub current_touch_interface: NetGuid,
    /// ObjectProperty (array dim 1)
    pub override_player_input_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub spectator_pawn: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_is_local_player_controller: bool,
    /// StructProperty (array dim 1)
    pub spawn_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_player_pawn_possessed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_entered_edit_mode: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pickup_created: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_loadout_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_view_target_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_filtered: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_fort_pawn_changed_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_controller_component_attached_event: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_in_possession: bool,
    /// ObjectProperty (array dim 1)
    pub aircraft_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub sprint_override_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub skydive_music_audio_comp: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_failed_to_respawn: bool,
    /// BoolProperty (array dim 1)
    pub b_is_disconnecting: bool,
    /// BoolProperty (array dim 1)
    pub b_is_being_kicked: bool,
    /// BoolProperty (array dim 1)
    pub b_has_initially_spawned: bool,
    /// BoolProperty (array dim 1)
    pub b_assigned_start_spawn: bool,
    /// BoolProperty (array dim 1)
    pub b_ready_to_start_match: bool,
    /// BoolProperty (array dim 1)
    pub b_client_pawn_is_loaded: bool,
    /// BoolProperty (array dim 1)
    pub b_wants_weapon_auto_pickup: bool,
    /// StructProperty (array dim 1)
    pub spawn_loc: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_previous_spawns: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_can_spectate_bot: bool,
    /// StructProperty (array dim 1)
    pub on_blueprint_ready_check_completed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_delay_for_pre_server_transition_animation_event: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub simple_loading_screen_sound_mix: NetGuid,
    /// StructProperty (array dim 1)
    pub sprint_override_ability_gameplay_tag: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub managed_a_is: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub my_fort_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub cached_fort_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub my_fort_pawn_before_takeover_of_scripted_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub scripted_pawn_controller_before_takeover: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_has_client_finished_loading: bool,
    /// BoolProperty (array dim 1)
    pub b_has_server_finished_loading: bool,
    /// FloatProperty (array dim 1)
    pub time_started_waiting: f32,
    /// FloatProperty (array dim 1)
    pub time_finished_navigation_build: f32,
    /// ObjectProperty (array dim 1)
    pub material_parameter_collection: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_loading_screen_dropped: bool,
    /// StructProperty (array dim 1)
    pub pending_spectator_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub actor_under_reticle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub auto_fire_reticle_target: Vec<u8>,
    /// StructProperty (array dim 1)
    pub autofire_timer_handle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub weakspot_under_reticle: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub active_weak_spots: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub idle_kick_last_time_active: f32,
    /// FloatProperty (array dim 1)
    pub last_time_active: f32,
    /// BoolProperty (array dim 1)
    pub b_revert_player_listener_change: bool,
    /// ObjectProperty (array dim 1)
    pub vehicle_input_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_holding_primary_fire_from_touch: bool,
    /// BoolProperty (array dim 1)
    pub b_support_next_piece_assist: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_build_for_trap_placement: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_build_for_floor_trap_placement: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_build_for_wall_trap_placement: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_build_for_ceiling_trap_placement: bool,
    /// BoolProperty (array dim 1)
    pub b_no_controller_lighting: bool,
    /// FloatProperty (array dim 1)
    pub return_to_main_menu_timeout_delay: f32,
    /// StructProperty (array dim 1)
    pub on_quest_objective_state_changed: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub last_damager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub last_fall_instigator: NetGuid,
    /// FloatProperty (array dim 1)
    pub last_damager_credit_threshold_drop_elim: f32,
    /// FloatProperty (array dim 1)
    pub last_damager_credit_threshold_self_elim: f32,
    /// FloatProperty (array dim 1)
    pub last_damager_credit_threshold_storm_elim: f32,
    /// BoolProperty (array dim 1)
    pub b_give_last_damager_elim_credit_on_drop: bool,
    /// BoolProperty (array dim 1)
    pub b_give_last_damager_elim_credit_on_self_damage: bool,
    /// BoolProperty (array dim 1)
    pub b_give_last_damager_elim_credit_on_storm_damage: bool,
    /// StructProperty (array dim 1)
    pub on_mcp_profiles_initialized_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_enter_vehicle_driver: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_enter_vehicle_passenger: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_exit_vehicle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_fully_exit_vehicle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_vehicle_seat_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_vehicle_seat_changed_complete: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_vehicle_abilities_removed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_tether_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_client_refresh_h_u_d_for_respawn: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_holding_object: bool,
    /// ObjectProperty (array dim 1)
    pub d_b_n_o_carry_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub held_objects_input_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_wants_to_sprint: bool,
    /// BoolProperty (array dim 1)
    pub b_holding_sprint: bool,
    /// BoolProperty (array dim 1)
    pub b_sprint_toggleable: bool,
    /// BoolProperty (array dim 1)
    pub b_forcing_walk_from_toggle_input: bool,
    /// BoolProperty (array dim 1)
    pub b_force_walk_held_input: bool,
    /// BoolProperty (array dim 1)
    pub b_force_walk_override: bool,
    /// BoolProperty (array dim 1)
    pub b_force_binary_forward: bool,
    /// BoolProperty (array dim 1)
    pub b_should_attempt_reload_on_equip: bool,
    /// BoolProperty (array dim 1)
    pub b_sprint_behavior_is_overridden: bool,
    /// BoolProperty (array dim 1)
    pub b_sprint_by_default_when_sprint_is_overridden: bool,
    /// BoolProperty (array dim 1)
    pub b_sprint_by_default: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_run_on: bool,
    /// BoolProperty (array dim 1)
    pub b_use_hold_to_swap_pickup: bool,
    /// BoolProperty (array dim 1)
    pub b_targeting_toggleable: bool,
    /// BoolProperty (array dim 1)
    pub b_targeting_toggleable_with_touch: bool,
    /// BoolProperty (array dim 1)
    pub b_movement_disabled_due_to_cancellable_action: bool,
    /// BoolProperty (array dim 1)
    pub b_is_player_actively_moving: bool,
    /// BoolProperty (array dim 1)
    pub b_place_held_object_pressed: bool,
    /// BoolProperty (array dim 1)
    pub b_jump_input_pressed: bool,
    /// BoolProperty (array dim 1)
    pub b_is_running_allowed_by_move_keys: bool,
    /// BoolProperty (array dim 1)
    pub b_show_damage_numbers_of_converted_n_p_c: bool,
    /// RawProperty (array dim 1)
    pub in_movement_cancellable_action: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_allow_hold_for_ammo_crafting: bool,
    /// BoolProperty (array dim 1)
    pub b_is_client_timing_out: bool,
    /// FloatProperty (array dim 1)
    pub client_timeout_block_input_time: f32,
    /// RawProperty (array dim 1)
    pub last_move_input_frame: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_press_gamepad_sprint_time: f32,
    /// BoolProperty (array dim 1)
    pub b_auto_run_was_holding_forward: bool,
    /// BoolProperty (array dim 1)
    pub b_at_name_base_screen: bool,
    /// StructProperty (array dim 1)
    pub on_set_first_person_camera: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub cinematic_camera_class_override: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_on_press_execute_jetpack: bool,
    /// BoolProperty (array dim 1)
    pub b_show_hit_markers_for_friendly_fire: bool,
    /// BoolProperty (array dim 1)
    pub b_server_side_hit_markers: bool,
    /// StructProperty (array dim 1)
    pub on_ui_choice_completed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_regained_focus: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_reload_canceling_sprint: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_open_vote_dialog: Vec<u8>,
    /// RawProperty (array dim 1)
    pub floored_damage_zero_value: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_gamepad_ability_pending: bool,
    /// BoolProperty (array dim 1)
    pub b_force_allow_cursor_mode: bool,
    /// BoolProperty (array dim 1)
    pub b_force_allow_camera_mode: bool,
    /// BoolProperty (array dim 1)
    pub b_suppress_event_notifications: bool,
    /// FloatProperty (array dim 1)
    pub last_spot_time: f32,
    /// StructProperty (array dim 1)
    pub last_player_local_move_input: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub current_marks: Vec<u8>,
    /// MapProperty (array dim 1)
    pub looping_u_i_feedback_components: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub preview_ability: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_disable_native_hit_marker: bool,
    /// BoolProperty (array dim 1)
    pub b_disable_native_damage_numbers: bool,
    /// StructProperty (array dim 1)
    pub intensity_graph_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub p_i_d_values_graph_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub p_i_d_contributions_graph_info: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub a_i_director_data_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub music_manager: NetGuid,
    /// StructProperty (array dim 1)
    pub on_build_preview_marker_visibility_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_weak_spot_reset: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_use_predicted_building_actors: bool,
    /// BoolProperty (array dim 1)
    pub b_register_predicted_building_actors_with_grid: bool,
    /// BoolProperty (array dim 1)
    pub b_predicted_building_walls_have_no_collision: bool,
    /// FloatProperty (array dim 1)
    pub predicted_actor_lifespan: f32,
    /// ArrayProperty (array dim 1)
    pub predicted_building_s_m_actors: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub build_preview_mode_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub build_preview_marker: NetGuid,
    /// ObjectProperty (array dim 1)
    pub build_preview_marker_extra_piece: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_allow_building_preview_auto_rotation: bool,
    /// BoolProperty (array dim 1)
    pub b_require_trace_to_existing_building_to_set_context: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_trace_to_existing_building_to_set_context_to_redirect_to_blocking_building: bool,
    /// BoolProperty (array dim 1)
    pub b_require_trace_to_existing_building_to_set_context_exclude_current_context: bool,
    /// ObjectProperty (array dim 1)
    pub targeted_building: NetGuid,
    /// ObjectProperty (array dim 1)
    pub targeted_vehicle: NetGuid,
    /// ObjectProperty (array dim 1)
    pub targeted_fort_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub contextual_conversion_class: NetGuid,
    /// StructProperty (array dim 1)
    pub start_upgrade_sound: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub highlighted_primary_buildings: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub highlighted_interaction_buildings: Vec<u8>,
    /// StructProperty (array dim 1)
    pub highlighted_primary_building: Vec<u8>,
    /// StructProperty (array dim 1)
    pub build_preview_marker_parent_material: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub build_preview_marker_m_i_ds: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub build_preview_rotation_iterations: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_build_preview_mirrored: bool,
    /// RawProperty (array dim 1)
    pub build_preview_marker_optional_adjustment: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_build_free: bool,
    /// BoolProperty (array dim 1)
    pub b_craft_free: bool,
    /// RawProperty (array dim 1)
    pub current_cost_info_type: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub current_buildable_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub previous_buildable_class: NetGuid,
    /// RawProperty (array dim 1)
    pub current_resource_level: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_resource_type: Vec<u8>,
    /// StructProperty (array dim 1)
    pub last_buildable_state_data: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub queued_damage_numbers: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub damage_numbers_actor: NetGuid,
    /// ObjectProperty (array dim 1)
    pub edit_mode_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub edit_building_actor: NetGuid,
    /// FloatProperty (array dim 1)
    pub edit_mode_distance: f32,
    /// StructProperty (array dim 1)
    pub last_build_preview_grid_snap_loc: Vec<u8>,
    /// StructProperty (array dim 1)
    pub last_build_preview_grid_snap_rot: Vec<u8>,
    /// StructProperty (array dim 1)
    pub last_build_preview_grid_snap_centroid: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub picker_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub trap_picker_deco_helper: NetGuid,
    /// ArrayProperty (array dim 1)
    pub touch_edit_results: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_building_placement_trace_skip_initial_penetration_of_building_s_m_actor: bool,
    /// BoolProperty (array dim 1)
    pub b_building_placement_trace_skip_initial_penetration_of_static_mesh: bool,
    /// ObjectProperty (array dim 1)
    pub client_quick_bars: NetGuid,
    /// ArrayProperty (array dim 1)
    pub recently_removed_quickbar_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub delayed_quick_bar_actions: Vec<u8>,
    /// SetProperty (array dim 1)
    pub client_processed_quick_bar_actions: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_should_force_delete_dropped_items: bool,
    /// StructProperty (array dim 1)
    pub queued_items_to_drop: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_auto_equip_better_items: bool,
    /// ObjectProperty (array dim 1)
    pub world_inventory_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub world_inventory: NetGuid,
    /// ObjectProperty (array dim 1)
    pub outpost_inventory: NetGuid,
    /// ObjectProperty (array dim 1)
    pub view_target_inventory: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_has_initialized_world_inventory: bool,
    /// BoolProperty (array dim 1)
    pub b_has_initialized_hero_inventory: bool,
    /// BoolProperty (array dim 1)
    pub b_account_inventory_was_updated: bool,
    /// BoolProperty (array dim 1)
    pub b_force_world_inventory_update: bool,
    /// BoolProperty (array dim 1)
    pub b_is_saving_gadget_loadout: bool,
    /// ObjectProperty (array dim 1)
    pub bot_pilot: NetGuid,
    /// ObjectProperty (array dim 1)
    pub bot_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub client_bot_manager_class: NetGuid,
    /// StructProperty (array dim 1)
    pub cosmetic_loadout_p_c: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub local_pawn_customization_asset_loader: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_drop_weapons_during_all_mission_states: bool,
    /// StructProperty (array dim 1)
    pub latest_reward_report: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub my_player_info: NetGuid,
    /// ArrayProperty (array dim 1)
    pub updated_objective_stats: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_has_unsaved_primary_mission_progress: bool,
    /// ObjectProperty (array dim 1)
    pub stat_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub heartbeat_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub stat_event_manager: NetGuid,
    /// StructProperty (array dim 1)
    pub cached_persistent_gameplay_stats: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub last_emote_played: NetGuid,
    /// MapProperty (array dim 1)
    pub emote_usage_counts: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub analytics_building_wall_too_low_locations: Vec<u8>,
    /// SetProperty (array dim 1)
    pub nearby_emoting_pawns: Vec<u8>,
    /// MapProperty (array dim 1)
    pub nearby_emoting_pawn_count: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub mcp_profile_group: NetGuid,
    /// ObjectProperty (array dim 1)
    pub common_public_mcp_profile: NetGuid,
    /// ObjectProperty (array dim 1)
    pub common_core_mcp_profile: NetGuid,
    /// ObjectProperty (array dim 1)
    pub main_mcp_profile: NetGuid,
    /// ObjectProperty (array dim 1)
    pub athena_profile: NetGuid,
    /// ObjectProperty (array dim 1)
    pub metadata_profile: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_mode_profile: NetGuid,
    /// RawProperty (array dim 1)
    pub tutorial_completed_state: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_should_receive_critical_match_bonus: bool,
    /// BoolProperty (array dim 1)
    pub b_ignore_experience_ownership: bool,
    /// StructProperty (array dim 1)
    pub on_player_changed_build_mode: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_auto_run_enabled: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub voice_input_source_effect_preset_chain: NetGuid,
    /// StructProperty (array dim 1)
    pub location_under_reticle: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_enable_voice_chat_p_t_t: bool,
    /// RawProperty (array dim 1)
    pub voice_chat_method: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_voice_chat_p_t_t_transmit: bool,
    /// BoolProperty (array dim 1)
    pub b_infinite_ammo: bool,
    /// BoolProperty (array dim 1)
    pub b_infinite_consumables: bool,
    /// BoolProperty (array dim 1)
    pub b_infinite_magazine: bool,
    /// BoolProperty (array dim 1)
    pub b_no_cool_down: bool,
    /// BoolProperty (array dim 1)
    pub b_infinite_durability: bool,
    /// BoolProperty (array dim 1)
    pub b_use_pickers: bool,
    /// BoolProperty (array dim 1)
    pub b_picker_open: bool,
    /// BoolProperty (array dim 1)
    pub b_picker_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_cheat_ghost: bool,
    /// BoolProperty (array dim 1)
    pub b_cheat_fly: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_shot_logging: bool,
    /// BoolProperty (array dim 1)
    pub b_is_near_active_encounters: bool,
    /// RawProperty (array dim 1)
    pub overridden_backpack_size: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub current_replay_spot_light: NetGuid,
    /// RawProperty (array dim 1)
    pub aim_help_mode: Vec<u8>,
    /// RawProperty (array dim 1)
    pub jump_stamina_cost: Vec<u8>,
    /// NameProperty (array dim 1)
    pub camera_prototype_name: FName,
    /// BoolProperty (array dim 1)
    pub b_hide_hud_english_text: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_change_material: bool,
    /// BoolProperty (array dim 1)
    pub b_server_auto_change_material: bool,
    /// BoolProperty (array dim 1)
    pub b_peripheral_lighting_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_rudder_control_enabled: bool,
    /// FloatProperty (array dim 1)
    pub rudder_dead_zone: f32,
    /// FloatProperty (array dim 1)
    pub rudder_max_throttle: f32,
    /// FloatProperty (array dim 1)
    pub f_o_v_minimum: f32,
    /// FloatProperty (array dim 1)
    pub f_o_v_maximum: f32,
    /// ArrayProperty (array dim 1)
    pub active_spray_instances: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub active_toy_instances: Vec<u8>,
    /// MapProperty (array dim 1)
    pub toy_summon_counts: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_sync_peripheral_lighting_with_emote_music: bool,
    /// BoolProperty (array dim 1)
    pub b_push_emote_audio_data_to_cosmetic_materials: bool,
    /// FloatProperty (array dim 1)
    pub last_emote_music_f_f_t100hz: f32,
    /// FloatProperty (array dim 1)
    pub last_emote_music_f_f_t2000hz: f32,
    /// FloatProperty (array dim 1)
    pub emote_music_beat_threshold: f32,
    /// FloatProperty (array dim 1)
    pub emote_music_envelope_beat_count: f32,
    /// BoolProperty (array dim 1)
    pub b_zeroing_camera_roll: bool,
    /// BoolProperty (array dim 1)
    pub b_try_pickup_swap: bool,
    /// BoolProperty (array dim 1)
    pub b_client_side_edit_prediction: bool,
    /// FloatProperty (array dim 1)
    pub client_side_edit_prediction_timeout: f32,
    /// StructProperty (array dim 1)
    pub pending_enter_edit_mode_actor: Vec<u8>,
    /// RawProperty (array dim 1)
    pub random_character_index: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub anti_addiction_play_time_multiplier: f32,
    /// BoolProperty (array dim 1)
    pub b_uses_widget_for_f_p_s_display: bool,
    /// BoolProperty (array dim 1)
    pub b_show_f_p_s: bool,
    /// StructProperty (array dim 1)
    pub on_show_f_p_s_change: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_show_temperature: bool,
    /// StructProperty (array dim 1)
    pub on_show_temperature_change: Vec<u8>,
    /// StructProperty (array dim 1)
    pub lock_on_info: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_lock_primary_input_method_to_mouse: bool,
    /// BoolProperty (array dim 1)
    pub b_use_action_router_ignore_look_input: bool,
    /// ObjectProperty (array dim 1)
    pub indicator_manager: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_final_x_p_update_failed: bool,
    /// ObjectProperty (array dim 1)
    pub test_user_widget: NetGuid,
    /// RawProperty (array dim 1)
    pub previous_stasis_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub battle_map_spectator_class: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_release_building_context_on_place: bool,
    /// FloatProperty (array dim 1)
    pub turbo_place_first_interval: f32,
    /// FloatProperty (array dim 1)
    pub turbo_place_interval: f32,
    /// BoolProperty (array dim 1)
    pub b_creative_turbo_delete: bool,
    /// FloatProperty (array dim 1)
    pub turbo_delete_first_interval: f32,
    /// FloatProperty (array dim 1)
    pub turbo_delete_interval: f32,
    /// BoolProperty (array dim 1)
    pub b_turbo_build: bool,
    /// FloatProperty (array dim 1)
    pub turbo_build_first_interval: f32,
    /// FloatProperty (array dim 1)
    pub turbo_build_request_failed_interval: f32,
    /// FloatProperty (array dim 1)
    pub turbo_build_interval: f32,
    /// ObjectProperty (array dim 1)
    pub fort_controller_component_telemetry: NetGuid,
    /// ObjectProperty (array dim 1)
    pub inventory_network_management_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub interaction_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quests_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub shared_quests_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quest_gates_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mini_map_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub pin_quest_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub survivor_tiers_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub streaming_sources_component_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub streaming_sources_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quick_edit_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub smart_build_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub collections_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub cosmetic_loadout_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub inventory_switcher_component: NetGuid,
    /// StructProperty (array dim 1)
    pub pending_execute_inventory_item_handle: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub quick_heal_item_picker_class: NetGuid,
    /// StructProperty (array dim 1)
    pub on_player_spawned_building_actor: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub mesh_parent_ids: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_bound_action_freed: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub forced_input_rotation_speed: f32,
    /// ObjectProperty (array dim 1)
    pub pending_client_restart_pawn: NetGuid,
    /// StructProperty (array dim 1)
    pub ignore_signifance_based_custom_depth_rendering: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_moderator_photo_mode_component_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_moderator_dynamic_scene: NetGuid,
    /// ObjectProperty (array dim 1)
    pub fort_ambient_audio_controller: NetGuid,
    /// RawProperty (array dim 1)
    pub poi_tag_container_table_i_d: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_add_fuel: Vec<u8>,
    /// StructProperty (array dim 1)
    pub verify_allowed_to_fly_timer_handle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_ghost_enabled_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub verify_allow_moderator_mode_timer_handle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub verify_allowed_to_be_invulnerable_timer_handle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_invulnerable_enabled_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_heatmap_toggled_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_swap_phone_and_harvest_hold_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_flying_speed_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_u_i_metrics_display_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_show_creative_global_options: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_quickbar_enabled_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_quickbar_component_loaded: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_quickmenu_enabled_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_mode_enabled_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_preview_screenshot_active_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_preview_screenshot_reset: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_preview_screenshot_accepted: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_preview_screenshot_cancelled: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_balloon_movement_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_photo_mode_activated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_photo_mode_deactivated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_fly_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub creative_move_tool_primary_asset: Vec<u8>,
    /// StructProperty (array dim 1)
    pub creative_quickbar_class: Vec<u8>,
    /// RawProperty (array dim 1)
    pub creative_camera_preview_screenshot_class: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_quickbar_component: NetGuid,
    /// StructProperty (array dim 1)
    pub vehicle_trick_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub ghost_mode_rep_data: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_ghost_mode_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_d_b_n_o_carry_player_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_world_inventory_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_h_u_d_element_visibility_refreshed_delegate: Vec<u8>,
    /// RawProperty (array dim 1)
    pub server_num_n_p_cs: Vec<u8>,
    /// RawProperty (array dim 1)
    pub server_max_num_n_p_cs: Vec<u8>,
    /// StructProperty (array dim 1)
    pub ambient_controller_initialize_timer: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_display_n_p_c_numbers: bool,
    /// BoolProperty (array dim 1)
    pub b_has_set_initial_poi_tags: bool,
    /// ObjectProperty (array dim 1)
    pub creative_mode_flying_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_mode_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_global_options_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_mode_preview_screenshot_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_mode_in_game_ready_check_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_moderator_mode_input_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub flying_modifiers: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub additional_moderator_flying_modifiers: Vec<u8>,
    /// RawProperty (array dim 1)
    pub flying_modifier_index: Vec<u8>,
    /// StructProperty (array dim 1)
    pub flight_sprint_multiplier: Vec<u8>,
    /// RawProperty (array dim 1)
    pub u_i_metrics_display_index: Vec<u8>,
    /// RawProperty (array dim 1)
    pub flight_speed_when_entered_sprint: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_flight_sprinting: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_mode_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_quickbar_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_quickmenu_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_creative_m_c_p_profile_is_matchamking_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_thermometer2_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_thermometer_new_u_i_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_island_exporter_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_moderator_mode_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_is_creative_moderator_mode_active: bool,
    /// ArrayProperty (array dim 1)
    pub default_camera_modifier_classes: Vec<u8>,
    /// StructProperty (array dim 1)
    pub creative_options: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_options_internal: NetGuid,
    /// StructProperty (array dim 1)
    pub wants_to_ghost_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub social_notification_input_component: NetGuid,
    /// StructProperty (array dim 1)
    pub wants_to_be_invulnerable: Vec<u8>,
    /// StructProperty (array dim 1)
    pub wanted_flight_speed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub wants_to_swap_phone_and_harvest_hold: Vec<u8>,
    /// StructProperty (array dim 1)
    pub wanted_u_i_metrics_display: Vec<u8>,
    /// MapProperty (array dim 1)
    pub applied_in_game_modifier_ability_set_handles: Vec<u8>,
    /// MapProperty (array dim 1)
    pub ability_activated_by_input_input_component_map: Vec<u8>,
    /// MapProperty (array dim 1)
    pub ability_activated_by_input_spec_handle_map: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub spawned_vehicle_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub swinging_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_bind_creative_fly_up: bool,
    /// StructProperty (array dim 1)
    pub on_begin_skydiving: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_skydiving: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_skydiving_from_bus: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_skydiving_from_bus: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_vehicle_seat_transition_target_index_change: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_started_respawn: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_dont_change_reticle_color_for_enemy: bool,
    /// FloatProperty (array dim 1)
    pub last_vehicle_seat_switch_time: f32,
    /// ObjectProperty (array dim 1)
    pub player_to_spectate_on_death: NetGuid,
    /// RawProperty (array dim 1)
    pub num_refund_force_query_profile_requests_in_flight: Vec<u8>,
    /// SetProperty (array dim 1)
    pub gadget_tracked_attribute_item_instance_ids: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub trigger_haptics_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub purchase_catalog_entry_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub refund_mtx_purchase_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub instant_slide_input_sources: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub death_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub remote_controlled_pawn_input_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_use_deferred_fire_inputs: bool,
    /// StructProperty (array dim 1)
    pub player_death_report: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_client_notified_of_pawn_died: bool,
    /// BoolProperty (array dim 1)
    pub b_enter_camera_mode_on_death: bool,
    /// RawProperty (array dim 1)
    pub player_leecher_status: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_possessed_pawn_died: Vec<u8>,
    /// StructProperty (array dim 1)
    pub h_u_d_target_under_reticle: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub rejoinable_party_members: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_score_earned_time: f32,
    /// RawProperty (array dim 1)
    pub vehicle_seat_transition_target_index: Vec<u8>,
    /// StrProperty (array dim 1)
    pub voice_chat_channel: String,
    /// FloatProperty (array dim 1)
    pub voice_chat_cached_token_lifetime_seconds: f32,
    /// ArrayProperty (array dim 1)
    pub desync_notify_list: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_jetpack_execute_toggle: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_movement_cancellable_actions_with_ice_feet: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_movement_cancellable_actions_during_input_with_ice_feet: bool,
    /// FloatProperty (array dim 1)
    pub move_forward_only_emote_cancel_backwards_threshold: f32,
    /// FloatProperty (array dim 1)
    pub move_forward_only_emote_cancel_strafe_threshold: f32,
    /// StructProperty (array dim 1)
    pub movement_cancellable_action_leash_length: Vec<u8>,
    /// StructProperty (array dim 1)
    pub movement_cancellable_action_leash_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub movement_cancellable_action_starting_leash_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub update_surface_type_minimum_length: Vec<u8>,
    /// StructProperty (array dim 1)
    pub update_surface_type_minimum_delay: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub movement_cancellable_action_component_class: NetGuid,
    /// ArrayProperty (array dim 1)
    pub autorun_analytics_data_array: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub client_submit_logs_lockout_interval_seconds: f32,
    /// FloatProperty (array dim 1)
    pub fire_ability_to_weapon_switch_time: f32,
    /// StructProperty (array dim 1)
    pub on_aircraft_state_change: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_item_drop_spawned_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_item_dropped_due_to_overflow: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub swapping_item_definition: NetGuid,
    /// FloatProperty (array dim 1)
    pub win_screen_delay_time: f32,
    /// BoolProperty (array dim 1)
    pub b_skip_play_win_effects: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_players_credit_on_leave: bool,
    /// BoolProperty (array dim 1)
    pub b_locking_on_focal_point: bool,
    /// ObjectProperty (array dim 1)
    pub focal_point: NetGuid,
    /// StructProperty (array dim 1)
    pub focal_point_offset: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub focal_point_f_o_v: f32,
    /// FloatProperty (array dim 1)
    pub focal_point_duration: f32,
    /// StructProperty (array dim 1)
    pub on_using_focal_point_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_focal_point_actor_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_cinematic_camera_skipped: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_skydive_leader_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_client_donation_success_delegate: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub skydive_leader_manual_camera_time: f32,
    /// StructProperty (array dim 1)
    pub interpolated_skydive_follower_view_rotation: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub skydive_leader: NetGuid,
    /// StructProperty (array dim 1)
    pub on_pickup_projectile_created_delegate: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub last_downed_victim: NetGuid,
    /// ObjectProperty (array dim 1)
    pub last_elim_victim: NetGuid,
    /// StructProperty (array dim 1)
    pub on_camera_in_storm_wall_change_delegate: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_leave_disconnected_pawns_in_game: bool,
    /// ObjectProperty (array dim 1)
    pub disconnected_pawn: NetGuid,
    /// ObjectProperty (array dim 1)
    pub previous_pawn: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_replicate_view_target_inventory: bool,
    /// BoolProperty (array dim 1)
    pub b_has_had_valid_pawn: bool,
    /// BoolProperty (array dim 1)
    pub b_client_notified_of_win: bool,
    /// BoolProperty (array dim 1)
    pub b_client_notified_of_team_win: bool,
    /// BoolProperty (array dim 1)
    pub b_client_notified_of_loss: bool,
    /// BoolProperty (array dim 1)
    pub b_hide_warm_up_loading_screen: bool,
    /// ArrayProperty (array dim 1)
    pub players_talking: Vec<u8>,
    /// StructProperty (array dim 1)
    pub talking_players_changed: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_highlight_recording_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_place_danger_marker_when_targeting: bool,
    /// BoolProperty (array dim 1)
    pub b_deferring_start_recording_highlights: bool,
    /// StrProperty (array dim 1)
    pub highlight_group_id: String,
    /// RawProperty (array dim 1)
    pub cached_highlight_count: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub highlight_first_kill_time: f32,
    /// RawProperty (array dim 1)
    pub highlight_kill_multiple: Vec<u8>,
    /// RawProperty (array dim 1)
    pub highlight_down_multiple: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub highlight_kill_cooldown: f32,
    /// FloatProperty (array dim 1)
    pub highlight_kill_rewind_time: f32,
    /// FloatProperty (array dim 1)
    pub cabin_mode_check_time_interval: f32,
    /// FloatProperty (array dim 1)
    pub cabin_mode_restart_time_interval: f32,
    /// FloatProperty (array dim 1)
    pub respawn_camera_time: f32,
    /// FloatProperty (array dim 1)
    pub respawn_camera_hold_position_time: f32,
    /// StructProperty (array dim 1)
    pub respawn_camera_initial_loc_offset_in_air: Vec<u8>,
    /// StructProperty (array dim 1)
    pub respawn_camera_initial_loc_offset_on_ground: Vec<u8>,
    /// StructProperty (array dim 1)
    pub respawn_camera_initial_rot_offset_in_air: Vec<u8>,
    /// StructProperty (array dim 1)
    pub respawn_camera_initial_rot_offset_on_ground: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub respawn_camera_offset_from_hit: f32,
    /// BoolProperty (array dim 1)
    pub b_next_respawn_in_air: bool,
    /// NameProperty (array dim 1)
    pub respawn_camera_behavior: FName,
    /// RawProperty (array dim 1)
    pub maximum_number_of_pawns_to_search_for_emote_music: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub pickup_swap_hold_time: f32,
    /// BoolProperty (array dim 1)
    pub b_use_new_pickup_swap_logic: bool,
    /// FloatProperty (array dim 1)
    pub spectator_level_stream_distance: f32,
    /// FloatProperty (array dim 1)
    pub respawn_level_stream_distance: f32,
    /// StructProperty (array dim 1)
    pub spectator_streaming_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_load_screen_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_local_player_changed_teams: Vec<u8>,
    /// StructProperty (array dim 1)
    pub level_stream_request_handshake_state: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_plot_linked_volume_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_permissions_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_creative_content_filter_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_client_leave_island: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_client_forced_off_island: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_make_new_creative_plot_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_destroy_creative_plot_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_restore_creative_plot_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_duplicate_creative_plot_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_island_entries_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_update_creative_plot_name: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_update_creative_description_tags: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub respawn_camera_actor: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_delayed_teleporting: bool,
    /// BoolProperty (array dim 1)
    pub b_block_teleporting: bool,
    /// RawProperty (array dim 1)
    pub max_plot_count: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_ready_check_started: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_ready_check_complete: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_ready_check_canceled: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_started: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_complete: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_state_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_queued_status_updated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub in_game_matchmaking_error: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_in_game_matchmaking_canceled: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_in_game_matchmaking_update_check_failed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_in_game_content_download_started: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_in_game_matchmaking_utility_state_changed: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_no_in_game_matchmaking: bool,
    /// ObjectProperty (array dim 1)
    pub audio_on_exit_aircraft: NetGuid,
    /// ObjectProperty (array dim 1)
    pub audio_on_exit_aircraft_horn_doppler: NetGuid,
    /// FloatProperty (array dim 1)
    pub min_quick_chat_cooldown: f32,
    /// FloatProperty (array dim 1)
    pub quick_chat_off_cooldown_time: f32,
    /// BoolProperty (array dim 1)
    pub b_marked_alive: bool,
    /// ArrayProperty (array dim 1)
    pub creative_islands: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_allowed_to_publish: bool,
    /// StructProperty (array dim 1)
    pub gamepad_settings_asset_ptr: Vec<u8>,
    /// StructProperty (array dim 1)
    pub team_member_indicator_color: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_match_stats_for_player_sent: bool,
    /// BoolProperty (array dim 1)
    pub b_added_book_progress_stats_to_gamemode: bool,
    /// BoolProperty (array dim 1)
    pub b_has_sent_match_ended_quest_progress: bool,
    /// StructProperty (array dim 1)
    pub quick_bar_definitions: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_enable_broadcast_remote_client_info: bool,
    /// ObjectProperty (array dim 1)
    pub broadcast_remote_client_info: NetGuid,
    /// ObjectProperty (array dim 1)
    pub strong_my_hero: NetGuid,
    /// ArrayProperty (array dim 1)
    pub client_game_world_holds: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub end_match_heartbeat_timer_delay: f32,
    /// FloatProperty (array dim 1)
    pub end_match_heartbeat_timestamp: f32,
    /// ObjectProperty (array dim 1)
    pub warmup_player_start: NetGuid,
    /// ObjectProperty (array dim 1)
    pub full_screen_scoreboard_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub current_fullscreen_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub game_channel_recommendation_input_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quick_weapon_input_component: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_use_trap_picker: bool,
    /// FloatProperty (array dim 1)
    pub double_tap_edit_time: f32,
    /// ObjectProperty (array dim 1)
    pub match_report: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_allow_move_input_in_menus_even_if_blocked: bool,
    /// BoolProperty (array dim 1)
    pub b_block_move_input_in_menus: bool,
    /// ObjectProperty (array dim 1)
    pub minimap_indicator_class: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_enable_in_game_challenge_location_indicators: bool,
    /// ObjectProperty (array dim 1)
    pub squad_marker_actor_class: NetGuid,
    /// RawProperty (array dim 1)
    pub unprocessed_xp: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub xp_received_last_at_time: f32,
    /// RawProperty (array dim 1)
    pub buildings_created: Vec<u8>,
    /// RawProperty (array dim 1)
    pub buildings_edited: Vec<u8>,
    /// RawProperty (array dim 1)
    pub buildings_repaired: Vec<u8>,
    /// RawProperty (array dim 1)
    pub buildings_upgraded: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub building_action_done_last_at_time: f32,
    /// StructProperty (array dim 1)
    pub building_match_stats: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub building_analytics_array: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub time_started_tracking_building_analytics: f32,
    /// ObjectProperty (array dim 1)
    pub creative_plot_linked_volume: NetGuid,
    /// StructProperty (array dim 1)
    pub creative_plot_session_data: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub owned_portal: NetGuid,
    /// ObjectProperty (array dim 1)
    pub owned_party_rift_portal: NetGuid,
    /// StructProperty (array dim 1)
    pub on_h_u_d_message_toggled: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub cached_purchased_items: Vec<u8>,
    /// StructProperty (array dim 1)
    pub pending_minigame_spawn_data: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub current_playset: NetGuid,
    /// FloatProperty (array dim 1)
    pub destructed_building_in_grid_timeout_override: f32,
    /// StructProperty (array dim 1)
    pub client_respawn_text: Vec<u8>,
    /// StructProperty (array dim 1)
    pub client_rebooting_text: Vec<u8>,
    /// StructProperty (array dim 1)
    pub client_island_travel_text: Vec<u8>,
    /// StructProperty (array dim 1)
    pub client_travel_to_creative_hub_text: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub volumes_loading: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub volumes_unloading: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub marker_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub resurrection_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub season_item_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub x_p_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub discoverability_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub transient_quests_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub skydive_feedback: NetGuid,
    /// ObjectProperty (array dim 1)
    pub habanero_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub indicated_actor_management_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub localization_service_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub toxicity_service_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub recharging_weapons_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub inventory_service_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub radius_tracker_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub minigame_activity_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_analytics_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quest_pinner_component: NetGuid,
    /// StructProperty (array dim 1)
    pub sight_weather_cap_radius: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub time_since_last_creative_spawn: f32,
    /// ObjectProperty (array dim 1)
    pub creative_user_content_manager: NetGuid,
    /// StructProperty (array dim 1)
    pub creative_user_content_manager_class_soft_class_ptr: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_object_tracking_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_entitlement_component: NetGuid,
    /// StructProperty (array dim 1)
    pub on_preview_screenshot_camera_activated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub primary_quick_bar_slot_item_guids: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_ignore_spectator_view_rotation: bool,
    /// BoolProperty (array dim 1)
    pub b_ignore_player_info_abandon_state_for_special_event_rtmm: bool,
}

impl AFortPlayerControllerAthena {
    /// Builds the replicated property block from this instance.
    pub fn to_property_bag(&self) -> ue_rep::PropertyBag {
        let mut bag = ue_rep::PropertyBag::default();
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298642, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_temporary), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_temporary),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298631, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_only_relevant_to_owner), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_only_relevant_to_owner),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298622, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_always_relevant), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_always_relevant),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298612, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_movement), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_movement),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298601, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298586, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication_for_replay), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication_for_replay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298581, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_hidden), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_hidden),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298576, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_tear_off), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_tear_off),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298565, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_force_net_addressable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_force_net_addressable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298556, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_exchanged_roles), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_exchanged_roles),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298547, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_load_on_client), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_load_on_client),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298535, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_use_owner_relevancy), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_use_owner_relevancy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298521, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_network_replays), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_network_replays),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298508, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_level_bounds), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_level_bounds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298498, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replay_rewindable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replay_rewindable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_tick_before_begin_play), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_tick_before_begin_play),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298471, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_auto_destroy_when_finished), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_auto_destroy_when_finished),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298463, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_damaged), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_damaged),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298456, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_block_input), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_block_input),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298445, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_collide_when_placing), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_collide_when_placing),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298427, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_find_camera_component_when_view_target), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_find_camera_component_when_view_target),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298405, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_generate_overlap_events_during_level_streaming), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_generate_overlap_events_during_level_streaming),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298393, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_ignores_origin_shifting), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_ignores_origin_shifting),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 7294484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_enable_auto_l_o_d_generation), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_enable_auto_l_o_d_generation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298383, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_editor_only_actor), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_editor_only_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298371, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_seamless_traveled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_seamless_traveled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154328, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicates), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicates),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298362, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_in_cluster), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_in_cluster),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298341, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_receive_tick_event_on_dedicated_server), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_receive_tick_event_on_dedicated_server),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154335, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_using_registered_sub_object_list), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_using_registered_sub_object_list),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298329, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_enable_collision), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_enable_collision),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298317, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_is_being_destroyed), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_is_being_destroyed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298304, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_async_physics_tick_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_async_physics_tick_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298273, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.custom_time_dilation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216500, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.net_driver_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 434057, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.input_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216447, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216435, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.min_net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216428, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_priority),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 13584243, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.instigator),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216408, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.root_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 459854, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.player_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 902291, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.state_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 551, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.pawn),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 413192, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.player),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 424476, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.player_camera_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 430221, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.cheat_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 461980, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.player_input),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 413184, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.net_connection),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1049264, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.input_yaw_scale),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1049272, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.input_pitch_scale),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1049281, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.input_roll_scale),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1049289, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.force_feedback_scale),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 461111, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.spectator_pawn),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 457580, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.material_parameter_collection),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051032, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_revert_player_listener_change), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_revert_player_listener_change),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051017, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.return_to_main_menu_timeout_delay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 6751541, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.music_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050955, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_preview_auto_rotation), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_preview_auto_rotation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051324, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_building_placement_trace_skip_initial_penetration_of_building_s_m_actor), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_building_placement_trace_skip_initial_penetration_of_building_s_m_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051356, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_building_placement_trace_skip_initial_penetration_of_static_mesh), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_building_placement_trace_skip_initial_penetration_of_static_mesh),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 4497908, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.stat_event_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 493282, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.mcp_profile_group),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 228843, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.athena_profile),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050948, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_pickers), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_pickers),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050982, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.camera_prototype_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1060630, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_show_f_p_s), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_show_f_p_s),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1062101, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_show_temperature), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_show_temperature),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 625611, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.fort_controller_component_telemetry),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051047, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.streaming_sources_component_class),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 641011, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_quickbar_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051193, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.move_forward_only_emote_cancel_backwards_threshold),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051216, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.move_forward_only_emote_cancel_strafe_threshold),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051261, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.highlight_kill_cooldown),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051273, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.highlight_kill_rewind_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051386, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.pickup_swap_hold_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051286, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_new_pickup_swap_logic), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_new_pickup_swap_logic),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051246, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.spectator_level_stream_distance),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051298, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_no_in_game_matchmaking), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_no_in_game_matchmaking),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051309, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.end_match_heartbeat_timer_delay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051238, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_trap_picker), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_trap_picker),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 637199, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_analytics_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 643714, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_user_content_manager),
        );
        bag
    }
}

/// Replicates `AFortPlayerStateAthena` (extends `AFortPlayerStateZone`).
#[derive(Default)]
pub struct AFortPlayerStateAthena {
    /// StructProperty (array dim 1)
    pub primary_actor_tick: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_net_temporary: bool,
    /// BoolProperty (array dim 1)
    pub b_only_relevant_to_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_always_relevant: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_movement: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication_for_replay: bool,
    /// BoolProperty (array dim 1)
    pub b_hidden: bool,
    /// BoolProperty (array dim 1)
    pub b_tear_off: bool,
    /// BoolProperty (array dim 1)
    pub b_force_net_addressable: bool,
    /// BoolProperty (array dim 1)
    pub b_exchanged_roles: bool,
    /// BoolProperty (array dim 1)
    pub b_net_load_on_client: bool,
    /// BoolProperty (array dim 1)
    pub b_net_use_owner_relevancy: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_network_replays: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_level_bounds: bool,
    /// BoolProperty (array dim 1)
    pub b_replay_rewindable: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_tick_before_begin_play: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_destroy_when_finished: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_damaged: bool,
    /// BoolProperty (array dim 1)
    pub b_block_input: bool,
    /// BoolProperty (array dim 1)
    pub b_collide_when_placing: bool,
    /// BoolProperty (array dim 1)
    pub b_find_camera_component_when_view_target: bool,
    /// BoolProperty (array dim 1)
    pub b_generate_overlap_events_during_level_streaming: bool,
    /// BoolProperty (array dim 1)
    pub b_ignores_origin_shifting: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_auto_l_o_d_generation: bool,
    /// BoolProperty (array dim 1)
    pub b_is_editor_only_actor: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_seamless_traveled: bool,
    /// BoolProperty (array dim 1)
    pub b_replicates: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_in_cluster: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_receive_tick_event_on_dedicated_server: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_using_registered_sub_object_list: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_enable_collision: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_is_being_destroyed: bool,
    /// BoolProperty (array dim 1)
    pub b_async_physics_tick_enabled: bool,
    /// RawProperty (array dim 1)
    pub update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub remote_role: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub initial_life_span: f32,
    /// FloatProperty (array dim 1)
    pub custom_time_dilation: f32,
    /// RawProperty (array dim 1)
    pub ray_tracing_group_id: Vec<u8>,
    /// StructProperty (array dim 1)
    pub attachment_replication: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_movement: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub owner: NetGuid,
    /// NameProperty (array dim 1)
    pub net_driver_name: FName,
    /// RawProperty (array dim 1)
    pub role: Vec<u8>,
    /// RawProperty (array dim 1)
    pub net_dormancy: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_collision_handling_method: Vec<u8>,
    /// RawProperty (array dim 1)
    pub auto_receive_input: Vec<u8>,
    /// RawProperty (array dim 1)
    pub input_priority: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub input_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub net_cull_distance_squared: f32,
    /// RawProperty (array dim 1)
    pub net_tag: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub min_net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub net_priority: f32,
    /// RawProperty (array dim 1)
    pub physics_replication_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub instigator: NetGuid,
    /// ArrayProperty (array dim 1)
    pub children: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub root_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub layers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub parent_component: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_any_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_point_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_radial_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_begin_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_end_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_clicked: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_released: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_begin: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_end: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_enter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_leave: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_hit: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_destroyed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_play: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub instance_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub blueprint_created_components: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub score: f32,
    /// RawProperty (array dim 1)
    pub player_id: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub compressed_ping: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_should_update_replicated_ping: bool,
    /// BoolProperty (array dim 1)
    pub b_is_spectator: bool,
    /// BoolProperty (array dim 1)
    pub b_only_spectator: bool,
    /// BoolProperty (array dim 1)
    pub b_is_a_bot: bool,
    /// BoolProperty (array dim 1)
    pub b_is_inactive: bool,
    /// BoolProperty (array dim 1)
    pub b_from_previous_level: bool,
    /// RawProperty (array dim 1)
    pub start_time: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub engine_message_class: NetGuid,
    /// StrProperty (array dim 1)
    pub saved_network_address: String,
    /// StructProperty (array dim 1)
    pub unique_i_d: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_set: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub pawn_private: NetGuid,
    /// StrProperty (array dim 1)
    pub player_name_private: String,
    /// BoolProperty (array dim 1)
    pub b_is_world_data_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_is_game_session_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_is_game_session_admin: bool,
    /// BoolProperty (array dim 1)
    pub b_is_ready_to_continue: bool,
    /// BoolProperty (array dim 1)
    pub b_has_finished_loading: bool,
    /// BoolProperty (array dim 1)
    pub b_has_started_playing: bool,
    /// BoolProperty (array dim 1)
    pub b_rep_flag1: bool,
    /// RawProperty (array dim 1)
    pub player_role: Vec<u8>,
    /// RawProperty (array dim 1)
    pub world_player_id: Vec<u8>,
    /// StructProperty (array dim 1)
    pub party_owner_unique_id: Vec<u8>,
    /// StrProperty (array dim 1)
    pub hero_id: String,
    /// ObjectProperty (array dim 1)
    pub hero_type: NetGuid,
    /// RawProperty (array dim 1)
    pub current_char_x_p: Vec<u8>,
    /// StructProperty (array dim 1)
    pub my_backpack_pickup: Vec<u8>,
    /// RawProperty (array dim 1)
    pub initial_experience_level: Vec<u8>,
    /// RawProperty (array dim 1)
    pub initial_experience_amount: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub experience_deltas: Vec<u8>,
    /// StrProperty (array dim 1)
    pub platform: String,
    /// StructProperty (array dim 1)
    pub banner: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_simulating_damage: bool,
    /// StrProperty (array dim 1)
    pub e_o_s_product_user_id: String,
    /// RawProperty (array dim 1)
    pub character_gender: Vec<u8>,
    /// RawProperty (array dim 1)
    pub character_body_type: Vec<u8>,
    /// StructProperty (array dim 1)
    pub character_data: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub character_color_swatches: NetGuid,
    /// RawProperty (array dim 1)
    pub local_character_gender: Vec<u8>,
    /// RawProperty (array dim 1)
    pub local_character_body_type: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub local_character_parts: NetGuid,
    /// ObjectProperty (array dim 1)
    pub local_character_charms: NetGuid,
    /// ArrayProperty (array dim 1)
    pub local_variant_parts_to_load: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub active_variant_overrides: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub active_cosmetic_item_swaps: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub local_character_color_swatches: NetGuid,
    /// ObjectProperty (array dim 1)
    pub custom_p_r_i_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub character_part_color_swatches: NetGuid,
    /// ObjectProperty (array dim 1)
    pub local_character_part_color_swatches: NetGuid,
    /// StructProperty (array dim 1)
    pub player_team: Vec<u8>,
    /// StructProperty (array dim 1)
    pub player_team_private: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_skip_replicated_stats: bool,
    /// StructProperty (array dim 1)
    pub replicated_stats_campaign: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_stats_zone: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_are_zone_stats_finalized: bool,
    /// RawProperty (array dim 1)
    pub ready_check_state: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub home_actor: NetGuid,
    /// StructProperty (array dim 1)
    pub attribute_sets: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub ability_system_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub quests_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub habanero_component: NetGuid,
    /// NameProperty (array dim 1)
    pub player_o_s_s_name: FName,
    /// RawProperty (array dim 1)
    pub trusted_platform_type: Vec<u8>,
    /// StructProperty (array dim 1)
    pub platform_unique_net_id: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_invited_to_console_session: bool,
    /// BoolProperty (array dim 1)
    pub b_initialized_player_customization_options_from_client_settings: bool,
    /// StructProperty (array dim 1)
    pub pawn_death_location: Vec<u8>,
    /// RawProperty (array dim 1)
    pub cached_previous_world_player_id: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_in_ghost_mode: bool,
    /// StructProperty (array dim 1)
    pub on_pawn_died_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_mutator_list_updated_delegate: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_emote_picker_page: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_current_pawn_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub spectating_target: Vec<u8>,
    /// StructProperty (array dim 1)
    pub spectators: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_spectators_removed_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_spectator_count_changed_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_spectating_target_changed_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_spectating_event: Vec<u8>,
    /// RawProperty (array dim 1)
    pub kicked_from_session_reason: Vec<u8>,
    /// StructProperty (array dim 1)
    pub r_s_zone_old: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub carried_object: NetGuid,
    /// RawProperty (array dim 1)
    pub num_rejoins: Vec<u8>,
    /// RawProperty (array dim 1)
    pub old_total_score_stat: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_invincible_due_to_u_i: bool,
    /// FloatProperty (array dim 1)
    pub current_health: f32,
    /// FloatProperty (array dim 1)
    pub max_health: f32,
    /// FloatProperty (array dim 1)
    pub current_shield: f32,
    /// FloatProperty (array dim 1)
    pub max_shield: f32,
    /// FloatProperty (array dim 1)
    pub current_overshield: f32,
    /// FloatProperty (array dim 1)
    pub max_overshield: f32,
    /// FloatProperty (array dim 1)
    pub current_signal_in_storm: f32,
    /// FloatProperty (array dim 1)
    pub max_signal_in_storm: f32,
    /// BoolProperty (array dim 1)
    pub b_overshield_bar_visible: bool,
    /// StructProperty (array dim 1)
    pub on_overshield_visibility_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_skydived_from_bus_and_landed: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub accumulated_items: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_accumulated_items_changed: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub simulated_attributes: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub pending_destroyed_gadget_item_definition: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_in_aircraft: bool,
    /// BoolProperty (array dim 1)
    pub b_has_ever_skydived_from_bus: bool,
    /// BoolProperty (array dim 1)
    pub b_has_ever_skydived_from_bus_and_landed: bool,
    /// ArrayProperty (array dim 1)
    pub quickbar_equipped_items: Vec<u8>,
    /// RawProperty (array dim 1)
    pub personal_lobby_action: Vec<u8>,
    /// StructProperty (array dim 1)
    pub respawn_data: Vec<u8>,
    /// RawProperty (array dim 1)
    pub replicated_team_member_state: Vec<u8>,
    /// RawProperty (array dim 1)
    pub team_member_state: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub team_member_state_rep_time: f32,
    /// StructProperty (array dim 1)
    pub on_team_index_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_squad_id_changed_delegate: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_has_won_a_game: bool,
    /// RawProperty (array dim 1)
    pub team_kill_score: Vec<u8>,
    /// MapProperty (array dim 1)
    pub kills_while_athena_gadget_equipped_map: Vec<u8>,
    /// MapProperty (array dim 1)
    pub damage_dealt_to_big_health_props: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub always_include_team_as_allies: bool,
    /// ByteProperty (array dim 1)
    pub team_index: Vec<u8>,
    /// RawProperty (array dim 1)
    pub team_score_placement: Vec<u8>,
    /// RawProperty (array dim 1)
    pub team_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub place: Vec<u8>,
    /// RawProperty (array dim 1)
    pub down_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub kill_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub season_level_u_i_display: Vec<u8>,
    /// RawProperty (array dim 1)
    pub human_kill_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub a_i_kill_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_chests_opened: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_ammo_cans_opened: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_supply_drops_opened: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_llamas_opened: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_foraged_items_consumed: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_minutes_alive: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_bronze_coins_collected: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_silver_coins_collected: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_gold_coins_collected: Vec<u8>,
    /// RawProperty (array dim 1)
    pub total_player_score: Vec<u8>,
    /// StructProperty (array dim 1)
    pub points_added_to_score: Vec<u8>,
    /// StructProperty (array dim 1)
    pub team_score_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub team_placement_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub place_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub team_average_damage_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub match_abandon_state_changed: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub storm_surge_effect_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub team_average_damage_dealt: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub squad_id: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_thanked_bus_driver: bool,
    /// BoolProperty (array dim 1)
    pub b_did_not_thank_bus_driver: bool,
    /// BoolProperty (array dim 1)
    pub b_using_anonymous_mode: bool,
    /// BoolProperty (array dim 1)
    pub b_using_anonymous_character_mode: bool,
    /// BoolProperty (array dim 1)
    pub b_showing_season_level: bool,
    /// StructProperty (array dim 1)
    pub player_name_custom_override: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_hiding_other_players_names: bool,
    /// BoolProperty (array dim 1)
    pub b_is_talking: bool,
    /// BoolProperty (array dim 1)
    pub b_is_muted: bool,
    /// StructProperty (array dim 1)
    pub on_persistence_error_type_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub metric_information: Vec<u8>,
    /// StructProperty (array dim 1)
    pub simple_metric_information: Vec<u8>,
    /// RawProperty (array dim 1)
    pub seconds_alive: Vec<u8>,
    /// RawProperty (array dim 1)
    pub time_of_pawn_creation: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_disconnected: bool,
    /// ObjectProperty (array dim 1)
    pub game_mode_icon: NetGuid,
    /// StructProperty (array dim 1)
    pub death_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub change_team_info: Vec<u8>,
    /// StructProperty (array dim 1)
    pub resurrection_chip_available: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_resurrecting_now: bool,
    /// BoolProperty (array dim 1)
    pub b_respawning_from_respawn_data: bool,
    /// RawProperty (array dim 1)
    pub reboot_counter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub interacting_reboot_van: Vec<u8>,
    /// RawProperty (array dim 1)
    pub match_abandon_state: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_an_athena_game_participant: bool,
    /// BoolProperty (array dim 1)
    pub b_is_contributing_to_overbudget_heatmap: bool,
    /// StructProperty (array dim 1)
    pub bot_unique_id: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_preserve_squad: bool,
    /// RawProperty (array dim 1)
    pub keep_playing_together_voting_status: Vec<u8>,
    /// StrProperty (array dim 1)
    pub keep_playing_together_matchmaking_region: String,
    /// ByteProperty (array dim 1)
    pub initial_squad_size: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub squad_size_increments: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub squad_size_decrements: Vec<u8>,
    /// RawProperty (array dim 1)
    pub persistence_error_type: Vec<u8>,
}

impl AFortPlayerStateAthena {
    /// Builds the replicated property block from this instance.
    pub fn to_property_bag(&self) -> ue_rep::PropertyBag {
        let mut bag = ue_rep::PropertyBag::default();
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298642, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_temporary), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_temporary),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298631, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_only_relevant_to_owner), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_only_relevant_to_owner),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298622, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_always_relevant), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_always_relevant),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298612, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_movement), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_movement),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298601, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298586, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication_for_replay), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication_for_replay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298581, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_hidden), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_hidden),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298576, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_tear_off), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_tear_off),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298565, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_force_net_addressable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_force_net_addressable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298556, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_exchanged_roles), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_exchanged_roles),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298547, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_load_on_client), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_load_on_client),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298535, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_use_owner_relevancy), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_use_owner_relevancy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298521, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_network_replays), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_network_replays),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298508, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_level_bounds), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_level_bounds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298498, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replay_rewindable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replay_rewindable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_tick_before_begin_play), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_tick_before_begin_play),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298471, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_auto_destroy_when_finished), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_auto_destroy_when_finished),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298463, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_damaged), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_damaged),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298456, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_block_input), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_block_input),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298445, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_collide_when_placing), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_collide_when_placing),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298427, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_find_camera_component_when_view_target), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_find_camera_component_when_view_target),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298405, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_generate_overlap_events_during_level_streaming), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_generate_overlap_events_during_level_streaming),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298393, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_ignores_origin_shifting), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_ignores_origin_shifting),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 7294484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_enable_auto_l_o_d_generation), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_enable_auto_l_o_d_generation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298383, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_editor_only_actor), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_editor_only_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298371, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_seamless_traveled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_seamless_traveled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154328, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicates), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicates),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298362, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_in_cluster), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_in_cluster),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298341, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_receive_tick_event_on_dedicated_server), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_receive_tick_event_on_dedicated_server),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154335, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_using_registered_sub_object_list), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_using_registered_sub_object_list),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298329, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_enable_collision), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_enable_collision),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298317, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_is_being_destroyed), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_is_being_destroyed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298304, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_async_physics_tick_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_async_physics_tick_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298273, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.custom_time_dilation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216500, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.net_driver_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 434057, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.input_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216447, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216435, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.min_net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216428, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_priority),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 13584243, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.instigator),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216408, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.root_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1139026, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.score),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21791406, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.engine_message_class),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 489868, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.ability_system_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1136718, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.max_health),
        );
        bag
    }
}

/// Replicates `AFortGameStateAthena` (extends `AFortGameStateZone`).
#[derive(Default)]
pub struct AFortGameStateAthena {
    /// StructProperty (array dim 1)
    pub primary_actor_tick: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_net_temporary: bool,
    /// BoolProperty (array dim 1)
    pub b_only_relevant_to_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_always_relevant: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_movement: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication_for_replay: bool,
    /// BoolProperty (array dim 1)
    pub b_hidden: bool,
    /// BoolProperty (array dim 1)
    pub b_tear_off: bool,
    /// BoolProperty (array dim 1)
    pub b_force_net_addressable: bool,
    /// BoolProperty (array dim 1)
    pub b_exchanged_roles: bool,
    /// BoolProperty (array dim 1)
    pub b_net_load_on_client: bool,
    /// BoolProperty (array dim 1)
    pub b_net_use_owner_relevancy: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_network_replays: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_level_bounds: bool,
    /// BoolProperty (array dim 1)
    pub b_replay_rewindable: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_tick_before_begin_play: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_destroy_when_finished: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_damaged: bool,
    /// BoolProperty (array dim 1)
    pub b_block_input: bool,
    /// BoolProperty (array dim 1)
    pub b_collide_when_placing: bool,
    /// BoolProperty (array dim 1)
    pub b_find_camera_component_when_view_target: bool,
    /// BoolProperty (array dim 1)
    pub b_generate_overlap_events_during_level_streaming: bool,
    /// BoolProperty (array dim 1)
    pub b_ignores_origin_shifting: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_auto_l_o_d_generation: bool,
    /// BoolProperty (array dim 1)
    pub b_is_editor_only_actor: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_seamless_traveled: bool,
    /// BoolProperty (array dim 1)
    pub b_replicates: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_in_cluster: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_receive_tick_event_on_dedicated_server: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_using_registered_sub_object_list: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_enable_collision: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_is_being_destroyed: bool,
    /// BoolProperty (array dim 1)
    pub b_async_physics_tick_enabled: bool,
    /// RawProperty (array dim 1)
    pub update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub remote_role: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub initial_life_span: f32,
    /// FloatProperty (array dim 1)
    pub custom_time_dilation: f32,
    /// RawProperty (array dim 1)
    pub ray_tracing_group_id: Vec<u8>,
    /// StructProperty (array dim 1)
    pub attachment_replication: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_movement: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub owner: NetGuid,
    /// NameProperty (array dim 1)
    pub net_driver_name: FName,
    /// RawProperty (array dim 1)
    pub role: Vec<u8>,
    /// RawProperty (array dim 1)
    pub net_dormancy: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_collision_handling_method: Vec<u8>,
    /// RawProperty (array dim 1)
    pub auto_receive_input: Vec<u8>,
    /// RawProperty (array dim 1)
    pub input_priority: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub input_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub net_cull_distance_squared: f32,
    /// RawProperty (array dim 1)
    pub net_tag: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub min_net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub net_priority: f32,
    /// RawProperty (array dim 1)
    pub physics_replication_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub instigator: NetGuid,
    /// ArrayProperty (array dim 1)
    pub children: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub root_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub layers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub parent_component: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_any_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_point_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_radial_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_begin_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_end_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_clicked: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_released: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_begin: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_end: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_enter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_leave: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_hit: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_destroyed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_play: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub instance_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub blueprint_created_components: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub game_mode_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub authority_game_mode: NetGuid,
    /// ObjectProperty (array dim 1)
    pub spectator_class: NetGuid,
    /// ArrayProperty (array dim 1)
    pub player_array: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_replicated_has_begun_play: bool,
    /// FloatProperty (array dim 1)
    pub replicated_world_time_seconds: f32,
    /// FloatProperty (array dim 1)
    pub replicated_world_time_seconds_double: f32,
    /// FloatProperty (array dim 1)
    pub server_world_time_seconds_delta: f32,
    /// FloatProperty (array dim 1)
    pub server_world_time_seconds_update_frequency: f32,
    /// NameProperty (array dim 1)
    pub match_state: FName,
    /// NameProperty (array dim 1)
    pub previous_match_state: FName,
    /// RawProperty (array dim 1)
    pub elapsed_time: Vec<u8>,
    /// StructProperty (array dim 1)
    pub fort_time_of_day_manager: Vec<u8>,
    /// StrProperty (array dim 1)
    pub current_w_u_i_d: String,
    /// RawProperty (array dim 1)
    pub par_time: Vec<u8>,
    /// RawProperty (array dim 1)
    pub world_level: Vec<u8>,
    /// RawProperty (array dim 1)
    pub crafting_bonus: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub current_ready_to_continue_timer: f32,
    /// RawProperty (array dim 1)
    pub team_count: Vec<u8>,
    /// StructProperty (array dim 1)
    pub matchmaking_link_id: Vec<u8>,
    /// StrProperty (array dim 1)
    pub matchmaking_link_type: String,
    /// ObjectProperty (array dim 1)
    pub poi_manager: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_d_b_n_o_enabled_for_game_mode: bool,
    /// BoolProperty (array dim 1)
    pub b_skip_world_save: bool,
    /// BoolProperty (array dim 1)
    pub b_show_loading_screen_until_all_level_are_loaded: bool,
    /// BoolProperty (array dim 1)
    pub b_fishing_collection_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_character_collection_enabled: bool,
    /// FloatProperty (array dim 1)
    pub match_start_time: f32,
    /// FloatProperty (array dim 1)
    pub real_match_start_time: f32,
    /// BoolProperty (array dim 1)
    pub b_player_respawning_blocked_temporarily: bool,
    /// FloatProperty (array dim 1)
    pub replicated_world_real_time_seconds_double: f32,
    /// FloatProperty (array dim 1)
    pub server_world_real_time_seconds_delta: f32,
    /// ArrayProperty (array dim 1)
    pub additional_playlist_levels_streamed: Vec<u8>,
    /// RawProperty (array dim 1)
    pub world_days_elapsed: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub feedback_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mission_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub announcement_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub scripted_action_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub lobby_game_state: NetGuid,
    /// ObjectProperty (array dim 1)
    pub world_manager: NetGuid,
    /// RawProperty (array dim 1)
    pub gameplay_state: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub music_manager_subclass: NetGuid,
    /// ObjectProperty (array dim 1)
    pub music_manager_bank: NetGuid,
    /// ObjectProperty (array dim 1)
    pub fort_ambient_audio_controller_class: NetGuid,
    /// StrProperty (array dim 1)
    pub game_session_id: String,
    /// ArrayProperty (array dim 1)
    pub managed_char_movement_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub managed_anim_pawns: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub pawn_for_replay_relevancy: NetGuid,
    /// ObjectProperty (array dim 1)
    pub recorder_player_state: NetGuid,
    /// ArrayProperty (array dim 1)
    pub managed_char_movement_components_copy: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub time_of_day_callbacks: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub f_x_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub wind_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub destruction_graph: NetGuid,
    /// ArrayProperty (array dim 1)
    pub teams: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_skip_team_replication: bool,
    /// ArrayProperty (array dim 1)
    pub pending_team_change_requests: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_allow_pending_team_change_requests: bool,
    /// StructProperty (array dim 1)
    pub on_poi_manager_replicated_event: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub global_ability_targeting_actor: NetGuid,
    /// ArrayProperty (array dim 1)
    pub applied_homebase_data_array: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_all_additional_playlist_levels_loaded_dynamic_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_all_additional_playlist_levels_visible_dynamic_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub loot_info: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub treasure_chest_infos: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub ammo_box_infos: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub unplayable_hitch_threshold_in_ms: f32,
    /// RawProperty (array dim 1)
    pub max_unplayable_hitches_to_tolerate: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_quest_manager: NetGuid,
    /// RawProperty (array dim 1)
    pub pawn_i_d_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub waiting_to_leave_zone_time_left: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub hostility_meter_percent: f32,
    /// FloatProperty (array dim 1)
    pub intensity_percent: f32,
    /// RawProperty (array dim 1)
    pub spawn_points_cap: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_points_allocated: Vec<u8>,
    /// RawProperty (array dim 1)
    pub max_total_a_i: Vec<u8>,
    /// RawProperty (array dim 1)
    pub max_encounter_a_i: Vec<u8>,
    /// RawProperty (array dim 1)
    pub max_encounter_s_p: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_montage_map: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub all_spawn_group_upgrade_modifier_defs: Vec<u8>,
    /// RawProperty (array dim 1)
    pub completion_result: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub player_building_skill_level: f32,
    /// ArrayProperty (array dim 1)
    pub player_shared_max_trap_attributes: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub gameplay_mutator_observers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub explicit_globally_blocked_ability_tags: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_invites_restricted: bool,
    /// BoolProperty (array dim 1)
    pub b_d_b_n_o_death_enabled: bool,
    /// RawProperty (array dim 1)
    pub server_gameplay_tag_index_hash: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_disconnect_on_server_gameplay_tag_index_hash_mismatch: bool,
    /// StructProperty (array dim 1)
    pub on_completion_result_event: Vec<u8>,
    /// RawProperty (array dim 1)
    pub total_player_structures: Vec<u8>,
    /// RawProperty (array dim 1)
    pub max_player_structures: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_global_cease_fire: bool,
    /// ObjectProperty (array dim 1)
    pub global_environment_ability_actor: NetGuid,
    /// ArrayProperty (array dim 1)
    pub global_gameplay_event_listeners: Vec<u8>,
    /// StructProperty (array dim 1)
    pub active_gameplay_modifiers: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_support_runtime_shutdown_of_gameplay_modifiers: bool,
    /// ObjectProperty (array dim 1)
    pub structural_support_system: NetGuid,
    /// StructProperty (array dim 1)
    pub zone_difficulty_info_row: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub zone_theme: NetGuid,
    /// StructProperty (array dim 1)
    pub mission_generator_class: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub mission_rewards: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub difficulty_increase_rewards: Vec<u8>,
    /// StructProperty (array dim 1)
    pub mission_alert_data: Vec<u8>,
    /// StructProperty (array dim 1)
    pub managed_object_data: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub client_preload_mission_classes: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub threat_visuals_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub threat_particle_actor: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_draw_run_variation_debug: bool,
    /// ArrayProperty (array dim 1)
    pub pawn_variation_list: Vec<u8>,
    /// RawProperty (array dim 1)
    pub variation_index: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub game_difficulty: f32,
    /// BoolProperty (array dim 1)
    pub b_is_group_content: bool,
    /// RawProperty (array dim 1)
    pub difficulty_increase_reward_tier: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_allowed_to_update_backend_difficulty: bool,
    /// BoolProperty (array dim 1)
    pub b_allowed_to_override_backend_rewards: bool,
    /// ArrayProperty (array dim 1)
    pub all_player_buildable_classes: Vec<u8>,
    /// MapProperty (array dim 1)
    pub all_player_buildable_classes_index_lookup: Vec<u8>,
    /// StructProperty (array dim 1)
    pub player_buildable_classes: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub u_i_map_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub character_cosmetic_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub skin_weight_manager: NetGuid,
    /// StructProperty (array dim 1)
    pub on_score_totals_changed: Vec<u8>,
    /// NameProperty (array dim 1)
    pub scoring_table_row_name: FName,
    /// RawProperty (array dim 1)
    pub total_combat_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub total_building_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub total_utility_score: Vec<u8>,
    /// StrProperty (array dim 1)
    pub theater_unique_id: String,
    /// StrProperty (array dim 1)
    pub mission_log_debug_string: String,
    /// BoolProperty (array dim 1)
    pub b_allow_building_cost_mods: bool,
    /// BoolProperty (array dim 1)
    pub b_free_building_repairs: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_building_at_layout_requirements: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_building_without_layout_requirements: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_layout_requirements_feature: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_building_through_blocking_objects: bool,
    /// BoolProperty (array dim 1)
    pub b_should_pre_cache_player_buildable_classes: bool,
    /// RawProperty (array dim 1)
    pub num_survivors_spawned: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_survivors_dead: Vec<u8>,
    /// RawProperty (array dim 1)
    pub num_survivors_rescued: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_num_survivors_rescued_changed_delegate: Vec<u8>,
    /// RawProperty (array dim 1)
    pub server_stability: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub gameplay_votes_array: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub creative_portal_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub creative_real_estate_plot_manager: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_use_max_backpack_size: bool,
    /// ObjectProperty (array dim 1)
    pub affiliation_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub surface_override_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub post_game_u_i_info: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_can_build_on_water_global: bool,
    /// BoolProperty (array dim 1)
    pub b_block_build_on_water_global: bool,
    /// StructProperty (array dim 1)
    pub on_new_content_update_message_recieved: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_new_screen_log_message_received: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_grass_fire_bounds_update_enabled: bool,
    /// BoolProperty (array dim 1)
    pub b_can_spawn_loot: bool,
    /// ObjectProperty (array dim 1)
    pub athena_game_data_table: NetGuid,
    /// ArrayProperty (array dim 1)
    pub athena_game_data_reset_rows: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub reset_athena_game_data_table: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_is_using_download_on_demand: bool,
    /// BoolProperty (array dim 1)
    pub b_wants_holdover_plugin_on_client: bool,
    /// BoolProperty (array dim 1)
    pub b_disconnect_on_content_beacon_error: bool,
    /// StructProperty (array dim 1)
    pub on_current_playlist_loaded: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_playlist_data_is_loaded: bool,
    /// BoolProperty (array dim 1)
    pub b_playlist_data_is_actively_loading: bool,
    /// SetProperty (array dim 1)
    pub full_screen_map_blockers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub all_winners_announced: Vec<u8>,
    /// StructProperty (array dim 1)
    pub winner_info_display_ready_c_n: Vec<u8>,
    /// StructProperty (array dim 1)
    pub countdown_tick: Vec<u8>,
    /// StructProperty (array dim 1)
    pub countdown_started: Vec<u8>,
    /// StructProperty (array dim 1)
    pub countdown_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub countdown_stopped: Vec<u8>,
    /// StructProperty (array dim 1)
    pub final_countdown_tick: Vec<u8>,
    /// StructProperty (array dim 1)
    pub final_countdown_started: Vec<u8>,
    /// StructProperty (array dim 1)
    pub final_countdown_finished: Vec<u8>,
    /// StructProperty (array dim 1)
    pub current_high_score_updated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_goal_score_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pickup_spawned_and_ready: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pickup_destroy: Vec<u8>,
    /// StructProperty (array dim 1)
    pub game_mode_message_request: Vec<u8>,
    /// StructProperty (array dim 1)
    pub context_tutorial_game_mode_message_request: Vec<u8>,
    /// StructProperty (array dim 1)
    pub hide_game_mode_message_request: Vec<u8>,
    /// StructProperty (array dim 1)
    pub game_mode_message_success: Vec<u8>,
    /// StructProperty (array dim 1)
    pub show_game_mode_message: Vec<u8>,
    /// StructProperty (array dim 1)
    pub hide_game_mode_message: Vec<u8>,
    /// StructProperty (array dim 1)
    pub show_marker_game_mode: Vec<u8>,
    /// StructProperty (array dim 1)
    pub hide_marker_game_mode: Vec<u8>,
    /// StructProperty (array dim 1)
    pub reposition_game_mode_message: Vec<u8>,
    /// StructProperty (array dim 1)
    pub set_default_position_game_mode_message: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_player_left_creative_island: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_player_joined_creative_island: Vec<u8>,
    /// StructProperty (array dim 1)
    pub mutator_generic_integer_updated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub mutator_gameplay_event: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_force_team_score_placement_on_death: bool,
    /// BoolProperty (array dim 1)
    pub b_sky_tubes_shutting_down: bool,
    /// BoolProperty (array dim 1)
    pub b_sky_tubes_disabled: bool,
    /// RawProperty (array dim 1)
    pub server_changelist_number: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub special_actor_data: NetGuid,
    /// ObjectProperty (array dim 1)
    pub repl_override_data: NetGuid,
    /// ArrayProperty (array dim 1)
    pub building_actor_classes: Vec<u8>,
    /// StructProperty (array dim 1)
    pub winner_announced: Vec<u8>,
    /// StructProperty (array dim 1)
    pub winning_team_announced: Vec<u8>,
    /// StructProperty (array dim 1)
    pub winning_score_determined: Vec<u8>,
    /// StructProperty (array dim 1)
    pub active_team_array_built_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_players_left_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_teams_left_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_win_condition_met_c_n: Vec<u8>,
    /// StructProperty (array dim 1)
    pub update_named_poi_color_delegate: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_skip_winner_announced: bool,
    /// BoolProperty (array dim 1)
    pub b_stop_building_healing_on_damage: bool,
    /// FloatProperty (array dim 1)
    pub end_game_start_time: f32,
    /// FloatProperty (array dim 1)
    pub end_game_kick_player_time: f32,
    /// RawProperty (array dim 1)
    pub total_players: Vec<u8>,
    /// RawProperty (array dim 1)
    pub players_left: Vec<u8>,
    /// RawProperty (array dim 1)
    pub players_loaded: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub client_vehicle_classes_to_load: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub client_item_defs_to_load: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub predicted_projectiles: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub remaining_focal_point_actor_duration: f32,
    /// ObjectProperty (array dim 1)
    pub focal_point_actor: NetGuid,
    /// FloatProperty (array dim 1)
    pub focal_point_rotation_interp_speed: f32,
    /// StructProperty (array dim 1)
    pub focal_point_offset: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub focal_point_f_o_v: f32,
    /// BoolProperty (array dim 1)
    pub b_cheat_respawn_enabled: bool,
    /// ArrayProperty (array dim 1)
    pub team_x_players_left: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub winning_player_list: Vec<u8>,
    /// RawProperty (array dim 1)
    pub teams_left: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub winning_teams_c_n: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub server_to_client_preload_list: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub default_battle_bus: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_allow_user_picked_cosmetic_battle_bus: bool,
    /// ArrayProperty (array dim 1)
    pub team_flight_paths: Vec<u8>,
    /// StructProperty (array dim 1)
    pub flight_path_mid_line: Vec<u8>,
    /// StructProperty (array dim 1)
    pub drop_zone_center: Vec<u8>,
    /// StructProperty (array dim 1)
    pub flight_path_selection_center: Vec<u8>,
    /// StructProperty (array dim 1)
    pub utc_time_started_match: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_large_team_game: bool,
    /// ObjectProperty (array dim 1)
    pub winning_player_state: NetGuid,
    /// RawProperty (array dim 1)
    pub winning_team: Vec<u8>,
    /// RawProperty (array dim 1)
    pub winning_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_high_score: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_high_score_team: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub supply_drop_wave_started_sound_cue: NetGuid,
    /// ArrayProperty (array dim 1)
    pub kill_feed_entry: Vec<u8>,
    /// StructProperty (array dim 1)
    pub kill_feed_updated: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub spectator_array: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub party_member_spectator_array: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_storm_reached_final_position: bool,
    /// RawProperty (array dim 1)
    pub friendly_fire_type: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub spectate_a_party_member_available: bool,
    /// StructProperty (array dim 1)
    pub game_member_info_array: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub active_team_nums: Vec<u8>,
    /// RawProperty (array dim 1)
    pub current_playlist_id: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub minimap_background_m_i_d: NetGuid,
    /// ObjectProperty (array dim 1)
    pub minimap_circle_m_i_d: NetGuid,
    /// ObjectProperty (array dim 1)
    pub minimap_next_circle_m_i_d: NetGuid,
    /// ObjectProperty (array dim 1)
    pub full_map_circle_m_i_d: NetGuid,
    /// ObjectProperty (array dim 1)
    pub full_map_next_circle_m_i_d: NetGuid,
    /// StructProperty (array dim 1)
    pub minimap_safe_zone_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub minimap_circle_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub minimap_next_circle_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub full_map_circle_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub full_map_next_circle_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub minimap_safe_zone_final_pos_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub aircraft_path_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub aircraft_midline_path_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub aircraft_path_team_indicator_brush: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub mini_map_background_drawing_material: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mini_map_circle_drawing_material: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mini_map_next_circle_drawing_material: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mini_map_radius_tracker_circle_drawing_material: NetGuid,
    /// NameProperty (array dim 1)
    pub radius_tracker_circle_center_and_radius_parameter_name: FName,
    /// NameProperty (array dim 1)
    pub radius_tracker_circle_color_parameter_name: FName,
    /// ArrayProperty (array dim 1)
    pub dynamic_shadows: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub dynamic_lands: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub map_info: NetGuid,
    /// ObjectProperty (array dim 1)
    pub minimap_m_p_c: NetGuid,
    /// ObjectProperty (array dim 1)
    pub broadcast_spectator_info: NetGuid,
    /// ObjectProperty (array dim 1)
    pub splatter_grid_system: NetGuid,
    /// ObjectProperty (array dim 1)
    pub customizations_preloader: NetGuid,
    /// ArrayProperty (array dim 1)
    pub a_i_character_parts_preload_data: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub a_i_pawn_customization_preload_data: Vec<u8>,
    /// StrProperty (array dim 1)
    pub reason_were_in_setup_phase: String,
    /// RawProperty (array dim 1)
    pub event_tournament_round: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_custom_match: bool,
    /// StructProperty (array dim 1)
    pub current_playlist_info: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub additional_required_verse_paths: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_has_additional_required_verse_paths: bool,
    /// ObjectProperty (array dim 1)
    pub lobby_sound_mix: NetGuid,
    /// RawProperty (array dim 1)
    pub total_players_bots: Vec<u8>,
    /// RawProperty (array dim 1)
    pub player_bots_left: Vec<u8>,
    /// RawProperty (array dim 1)
    pub lobby_action: Vec<u8>,
    /// StructProperty (array dim 1)
    pub mutator_event_data: Vec<u8>,
    /// StructProperty (array dim 1)
    pub mutator_object_data_array: Vec<u8>,
    /// RawProperty (array dim 1)
    pub int32_t: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub gameplay_mutator_a_i: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mutator_list_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub default_glider_redeploy_can_redeploy: f32,
    /// FloatProperty (array dim 1)
    pub default_redeploy_glider_lateral_velocity_mult: f32,
    /// FloatProperty (array dim 1)
    pub default_redeploy_glider_height_limit: f32,
    /// FloatProperty (array dim 1)
    pub default_parachute_deploy_trace_for_ground_distance: f32,
    /// FloatProperty (array dim 1)
    pub default_allow_neutral_wall_editing: f32,
    /// FloatProperty (array dim 1)
    pub signal_in_storm_regen_speed: f32,
    /// FloatProperty (array dim 1)
    pub signal_in_storm_lost_speed: f32,
    /// FloatProperty (array dim 1)
    pub storm_c_n_damage_vulnerability_level0: f32,
    /// FloatProperty (array dim 1)
    pub storm_c_n_damage_vulnerability_level1: f32,
    /// FloatProperty (array dim 1)
    pub storm_c_n_damage_vulnerability_level2: f32,
    /// FloatProperty (array dim 1)
    pub storm_c_n_damage_vulnerability_level3: f32,
    /// StructProperty (array dim 1)
    pub mesh_network_status: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_client_volume_manager_replicated: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub volume_manager_to_use: NetGuid,
    /// ObjectProperty (array dim 1)
    pub party_rift_portal_manager_to_use: NetGuid,
    /// ObjectProperty (array dim 1)
    pub battle_royale_game_phase_logic_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub volume_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub party_rift_portal_manager: NetGuid,
    /// ObjectProperty (array dim 1)
    pub localization_service: NetGuid,
    /// ObjectProperty (array dim 1)
    pub sanitization_service: NetGuid,
    /// ObjectProperty (array dim 1)
    pub hermes_load_context: NetGuid,
    /// StructProperty (array dim 1)
    pub resurrection_enabled_row: Vec<u8>,
    /// StructProperty (array dim 1)
    pub spawn_machine_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub spawn_card_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub teammate_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_self_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_self_clamped_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_squadmate_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_squadmate_clamped_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_teammate_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_teammate_clamped_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_enemy_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_enemy_clamped_icon_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_fade_in_curve: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_fade_out_curve: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_scale_in_curve: Vec<u8>,
    /// StructProperty (array dim 1)
    pub elimination_scale_out_curve: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub elimination_marker_h_u_d_max_distance: f32,
    /// FloatProperty (array dim 1)
    pub elimination_marker_h_u_d_z_offset: f32,
    /// StructProperty (array dim 1)
    pub golden_poi_location_tags: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub unicorn_driver: NetGuid,
    /// ArrayProperty (array dim 1)
    pub active_event_names_at_playlist_load: Vec<u8>,
    /// StructProperty (array dim 1)
    pub new_item_during_warmup_weight_add_mod: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub smoothed_world_time_seconds: f32,
    /// FloatProperty (array dim 1)
    pub smoothed_world_time_seconds_drift: f32,
    /// StructProperty (array dim 1)
    pub rolled_loot_group_tags: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_environment_damage_blocked: bool,
    /// ArrayProperty (array dim 1)
    pub reticulated_spline_definitions: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub reticulated_spline_ids: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub storm_shields: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_damage_combo_h_u_d_enabled: bool,
    /// RawProperty (array dim 1)
    pub damage_combo_h_u_d_min_hits: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_enable_matches_proxy: bool,
    /// StrProperty (array dim 1)
    pub matches_proxy_match_id: String,
    /// StructProperty (array dim 1)
    pub end_game_time_dilation_complete_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub delay_movement_input: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub delay_movement_input_replicated: f32,
    /// BoolProperty (array dim 1)
    pub b_crafting_enabled: bool,
    /// MapProperty (array dim 1)
    pub bus_driver_messages: Vec<u8>,
}

impl AFortGameStateAthena {
    /// Builds the replicated property block from this instance.
    pub fn to_property_bag(&self) -> ue_rep::PropertyBag {
        let mut bag = ue_rep::PropertyBag::default();
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298642, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_temporary), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_temporary),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298631, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_only_relevant_to_owner), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_only_relevant_to_owner),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298622, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_always_relevant), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_always_relevant),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298612, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_movement), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_movement),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298601, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298586, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication_for_replay), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication_for_replay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298581, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_hidden), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_hidden),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298576, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_tear_off), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_tear_off),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298565, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_force_net_addressable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_force_net_addressable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298556, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_exchanged_roles), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_exchanged_roles),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298547, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_load_on_client), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_load_on_client),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298535, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_use_owner_relevancy), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_use_owner_relevancy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298521, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_network_replays), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_network_replays),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298508, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_level_bounds), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_level_bounds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298498, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replay_rewindable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replay_rewindable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_tick_before_begin_play), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_tick_before_begin_play),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298471, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_auto_destroy_when_finished), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_auto_destroy_when_finished),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298463, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_damaged), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_damaged),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298456, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_block_input), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_block_input),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298445, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_collide_when_placing), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_collide_when_placing),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298427, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_find_camera_component_when_view_target), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_find_camera_component_when_view_target),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298405, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_generate_overlap_events_during_level_streaming), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_generate_overlap_events_during_level_streaming),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298393, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_ignores_origin_shifting), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_ignores_origin_shifting),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 7294484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_enable_auto_l_o_d_generation), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_enable_auto_l_o_d_generation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298383, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_editor_only_actor), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_editor_only_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298371, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_seamless_traveled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_seamless_traveled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154328, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicates), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicates),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298362, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_in_cluster), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_in_cluster),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298341, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_receive_tick_event_on_dedicated_server), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_receive_tick_event_on_dedicated_server),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154335, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_using_registered_sub_object_list), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_using_registered_sub_object_list),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298329, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_enable_collision), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_enable_collision),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298317, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_is_being_destroyed), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_is_being_destroyed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298304, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_async_physics_tick_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_async_physics_tick_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298273, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.custom_time_dilation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216500, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.net_driver_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 434057, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.input_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216447, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216435, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.min_net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216428, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_priority),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 13584243, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.instigator),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216408, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.root_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274990, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.authority_game_mode),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21791300, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.spectator_class),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274970, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicated_has_begun_play), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicated_has_begun_play),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274956, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.replicated_world_time_seconds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274939, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.replicated_world_time_seconds_double),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274924, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.server_world_time_seconds_delta),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22274904, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.server_world_time_seconds_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21791463, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.match_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22275000, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.previous_match_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21956472, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.current_w_u_i_d.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434401, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.current_ready_to_continue_timer),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21956420, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.matchmaking_link_type.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434374, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.poi_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434361, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_d_b_n_o_enabled_for_game_mode), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_d_b_n_o_enabled_for_game_mode),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434353, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_skip_world_save), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_skip_world_save),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434332, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_show_loading_screen_until_all_level_are_loaded), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_show_loading_screen_until_all_level_are_loaded),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434318, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_fishing_collection_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_fishing_collection_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434303, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_character_collection_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_character_collection_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434295, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.match_start_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434285, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.real_match_start_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434266, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_player_respawning_blocked_temporarily), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_player_respawning_blocked_temporarily),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434247, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.replicated_world_real_time_seconds_double),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434230, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.server_world_real_time_seconds_delta),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 14855217, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.feedback_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 7160611, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.mission_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434179, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.announcement_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434167, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.scripted_action_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434159, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.lobby_game_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434152, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.world_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434141, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.music_manager_subclass),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434132, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.music_manager_bank),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434115, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.fort_ambient_audio_controller_class),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434107, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.game_session_id.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434070, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.pawn_for_replay_relevancy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22434059, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.recorder_player_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22433999, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.f_x_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 5556536, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.wind_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22433990, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.destruction_graph),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22433979, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_skip_team_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_skip_team_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22433930, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_pending_team_change_requests), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_pending_team_change_requests),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22433878, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.global_ability_targeting_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22352989, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.unplayable_hitch_threshold_in_ms),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 637011, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_quest_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841233, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.hostility_meter_percent),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841224, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.intensity_percent),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841139, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.player_building_skill_level),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841082, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_invites_restricted), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_invites_restricted),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841072, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_d_b_n_o_death_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_d_b_n_o_death_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22841033, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_disconnect_on_server_gameplay_tag_index_hash_mismatch), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_disconnect_on_server_gameplay_tag_index_hash_mismatch),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840968, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_global_cease_fire), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_global_cease_fire),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840952, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.global_environment_ability_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840838, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_support_runtime_shutdown_of_gameplay_modifiers), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_support_runtime_shutdown_of_gameplay_modifiers),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840825, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.structural_support_system),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840807, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.zone_theme),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840681, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.threat_visuals_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840670, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.threat_particle_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22840658, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_draw_run_variation_debug), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_draw_run_variation_debug),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22758140, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.game_difficulty),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22758131, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_group_content), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_group_content),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22758098, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allowed_to_update_backend_difficulty), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allowed_to_update_backend_difficulty),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22758081, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allowed_to_override_backend_rewards), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allowed_to_override_backend_rewards),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757999, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.u_i_map_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757986, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.character_cosmetic_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757976, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.skin_weight_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757933, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.scoring_table_row_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757895, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.theater_unique_id.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757883, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.mission_log_debug_string.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757871, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_cost_mods), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_cost_mods),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757860, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_free_building_repairs), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_free_building_repairs),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757842, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_at_layout_requirements), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_at_layout_requirements),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757821, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_without_layout_requirements), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_without_layout_requirements),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22757804, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_layout_requirements_feature), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_layout_requirements_feature),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050152, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_through_blocking_objects), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_through_blocking_objects),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22679151, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_should_pre_cache_player_buildable_classes), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_should_pre_cache_player_buildable_classes),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22678910, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_portal_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22678894, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.creative_real_estate_plot_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22678883, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_max_backpack_size), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_max_backpack_size),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22678873, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.affiliation_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22678860, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.surface_override_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050171, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_build_on_water_global), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_build_on_water_global),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 616347, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.splatter_grid_system),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482981, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.gameplay_mutator_a_i),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 22114944, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.mutator_list_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482964, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.default_glider_redeploy_can_redeploy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482943, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.default_redeploy_glider_lateral_velocity_mult),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482926, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.default_redeploy_glider_height_limit),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482903, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.default_parachute_deploy_trace_for_ground_distance),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482887, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.default_allow_neutral_wall_editing),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482874, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.signal_in_storm_regen_speed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482862, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.signal_in_storm_lost_speed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482845, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.storm_c_n_damage_vulnerability_level0),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482828, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.storm_c_n_damage_vulnerability_level1),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482811, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.storm_c_n_damage_vulnerability_level2),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482794, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.storm_c_n_damage_vulnerability_level3),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482739, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.volume_manager_to_use),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482724, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.party_rift_portal_manager_to_use),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482707, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.battle_royale_game_phase_logic_class),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482699, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.volume_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482687, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.party_rift_portal_manager),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482676, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.localization_service),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482665, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.sanitization_service),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482655, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.hermes_load_context),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482413, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.elimination_marker_h_u_d_max_distance),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482398, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.elimination_marker_h_u_d_z_offset),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 727295, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.unicorn_driver),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482340, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.smoothed_world_time_seconds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482324, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.smoothed_world_time_seconds_drift),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482299, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_environment_damage_blocked), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_environment_damage_blocked),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482280, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_damage_combo_h_u_d_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_damage_combo_h_u_d_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1050183, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_enable_matches_proxy), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_enable_matches_proxy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482257, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.matches_proxy_match_id.clone()),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482188, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.delay_movement_input_replicated),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23482179, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_crafting_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_crafting_enabled),
        );
        bag
    }
}

/// Replicates `AFortPawn` (extends `AFGF_Character`).
#[derive(Default)]
pub struct AFortPawn {
    /// StructProperty (array dim 1)
    pub primary_actor_tick: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_net_temporary: bool,
    /// BoolProperty (array dim 1)
    pub b_only_relevant_to_owner: bool,
    /// BoolProperty (array dim 1)
    pub b_always_relevant: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_movement: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication: bool,
    /// BoolProperty (array dim 1)
    pub b_call_pre_replication_for_replay: bool,
    /// BoolProperty (array dim 1)
    pub b_hidden: bool,
    /// BoolProperty (array dim 1)
    pub b_tear_off: bool,
    /// BoolProperty (array dim 1)
    pub b_force_net_addressable: bool,
    /// BoolProperty (array dim 1)
    pub b_exchanged_roles: bool,
    /// BoolProperty (array dim 1)
    pub b_net_load_on_client: bool,
    /// BoolProperty (array dim 1)
    pub b_net_use_owner_relevancy: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_network_replays: bool,
    /// BoolProperty (array dim 1)
    pub b_relevant_for_level_bounds: bool,
    /// BoolProperty (array dim 1)
    pub b_replay_rewindable: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_tick_before_begin_play: bool,
    /// BoolProperty (array dim 1)
    pub b_auto_destroy_when_finished: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_damaged: bool,
    /// BoolProperty (array dim 1)
    pub b_block_input: bool,
    /// BoolProperty (array dim 1)
    pub b_collide_when_placing: bool,
    /// BoolProperty (array dim 1)
    pub b_find_camera_component_when_view_target: bool,
    /// BoolProperty (array dim 1)
    pub b_generate_overlap_events_during_level_streaming: bool,
    /// BoolProperty (array dim 1)
    pub b_ignores_origin_shifting: bool,
    /// BoolProperty (array dim 1)
    pub b_enable_auto_l_o_d_generation: bool,
    /// BoolProperty (array dim 1)
    pub b_is_editor_only_actor: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_seamless_traveled: bool,
    /// BoolProperty (array dim 1)
    pub b_replicates: bool,
    /// BoolProperty (array dim 1)
    pub b_can_be_in_cluster: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_receive_tick_event_on_dedicated_server: bool,
    /// BoolProperty (array dim 1)
    pub b_replicate_using_registered_sub_object_list: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_enable_collision: bool,
    /// BoolProperty (array dim 1)
    pub b_actor_is_being_destroyed: bool,
    /// BoolProperty (array dim 1)
    pub b_async_physics_tick_enabled: bool,
    /// RawProperty (array dim 1)
    pub update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub default_update_overlaps_method_during_level_streaming: Vec<u8>,
    /// RawProperty (array dim 1)
    pub remote_role: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub initial_life_span: f32,
    /// FloatProperty (array dim 1)
    pub custom_time_dilation: f32,
    /// RawProperty (array dim 1)
    pub ray_tracing_group_id: Vec<u8>,
    /// StructProperty (array dim 1)
    pub attachment_replication: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_movement: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub owner: NetGuid,
    /// NameProperty (array dim 1)
    pub net_driver_name: FName,
    /// RawProperty (array dim 1)
    pub role: Vec<u8>,
    /// RawProperty (array dim 1)
    pub net_dormancy: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_collision_handling_method: Vec<u8>,
    /// RawProperty (array dim 1)
    pub auto_receive_input: Vec<u8>,
    /// RawProperty (array dim 1)
    pub input_priority: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub input_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub net_cull_distance_squared: f32,
    /// RawProperty (array dim 1)
    pub net_tag: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub min_net_update_frequency: f32,
    /// FloatProperty (array dim 1)
    pub net_priority: f32,
    /// RawProperty (array dim 1)
    pub physics_replication_mode: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub instigator: NetGuid,
    /// ArrayProperty (array dim 1)
    pub children: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub root_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub layers: Vec<u8>,
    /// StructProperty (array dim 1)
    pub parent_component: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_any_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_point_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_take_radial_damage: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_begin_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_end_overlap: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_begin_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_cursor_over: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_clicked: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_released: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_begin: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_end: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_enter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_input_touch_leave: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_actor_hit: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_destroyed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_end_play: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub instance_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub blueprint_created_components: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_use_controller_rotation_pitch: bool,
    /// BoolProperty (array dim 1)
    pub b_use_controller_rotation_yaw: bool,
    /// BoolProperty (array dim 1)
    pub b_use_controller_rotation_roll: bool,
    /// BoolProperty (array dim 1)
    pub b_can_affect_navigation_generation: bool,
    /// BoolProperty (array dim 1)
    pub b_is_local_view_target: bool,
    /// FloatProperty (array dim 1)
    pub base_eye_height: f32,
    /// RawProperty (array dim 1)
    pub auto_possess_player: Vec<u8>,
    /// RawProperty (array dim 1)
    pub auto_possess_a_i: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub remote_view_pitch: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub a_i_controller_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub player_state: NetGuid,
    /// ObjectProperty (array dim 1)
    pub last_hit_by: NetGuid,
    /// ObjectProperty (array dim 1)
    pub controller: NetGuid,
    /// ObjectProperty (array dim 1)
    pub previous_controller: NetGuid,
    /// StructProperty (array dim 1)
    pub receive_controller_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub receive_restarted_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub control_input_vector: Vec<u8>,
    /// StructProperty (array dim 1)
    pub last_control_input_vector: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub override_input_component_class: NetGuid,
    /// ObjectProperty (array dim 1)
    pub mesh: NetGuid,
    /// ObjectProperty (array dim 1)
    pub character_movement: NetGuid,
    /// ObjectProperty (array dim 1)
    pub capsule_component: NetGuid,
    /// StructProperty (array dim 1)
    pub based_movement: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_based_movement: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub anim_root_motion_translation_scale: f32,
    /// StructProperty (array dim 1)
    pub base_translation_offset: Vec<u8>,
    /// StructProperty (array dim 1)
    pub base_rotation_offset: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub replicated_server_last_transform_update_time_stamp: f32,
    /// FloatProperty (array dim 1)
    pub replay_last_transform_update_time_stamp: f32,
    /// ByteProperty (array dim 1)
    pub replicated_movement_mode: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replicated_gravity_direction: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_in_base_replication: bool,
    /// FloatProperty (array dim 1)
    pub crouched_eye_height: f32,
    /// BoolProperty (array dim 1)
    pub b_is_crouched: bool,
    /// BoolProperty (array dim 1)
    pub b_proxy_is_jump_force_applied: bool,
    /// BoolProperty (array dim 1)
    pub b_pressed_jump: bool,
    /// BoolProperty (array dim 1)
    pub b_client_updating: bool,
    /// BoolProperty (array dim 1)
    pub b_client_was_falling: bool,
    /// BoolProperty (array dim 1)
    pub b_client_resimulate_root_motion: bool,
    /// BoolProperty (array dim 1)
    pub b_client_resimulate_root_motion_sources: bool,
    /// BoolProperty (array dim 1)
    pub b_sim_gravity_disabled: bool,
    /// BoolProperty (array dim 1)
    pub b_client_check_encroachment_on_net_update: bool,
    /// BoolProperty (array dim 1)
    pub b_server_move_ignore_root_motion: bool,
    /// BoolProperty (array dim 1)
    pub b_was_jumping: bool,
    /// FloatProperty (array dim 1)
    pub jump_key_hold_time: f32,
    /// FloatProperty (array dim 1)
    pub jump_force_time_remaining: f32,
    /// FloatProperty (array dim 1)
    pub proxy_jump_force_started_time: f32,
    /// FloatProperty (array dim 1)
    pub jump_max_hold_time: f32,
    /// RawProperty (array dim 1)
    pub jump_max_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub jump_current_count: Vec<u8>,
    /// RawProperty (array dim 1)
    pub jump_current_count_pre_jump: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_reached_jump_apex: Vec<u8>,
    /// StructProperty (array dim 1)
    pub landed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub movement_mode_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_character_movement_updated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub saved_root_motion: Vec<u8>,
    /// StructProperty (array dim 1)
    pub client_root_motion_params: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub root_motion_rep_moves: Vec<u8>,
    /// StructProperty (array dim 1)
    pub rep_root_motion: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_use_base_changed: bool,
    /// BoolProperty (array dim 1)
    pub b_ignore_next_falling_damage: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_death_from_falling_damage: bool,
    /// BoolProperty (array dim 1)
    pub b_is_dying: bool,
    /// BoolProperty (array dim 1)
    pub b_played_dying: bool,
    /// BoolProperty (array dim 1)
    pub b_is_hidden_for_death: bool,
    /// BoolProperty (array dim 1)
    pub b_is_knockedback: bool,
    /// BoolProperty (array dim 1)
    pub b_is_staggered: bool,
    /// BoolProperty (array dim 1)
    pub b_can_capsule_be_used_for_targeting: bool,
    /// BoolProperty (array dim 1)
    pub b_use_line_test_for_damage_zone_bone_detection: bool,
    /// BoolProperty (array dim 1)
    pub b_moving_emote: bool,
    /// BoolProperty (array dim 1)
    pub b_moving_emote_forward_only: bool,
    /// BoolProperty (array dim 1)
    pub b_moving_emote_following_only: bool,
    /// BoolProperty (array dim 1)
    pub b_moving_emote_skip_landing_f_x: bool,
    /// BoolProperty (array dim 1)
    pub b_is_invulnerable: bool,
    /// BoolProperty (array dim 1)
    pub b_spotted: bool,
    /// BoolProperty (array dim 1)
    pub b_register_with_a_i_sight: bool,
    /// BoolProperty (array dim 1)
    pub b_register_with_aim_assist: bool,
    /// BoolProperty (array dim 1)
    pub b_primary_input_held: bool,
    /// BoolProperty (array dim 1)
    pub b_secondary_input_held: bool,
    /// BoolProperty (array dim 1)
    pub b_primary_input_queued: bool,
    /// BoolProperty (array dim 1)
    pub b_weapon_activated: bool,
    /// BoolProperty (array dim 1)
    pub b_is_in_goop: bool,
    /// BoolProperty (array dim 1)
    pub b_replicated_is_in_goop: bool,
    /// BoolProperty (array dim 1)
    pub b_is_sliding: bool,
    /// BoolProperty (array dim 1)
    pub b_is_skating: bool,
    /// StructProperty (array dim 1)
    pub additional_pickup_tags: Vec<u8>,
    /// RawProperty (array dim 1)
    pub spawn_source_override: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_swinging: bool,
    /// BoolProperty (array dim 1)
    pub b_is_synched_action: bool,
    /// BoolProperty (array dim 1)
    pub b_swinging_attached: bool,
    /// StructProperty (array dim 1)
    pub swing_attach_location: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub swing_attach_location_update_distance_threshold: f32,
    /// StructProperty (array dim 1)
    pub replicated_synched_action_warp_point_info: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_skip_analog_jump: bool,
    /// RawProperty (array dim 1)
    pub footstep_trace_type_query: Vec<u8>,
    /// RawProperty (array dim 1)
    pub footstep_surface_type: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub sound_indicator_component: NetGuid,
    /// RawProperty (array dim 1)
    pub uro_shift_bucket: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_update_mesh_component_update_flag_on_server: bool,
    /// BoolProperty (array dim 1)
    pub b_u_r_o_can_tie_to_l_o_ds: bool,
    /// BoolProperty (array dim 1)
    pub b_post_process_nav_location: bool,
    /// BoolProperty (array dim 1)
    pub b_health_synced: bool,
    /// BoolProperty (array dim 1)
    pub b_weapon_holstered: bool,
    /// BoolProperty (array dim 1)
    pub b_skip_reticle_color_trace: bool,
    /// BoolProperty (array dim 1)
    pub b_prioritize_pawn_collisions_on_ability_target_selection_visibility_test: bool,
    /// BoolProperty (array dim 1)
    pub b_treat_as_pawn_for_hit_markers: bool,
    /// BoolProperty (array dim 1)
    pub b_display_pawn_hit_markers_for_child_actors: bool,
    /// BoolProperty (array dim 1)
    pub b_uses_stats: bool,
    /// BoolProperty (array dim 1)
    pub b_allow_building_actor_teleport: bool,
    /// BoolProperty (array dim 1)
    pub b_is_d_b_n_o: bool,
    /// BoolProperty (array dim 1)
    pub b_was_d_b_n_o_on_death: bool,
    /// BoolProperty (array dim 1)
    pub b_cached_is_in_athena: bool,
    /// BoolProperty (array dim 1)
    pub b_should_use_character_movement_idle_fast_path: bool,
    /// RawProperty (array dim 1)
    pub current_movement_style: Vec<u8>,
    /// RawProperty (array dim 1)
    pub control_recovery_behavior: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub teleport_counter: Vec<u8>,
    /// StructProperty (array dim 1)
    pub pawn_stat_handle: Vec<u8>,
    /// StructProperty (array dim 1)
    pub override_pawn_stat_handle: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub sliding_friction: f32,
    /// BoolProperty (array dim 1)
    pub b_is_slope_sliding: bool,
    /// RawProperty (array dim 1)
    pub packed_replicated_slope_angles: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub sliding_braking_deceleration: f32,
    /// ObjectProperty (array dim 1)
    pub storm_shield_component: NetGuid,
    /// StructProperty (array dim 1)
    pub on_storm_shield_component_created: Vec<u8>,
    /// RawProperty (array dim 1)
    pub push_size: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_revived_from_d_b_n_o_time: f32,
    /// FloatProperty (array dim 1)
    pub last_surface_trace_time: f32,
    /// StructProperty (array dim 1)
    pub last_surface_trace_location: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_base_changed_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_jumped: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_crouch_changed: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_jumping: bool,
    /// RawProperty (array dim 1)
    pub pawn_unique_i_d: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub current_weapon: NetGuid,
    /// ObjectProperty (array dim 1)
    pub previous_weapon: NetGuid,
    /// ArrayProperty (array dim 1)
    pub current_weapon_list: Vec<u8>,
    /// StrProperty (array dim 1)
    pub previous_ability_weapon_name_for_telemetry: String,
    /// BoolProperty (array dim 1)
    pub b_should_see_through_faction_members: bool,
    /// ObjectProperty (array dim 1)
    pub cached_affiliation_manager: NetGuid,
    /// NameProperty (array dim 1)
    pub weapon_hand_socket_name: FName,
    /// NameProperty (array dim 1)
    pub left_hand_weapon_hand_socket_name: FName,
    /// ObjectProperty (array dim 1)
    pub spawn_spot: NetGuid,
    /// StructProperty (array dim 1)
    pub death_tags: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub spawn_immunity_time: f32,
    /// ObjectProperty (array dim 1)
    pub current_water_body: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_should_support_surface_swimming: bool,
    /// ObjectProperty (array dim 1)
    pub replicated_water_body: NetGuid,
    /// ArrayProperty (array dim 1)
    pub incoming_pickups: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub pickup_direction_data: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_stunned: bool,
    /// ArrayProperty (array dim 1)
    pub wind_volumes: Vec<u8>,
    /// StructProperty (array dim 1)
    pub vortex_params: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_in_vortex: bool,
    /// BoolProperty (array dim 1)
    pub b_replicated_is_in_vortex: bool,
    /// ObjectProperty (array dim 1)
    pub current_sky_tube: NetGuid,
    /// ObjectProperty (array dim 1)
    pub replicated_sky_tube: NetGuid,
    /// ArrayProperty (array dim 1)
    pub overlapped_sky_tubes: Vec<u8>,
    /// StructProperty (array dim 1)
    pub b_prioritize_earlier_tubes: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_sky_tube_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_searched_container: Vec<u8>,
    /// RawProperty (array dim 1)
    pub additive_cringe_count: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub additive_cringe_duration: f32,
    /// BoolProperty (array dim 1)
    pub b_supports_damage_numbers_at_hit_location: bool,
    /// StructProperty (array dim 1)
    pub push_momentum: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub local_spin: f32,
    /// BoolProperty (array dim 1)
    pub b_turn_transition_active_and_controlling_rotation: bool,
    /// StructProperty (array dim 1)
    pub death_cue_tag: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub death_stat_tags: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub death_hit_socket: NetGuid,
    /// StructProperty (array dim 1)
    pub on_player_start_d_b_n_o: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_d_b_n_o_state_changed: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub default_lifespan_after_death: f32,
    /// FloatProperty (array dim 1)
    pub team_beacon_max_dist: f32,
    /// StructProperty (array dim 1)
    pub team_beacon_text_color: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_take_hit_time_timeout: f32,
    /// FloatProperty (array dim 1)
    pub last_damaged_time: f32,
    /// ObjectProperty (array dim 1)
    pub currently_attached_weapon: NetGuid,
    /// ObjectProperty (array dim 1)
    pub cached_nav_floor: NetGuid,
    /// FloatProperty (array dim 1)
    pub max_footstep_distance: f32,
    /// ObjectProperty (array dim 1)
    pub d_b_n_o_landing_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_footstep_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_fast_footstep_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_landing_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_hard_landing_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_jump_sound: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_hit_notify_audio_bank: NetGuid,
    /// ObjectProperty (array dim 1)
    pub default_swimming_audio_bank: NetGuid,
    /// ObjectProperty (array dim 1)
    pub sound_library_component: NetGuid,
    /// FloatProperty (array dim 1)
    pub line_test_for_damage_zone_bone_detection_radius: f32,
    /// StructProperty (array dim 1)
    pub damage_zones: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub damage_zone_active_bit_mask: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub targetting_z_offset: f32,
    /// StructProperty (array dim 1)
    pub on_pawn_hidden_for_death: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub jump_flash_count_packed: Vec<u8>,
    /// ByteProperty (array dim 1)
    pub landing_flash_count_packed: Vec<u8>,
    /// MapProperty (array dim 1)
    pub emote_audio_comps: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub front_end_emote_audio_attenuation: NetGuid,
    /// ObjectProperty (array dim 1)
    pub in_game_emote_audio_attenuation: NetGuid,
    /// ObjectProperty (array dim 1)
    pub in_game_emote_sound_effect_sound_preset_chain: NetGuid,
    /// MapProperty (array dim 1)
    pub emote_mesh_comps: Vec<u8>,
    /// MapProperty (array dim 1)
    pub emote_prop_actors: Vec<u8>,
    /// MapProperty (array dim 1)
    pub emote_particle_system_comps: Vec<u8>,
    /// RawProperty (array dim 1)
    pub emote_count: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub last_emote_time: f32,
    /// FloatProperty (array dim 1)
    pub last_emote_end_time: f32,
    /// ObjectProperty (array dim 1)
    pub last_emote_item_def: NetGuid,
    /// ObjectProperty (array dim 1)
    pub last_replicated_emote_executed: NetGuid,
    /// BoolProperty (array dim 1)
    pub b_fire_blocked_by_emote_cooldown: bool,
    /// FloatProperty (array dim 1)
    pub emote_to_fire_cooldown_time: f32,
    /// FloatProperty (array dim 1)
    pub emote_walk_speed: f32,
    /// BoolProperty (array dim 1)
    pub b_face_replicated_rotation_when_emoting: bool,
    /// ArrayProperty (array dim 1)
    pub dynamic_components: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub additional_modifier_definitions: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_teleported: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_landed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_started_emote: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_stopped_emote: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_hit_pawn: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_died: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_death_effects: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_damaged: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_did_damage: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub emote_component: NetGuid,
    /// ObjectProperty (array dim 1)
    pub footstep_bank: NetGuid,
    /// StructProperty (array dim 1)
    pub on_weapon_equipped_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_weapon_un_equipped_delegate: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_weapon_attachment_changed_delegate: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub health_regen_delay_gameplay_effect: NetGuid,
    /// ObjectProperty (array dim 1)
    pub health_regen_gameplay_effect: NetGuid,
    /// ObjectProperty (array dim 1)
    pub shield_regen_delay_gameplay_effect: NetGuid,
    /// ObjectProperty (array dim 1)
    pub shield_regen_gameplay_effect: NetGuid,
    /// ObjectProperty (array dim 1)
    pub current_weapon_anim_layer_overlay_class: NetGuid,
    /// StructProperty (array dim 1)
    pub on_holstered_event: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_unholstered_event: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub holster_weapon_requests: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub holster_active_duration: f32,
    /// FloatProperty (array dim 1)
    pub stay_spotted_time: f32,
    /// NameProperty (array dim 1)
    pub spotted_event: FName,
    /// ObjectProperty (array dim 1)
    pub default_feedback: NetGuid,
    /// ArrayProperty (array dim 1)
    pub active_sound_indicators: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub default_sound_tracking_visual: NetGuid,
    /// StructProperty (array dim 1)
    pub sound_tracking_visibility_tags: Vec<u8>,
    /// MapProperty (array dim 1)
    pub priority_modifiers: Vec<u8>,
    /// MapProperty (array dim 1)
    pub priority_sound_indicator_types: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub vocal_chords: Vec<u8>,
    /// BoolProperty (array dim 1)
    pub b_is_disconnected_pawn: bool,
    /// StructProperty (array dim 1)
    pub max_health_application_handle: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub max_health_application_gameplay_effect: NetGuid,
    /// ObjectProperty (array dim 1)
    pub health_set: NetGuid,
    /// ObjectProperty (array dim 1)
    pub control_resistance_set: NetGuid,
    /// ObjectProperty (array dim 1)
    pub damage_set: NetGuid,
    /// ObjectProperty (array dim 1)
    pub movement_set: NetGuid,
    /// ObjectProperty (array dim 1)
    pub advanced_movement_set: NetGuid,
    /// ObjectProperty (array dim 1)
    pub a_i_perception_attribute_set: NetGuid,
    /// StructProperty (array dim 1)
    pub on_ability_decision_window_stack_updated: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_ability_targeting_blocked: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub ability_system_component: NetGuid,
    /// ArrayProperty (array dim 1)
    pub decision_window_stack: Vec<u8>,
    /// StructProperty (array dim 1)
    pub gameplay_tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub display_name: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub damagers: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub total_damage_done_trackers: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub target_damage_done_trackers: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub total_damage_taken_trackers: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub target_damage_taken_trackers: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub damage_done_last_at_time: f32,
    /// FloatProperty (array dim 1)
    pub damage_taken_last_at_time: f32,
    /// FloatProperty (array dim 1)
    pub last_hit_time: f32,
    /// FloatProperty (array dim 1)
    pub total_player_damage_dealt: f32,
    /// ObjectProperty (array dim 1)
    pub health_bar_indicator: NetGuid,
    /// StructProperty (array dim 1)
    pub current_callout_tag: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub callout_entries: Vec<u8>,
    /// FloatProperty (array dim 1)
    pub health_bar_width: f32,
    /// FloatProperty (array dim 1)
    pub health_bar_height_multiplier: f32,
    /// StructProperty (array dim 1)
    pub spotted_brush: Vec<u8>,
    /// StructProperty (array dim 1)
    pub spotted_icon_offset: Vec<u8>,
    /// RawProperty (array dim 1)
    pub client_non_rendered_anim_update_rate: Vec<u8>,
    /// RawProperty (array dim 1)
    pub max_eval_rate_for_interpolation: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub anim_update_rate_visible_max_distance_factor: Vec<u8>,
    /// MapProperty (array dim 1)
    pub l_o_d_to_frame_skip_map: Vec<u8>,
    /// StructProperty (array dim 1)
    pub current_sentence: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_health_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_max_overshield_changed: Vec<u8>,
    /// StructProperty (array dim 1)
    pub accumulated_batch_data_shared: Vec<u8>,
    /// StructProperty (array dim 1)
    pub accumulated_batch_data_non_shared: Vec<u8>,
    /// StructProperty (array dim 1)
    pub batched_gameplay_cue_parameters: Vec<u8>,
    /// StructProperty (array dim 1)
    pub replay_item_actions: Vec<u8>,
    /// StructProperty (array dim 1)
    pub hiding_visibility_tags: Vec<u8>,
    /// StructProperty (array dim 1)
    pub hiding_transition_visibility_tags: Vec<u8>,
    /// ObjectProperty (array dim 1)
    pub pegasus_timeline_collector: NetGuid,
    /// ObjectProperty (array dim 1)
    pub a_i_l_o_d_component: NetGuid,
    /// StructProperty (array dim 1)
    pub client_a_i_l_o_d_settings: Vec<u8>,
    /// StructProperty (array dim 1)
    pub fallback_tag: Vec<u8>,
    /// StrProperty (array dim 1)
    pub debug_type: String,
    /// MapProperty (array dim 1)
    pub recorded_gunshots: Vec<u8>,
    /// StructProperty (array dim 1)
    pub on_pawn_component_attached_event: Vec<u8>,
    /// ArrayProperty (array dim 1)
    pub overlapping_buildings: Vec<u8>,
    /// StructProperty (array dim 1)
    pub rep_active_movement_mode_extension: Vec<u8>,
    /// MapProperty (array dim 1)
    pub registered_movement_mode_extention_logic: Vec<u8>,
}

impl AFortPawn {
    /// Builds the replicated property block from this instance.
    pub fn to_property_bag(&self) -> ue_rep::PropertyBag {
        let mut bag = ue_rep::PropertyBag::default();
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298642, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_temporary), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_temporary),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298631, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_only_relevant_to_owner), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_only_relevant_to_owner),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298622, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_always_relevant), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_always_relevant),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298612, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_movement), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_movement),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298601, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298586, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_call_pre_replication_for_replay), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_call_pre_replication_for_replay),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298581, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_hidden), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_hidden),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298576, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_tear_off), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_tear_off),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298565, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_force_net_addressable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_force_net_addressable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298556, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_exchanged_roles), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_exchanged_roles),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298547, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_load_on_client), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_load_on_client),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298535, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_net_use_owner_relevancy), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_net_use_owner_relevancy),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298521, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_network_replays), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_network_replays),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298508, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_relevant_for_level_bounds), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_relevant_for_level_bounds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298498, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replay_rewindable), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replay_rewindable),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_tick_before_begin_play), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_tick_before_begin_play),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298471, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_auto_destroy_when_finished), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_auto_destroy_when_finished),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298463, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_damaged), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_damaged),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298456, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_block_input), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_block_input),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298445, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_collide_when_placing), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_collide_when_placing),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298427, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_find_camera_component_when_view_target), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_find_camera_component_when_view_target),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298405, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_generate_overlap_events_during_level_streaming), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_generate_overlap_events_during_level_streaming),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298393, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_ignores_origin_shifting), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_ignores_origin_shifting),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 7294484, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_enable_auto_l_o_d_generation), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_enable_auto_l_o_d_generation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298383, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_editor_only_actor), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_editor_only_actor),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298371, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_seamless_traveled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_seamless_traveled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154328, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicates), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicates),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298362, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_be_in_cluster), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_be_in_cluster),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298341, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_receive_tick_event_on_dedicated_server), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_receive_tick_event_on_dedicated_server),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1154335, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicate_using_registered_sub_object_list), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicate_using_registered_sub_object_list),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298329, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_enable_collision), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_enable_collision),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298317, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_actor_is_being_destroyed), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_actor_is_being_destroyed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298304, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_async_physics_tick_enabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_async_physics_tick_enabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21298273, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.custom_time_dilation),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216500, number: 0 }, type_name: ue_rep::FName { index: 40, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Name(self.net_driver_name),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 434057, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.input_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216447, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216435, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.min_net_update_frequency),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216428, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.net_priority),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 13584243, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.instigator),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 21216408, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.root_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 459854, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.player_state),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 430237, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.controller),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24516068, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.character_movement),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 432272, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.capsule_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24516002, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.replicated_server_last_transform_update_time_stamp),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515984, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.replay_last_transform_update_time_stamp),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515948, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_in_base_replication), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_in_base_replication),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515938, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.crouched_eye_height),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24255008, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_crouched), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_crouched),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24255015, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_proxy_is_jump_force_applied), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_proxy_is_jump_force_applied),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515931, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_pressed_jump), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_pressed_jump),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515922, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_client_updating), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_client_updating),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515912, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_client_was_falling), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_client_was_falling),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515897, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_client_resimulate_root_motion), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_client_resimulate_root_motion),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515879, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_client_resimulate_root_motion_sources), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_client_resimulate_root_motion_sources),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515868, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_sim_gravity_disabled), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_sim_gravity_disabled),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515849, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_client_check_encroachment_on_net_update), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_client_check_encroachment_on_net_update),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515834, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_server_move_ignore_root_motion), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_server_move_ignore_root_motion),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515827, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_was_jumping), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_was_jumping),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515818, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.jump_key_hold_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515806, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.jump_force_time_remaining),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515792, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.proxy_jump_force_started_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24515783, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.jump_max_hold_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773183, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_base_changed), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_base_changed),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773168, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_death_from_falling_damage), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_death_from_falling_damage),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773163, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_dying), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_dying),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773153, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_hidden_for_death), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_hidden_for_death),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773137, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_can_capsule_be_used_for_targeting), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_can_capsule_be_used_for_targeting),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773117, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_use_line_test_for_damage_zone_bone_detection), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_use_line_test_for_damage_zone_bone_detection),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773104, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_moving_emote_forward_only), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_moving_emote_forward_only),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773090, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_moving_emote_following_only), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_moving_emote_following_only),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773085, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_spotted), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_spotted),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773074, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_register_with_a_i_sight), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_register_with_a_i_sight),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773062, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_register_with_aim_assist), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_register_with_aim_assist),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773052, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_primary_input_held), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_primary_input_held),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773041, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_secondary_input_held), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_secondary_input_held),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773030, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_primary_input_queued), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_primary_input_queued),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24291018, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_weapon_activated), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_weapon_activated),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24716826, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_in_goop), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_in_goop),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773019, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_replicated_is_in_goop), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_replicated_is_in_goop),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1159391, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_sliding), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_sliding),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773013, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_skating), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_skating),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24727225, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_swinging), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_swinging),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24773004, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_synched_action), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_synched_action),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772994, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_swinging_attached), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_swinging_attached),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772972, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.swing_attach_location_update_distance_threshold),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772944, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_skip_analog_jump), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_skip_analog_jump),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772893, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_update_mesh_component_update_flag_on_server), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_update_mesh_component_update_flag_on_server),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772884, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_u_r_o_can_tie_to_l_o_ds), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_u_r_o_can_tie_to_l_o_ds),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772871, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_post_process_nav_location), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_post_process_nav_location),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772863, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_health_synced), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_health_synced),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24713354, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_weapon_holstered), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_weapon_holstered),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772851, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_skip_reticle_color_trace), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_skip_reticle_color_trace),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772818, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_prioritize_pawn_collisions_on_ability_target_selection_visibility_test), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_prioritize_pawn_collisions_on_ability_target_selection_visibility_test),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772804, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_treat_as_pawn_for_hit_markers), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_treat_as_pawn_for_hit_markers),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772785, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_display_pawn_hit_markers_for_child_actors), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_display_pawn_hit_markers_for_child_actors),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772779, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_uses_stats), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_uses_stats),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772764, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_allow_building_actor_teleport), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_allow_building_actor_teleport),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24300419, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_was_d_b_n_o_on_death), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_was_d_b_n_o_on_death),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772754, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_cached_is_in_athena), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_cached_is_in_athena),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772733, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_should_use_character_movement_idle_fast_path), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_should_use_character_movement_idle_fast_path),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772695, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.sliding_friction),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24254999, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_slope_sliding), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_slope_sliding),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772666, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.sliding_braking_deceleration),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 23598408, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.storm_shield_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772632, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.last_revived_from_d_b_n_o_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24772621, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.last_surface_trace_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24716077, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_stunned), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_stunned),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24249389, number: 0 }, type_name: ue_rep::FName { index: 17, number: 0 }, size: 0, bool_value: Some(self.b_is_in_vortex), ..Default::default() },
            ue_rep::PropertyValue::Bool(self.b_is_in_vortex),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 474157, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.sound_library_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 1051410, number: 0 }, type_name: ue_rep::FName { index: 24, number: 0 }, size: 4, ..Default::default() },
            ue_rep::PropertyValue::Float(self.emote_to_fire_cooldown_time),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 489868, number: 0 }, type_name: ue_rep::FName { index: 32, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::Object(self.ability_system_component),
        );
        bag.push(
            ue_rep::PropertyTag { name: ue_rep::FName { index: 24525909, number: 0 }, type_name: ue_rep::FName { index: 97, number: 0 }, size: 0, ..Default::default() },
            ue_rep::PropertyValue::String(self.debug_type.clone()),
        );
        bag
    }
}

