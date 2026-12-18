crate | src lines | test lines | test files | #[test] attrs | #[cfg(test)] in src | tests run in gate | summed test seconds
--- | --- | --- | --- | --- | --- | --- | ---
acquisition-cli | 26715 | 34991 | 35 | 371 | 18 | 371 | 221
acquisition-client | 5246 | 4974 | 8 | 42 | 8 | 42 | 9
acquisition-daemon | 19090 | 34906 | 28 | 400 | 77 | 396 | 16
acquisition-desktop | 1012 | 4771 | 6 | 43 | 2 | 43 | 115
acquisition-loopback | 330 | 211 | 1 | 3 | 0 | 3 | 0
acquisition-mcp | 3104 | 8773 | 16 | 104 | 2 | 104 | 33
acquisition-pacing | 1853 | 5072 | 10 | 59 | 0 | 59 | 42
acquisition-plan | 10337 | 12628 | 12 | 154 | 12 | 154 | 3
acquisition-protocol | 2079 | 1138 | 3 | 22 | 3 | 22 | 0
acquisition-search | 54246 | 45053 | 46 | 556 | 24 | 555 | 242
acquisition-store | 12458 | 11788 | 15 | 200 | 21 | 222 | 7
acquisition-transport | 240 | 0 | 0 | 1 | 1 | 1 | 0
acquisition-verbs | 12235 | 10637 | 2 | 151 | 8 | 150 | 32
acquisition-window | 6074 | 3783 | 7 | 72 | 6 | 72 | 17

Summed seconds are per-test durations added up (the gate runs tests in parallel on 4 cores, so its wall time, about 190 s, is far less than the sum).

Slowest five tests per crate (seconds, name):
- acquisition-cli: 19.0 a_new_league_starts_empty_beside_standard_and_a_typo_is_name; 16.9 a_store_whose_files_are_gone_is_logged_into_and_restored; 16.1 the_plan_apply_replan_loop_closes_against_the_mock; 6.3 a_first_session_reads_as_a_user_meets_it_and_the_journal_hol; 6.3 the_refresh_loop_runs_through_the_pages
- acquisition-client: 3.8 c127_a_refusal_quoting_a_huge_client_value_fits_the_response; 2.1 c85_error_kinds_classify_the_domain_failures_a_client_can_st; 0.9 c85_malformed_and_oversize_frames_get_bad_request_and_the_co; 0.2 c85_a_subscription_carries_events_only_and_lag_is_resync_req; 0.2 c147_a_stop_that_fails_on_the_replace_path_is_reported
- acquisition-daemon: 7.3 c127_admission_through_the_door; 1.3 etas_for_is_eta_for_over_fuzzed_event_orders; 0.6 the_bound_ends_the_exit_though_every_worker_is_blocked; 0.6 a_generated_header_set_parses_within_its_caps_and_the_limite; 0.5 c127_a_large_plan_and_params_and_actions_at_their_bounds_are
- acquisition-desktop: 9.6 the_window_ends_when_its_page_has_gone_and_not_at_a_reload; 9.4 searches_are_added_switched_named_and_closed_by_their_tabs_a; 9.3 a_click_refreshes_the_league_shown_and_no_older_answer_of_th; 7.1 a_browser_that_does_not_end_when_asked_is_ended_all_the_same; 5.9 the_refresh_draws_the_rounds_lines_and_its_button_is_stop_wh
- acquisition-loopback: 0.0 brave_on_linux_is_known_as_its_binary_never_its_script; 0.0 c138_the_guard_refuses_another_host_origin_or_a_path_without; 0.0 the_default_browser_is_opened_by_a_program_handed_the_addres
- acquisition-mcp: 13.6 counted_tasks_through_both_doors; 5.3 a_first_session_through_the_tools_holds_the_journeys_facts; 2.0 the_mcp_tools_carry_the_plan_slice_and_its_gates; 1.4 c164_a_stash_job_for_a_tab_the_stored_listing_does_not_name_; 1.0 a_new_league_through_the_tools_holds_the_rehearsals_facts
- acquisition-pacing: 8.3 the_random_adversary_gets_nothing_past_the_interlock_in_the_; 7.4 the_random_adversary_gets_nothing_past_the_interlock; 6.5 the_eager_adversary_gets_nothing_past_the_interlock_in_the_m; 5.8 the_eager_adversary_gets_nothing_past_the_interlock; 5.3 every_ordering_in_small_worlds_keeps_the_interlocks_rules
- acquisition-plan: 0.7 a_budget_keeps_the_first_n_and_counts_the_rest; 0.6 over_a_world_already_listed_the_rounds_are_the_first_plan; 0.5 a_create_after_a_racing_clear_reports_no_prior; 0.4 a_budgets_rounds_close_the_loop_each_the_first_n_of_its_plan; 0.1 c53_at_real_scale_the_report_round_trips_and_every_container
- acquisition-protocol: 0.0 c85_the_frame_bound_is_pinned; 0.0 c85_the_error_kind_set_is_closed_and_pinned; 0.0 c85_every_response_variant_has_a_pinned_wire_shape; 0.0 c85_every_request_variant_has_a_pinned_wire_shape; 0.0 c85_every_outcome_variant_has_a_pinned_wire_shape
- acquisition-search: 28.9 the_choice_before_7e_every_captured_line_is_met_by_its_ids_p; 28.5 c113_every_item_the_site_returned_is_matched_or_a_named_row; 26.4 every_load_over_a_moving_store_is_the_reference_whatever_was; 7.1 c94_every_row_of_the_ranged_expected_answers_is_answered_as_; 6.4 explain_is_the_transformed_query_asked_at_every_path_and_in_
- acquisition-store: 2.4 every_commit_leaves_each_locations_digest_settled_and_its_ow; 0.9 a_large_tab_reingested_unchanged_reports_nothing; 0.4 c35_a_losing_first_opener_waits_for_the_winners_stamp_and_pr; 0.4 c35_a_foreign_writer_landing_under_the_lock_is_refused_and_l; 0.3 a_kept_file_that_could_not_be_opened_once_is_opened_at_the_n
- acquisition-transport: 0.0 the_production_transport_sends_the_prepared_user_agent_not_i
- acquisition-verbs: 5.5 a_daemon_exits_idle_while_a_round_that_is_over_is_read; 3.1 the_rounds_document_at_each_state; 2.5 a_round_over_a_read_only_account_lands; 2.3 a_parent_whose_child_failed_carries_its_childrens_tally; 2.3 a_plan_applied_twice_is_spent_the_second_time
- acquisition-window: 2.5 the_finder_lists_what_the_vocabulary_lists_in_its_order; 0.6 each_kind_the_catalogue_runs_means_what_the_translation_writ; 0.6 the_items_under_each_place_are_its_own_scoped_answer_parted_; 0.6 with_the_list_full_a_column_added_and_the_orders_value_are_d; 0.4 a_text_an_input_cannot_read_as_its_kind_stops_the_search_nam
