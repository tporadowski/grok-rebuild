#![cfg_attr(rustfmt, rustfmt::skip)]
    use super::*;
    use chrono::TimeZone;

    /// A background `monitor`/bash task (`TaskBackgrounded`) must restore into `bg_tasks` on a resumed / second terminal.
    /// It must not be dropped by the default match arm.
    /// (Before this routing only subagents survived resume.)
    #[test]
    fn ext_session_update_replay_restores_bg_task() {
        let mut app = make_app_with_agent("sess-1");
        let id = AgentId(0);
        assert!(test_agent(&app, id).session.bg_tasks.is_empty());

        let update = XaiSessionUpdate::TaskBackgrounded {
            tool_call_id: "tc-mon".into(),
            task_id: "mon-1".into(),
            command: "tail -f deploy.log".into(),
            cwd: "/tmp".into(),
            output_file: "/tmp/mon-1.log".into(),
            monitor_description: Some("errors in deploy.log".into()),
            description: None,
        };
        handle(
            make_ext_session_notification_with_method("sess-1", "x.ai/session/update", update),
            &mut app,
        );

        let task = test_agent(&app, id)
            .session
            .bg_tasks
            .get("mon-1")
            .expect("replayed TaskBackgrounded must restore bg_tasks on resume");
        assert!(task.is_monitor, "monitor_description must mark is_monitor");
        assert_eq!(task.status, BgTaskStatus::Running);
    }

    /// Companion for scheduled `/loop`s: a replayed `ScheduledTaskCreated` must restore `scheduled_tasks`.
    /// A later `ScheduledTaskDeleted` must net it back out.
    /// A resumed terminal's loop count then matches instead of staying empty until the next live fire.
    #[test]
    fn ext_session_update_replay_restores_then_removes_scheduled_task() {
        let mut app = make_app_with_agent("sess-1");
        let id = AgentId(0);
        assert!(test_agent(&app, id).session.scheduled_tasks.is_empty());

        handle(
            make_ext_session_notification_with_method(
                "sess-1",
                "x.ai/session/update",
                XaiSessionUpdate::ScheduledTaskCreated {
                    task_id: "loop-1".into(),
                    prompt: "check deploy".into(),
                    human_schedule: "every 5 minutes".into(),
                    next_fire_at: Some("2026-01-01T00:00:00Z".into()),
                },
            ),
            &mut app,
        );
        assert!(
            test_agent(&app, id)
                .session
                .scheduled_tasks
                .contains_key("loop-1"),
            "replayed ScheduledTaskCreated must restore scheduled_tasks on resume"
        );

        handle(
            make_ext_session_notification_with_method(
                "sess-1",
                "x.ai/session/update",
                XaiSessionUpdate::ScheduledTaskDeleted {
                    task_id: "loop-1".into(),
                    reason: Default::default(),
                },
            ),
            &mut app,
        );
        assert!(
            test_agent(&app, id).session.scheduled_tasks.is_empty(),
            "replayed ScheduledTaskDeleted must remove the loop on resume"
        );
    }

    /// Regression: the demotion path (foreground Execute to BgTask) must call finish_running() so the entry is removed from the running set.
    /// Without the call, the entry stays orphaned as "running" forever.
    #[test]
    fn task_backgrounded_demotion_clears_running_state() {
        let mut app = make_app_with_agent("sess-1");
        let tc_id = "call-abc-123";

        setup_pending_execute_tool(&mut app, tc_id);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(agent.scrollback.len(), 1);
        assert!(agent.scrollback.needs_animation());
        assert!(agent.session.tracker.pending_tool_entry_id(tc_id).is_some());

        let notif = make_task_backgrounded_notif("sess-1", tc_id, "task-001", "sleep 9999");
        let changed = handle_task_backgrounded(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            !agent.scrollback.needs_animation(),
            "entry must not be in the running set after demotion"
        );
        let entry = agent.scrollback.get(0).unwrap();
        assert!(
            matches!(entry.block, RenderBlock::BgTask(_)),
            "block should be demoted to BgTask"
        );
        assert!(!entry.is_running);
        assert!(agent.session.tracker.pending_tool_entry_id(tc_id).is_none());
    }

    /// Regression: late-detected is_background=true means raw_input arrives after the Execute block exists.
    /// The task_backgrounded that follows must demote the existing Execute block, not create a duplicate BgTask.
    #[test]
    fn task_backgrounded_late_detection_demotes_existing_entry() {
        let mut app = make_app_with_agent("sess-1");
        let tc_id = "call-late-bg-42";

        setup_pending_execute_tool(&mut app, tc_id);
        send_late_bg_detection(&mut app, tc_id);

        // Tool should be in BOTH pending_tools and bg_deferred_tools
        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(agent.session.tracker.pending_tool_entry_id(tc_id).is_some());
        assert!(agent.session.tracker.bg_deferred_tools.contains_key(tc_id));

        let notif = make_task_backgrounded_notif("sess-1", tc_id, "task-late-001", "sleep 9999");
        let changed = handle_task_backgrounded(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(agent.scrollback.len(), 1, "must not create duplicate");
        let entry = agent.scrollback.get(0).unwrap();
        assert!(matches!(entry.block, RenderBlock::BgTask(_)));
        assert!(!entry.is_running);
        assert!(!agent.scrollback.needs_animation());
        assert!(agent.session.tracker.pending_tool_entry_id(tc_id).is_none());
        assert!(!agent.session.tracker.bg_deferred_tools.contains_key(tc_id));
    }

    /// Regression: even when the wire notification carries its own `description`, the deferred-tool suppression key must still be drained.
    /// (The wire description wins, but the entry otherwise leaks and keeps dropping late stdout updates for the rest of the session.)
    #[test]
    fn task_backgrounded_with_wire_description_still_drains_deferred_tool() {
        let mut app = make_app_with_agent("sess-1");
        let tc_id = "call-late-bg-desc";

        setup_pending_execute_tool(&mut app, tc_id);
        send_late_bg_detection(&mut app, tc_id);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(agent.session.tracker.bg_deferred_tools.contains_key(tc_id));

        let notif = SessionNotification {
            session_id: acp::SessionId::new("sess-1"),
            update: XaiSessionUpdate::TaskBackgrounded {
                tool_call_id: tc_id.into(),
                task_id: "task-late-desc".into(),
                command: "sleep 9999".into(),
                cwd: "/tmp".into(),
                output_file: "/tmp/output.log".into(),
                monitor_description: None,
                description: Some("Wait a while".into()),
            },
            meta: None,
        };
        let raw = serde_json::value::to_raw_value(&notif).unwrap();
        let notif = acp::ExtNotification::new("x.ai/task_backgrounded", raw.into());
        assert!(handle_task_backgrounded(&notif, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            !agent.session.tracker.bg_deferred_tools.contains_key(tc_id),
            "deferred-tool key must be drained even when wire description wins"
        );
    }

    /// Regression: a blank/whitespace wire `description` must not shadow a non-blank deferred (raw_input) description.
    /// This is the fresh BgTask path, with no Execute block to recover from.
    /// The label must come from the deferred description, not the blank wire value (which would otherwise fall back to the raw command).
    #[test]
    fn task_backgrounded_blank_wire_description_prefers_deferred() {
        let mut app = make_app_with_agent("sess-1");
        let tc_id = "call-blank-wire";

        // Simulate late is_background detection having stashed a real description, with the placeholder entry dropped (no pending tool)
        {
            let agent = app.agents.get_mut(&AgentId(0)).unwrap();
            agent
                .session
                .tracker
                .bg_deferred_tools
                .insert(tc_id.to_string(), Some("deploy the server".to_string()));
        }
        assert!(
            app.agents
                .get(&AgentId(0))
                .unwrap()
                .session
                .tracker
                .pending_tool_entry_id(tc_id)
                .is_none(),
            "no Execute entry to recover from — exercises the merge chain"
        );

        let notif = SessionNotification {
            session_id: acp::SessionId::new("sess-1"),
            update: XaiSessionUpdate::TaskBackgrounded {
                tool_call_id: tc_id.into(),
                task_id: "task-blank-wire".into(),
                command: "sleep 9999".into(),
                cwd: "/tmp".into(),
                output_file: "/tmp/output.log".into(),
                monitor_description: None,
                description: Some("   ".into()),
            },
            meta: None,
        };
        let raw = serde_json::value::to_raw_value(&notif).unwrap();
        let notif = acp::ExtNotification::new("x.ai/task_backgrounded", raw.into());
        assert!(handle_task_backgrounded(&notif, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            !agent.session.tracker.bg_deferred_tools.contains_key(tc_id),
            "deferred-tool key drained"
        );
        assert_eq!(agent.scrollback.len(), 1);
        match &agent.scrollback.get(0).unwrap().block {
            RenderBlock::BgTask(bg) => assert_eq!(
                bg.description.as_deref(),
                Some("deploy the server"),
                "blank wire description must not shadow the deferred description"
            ),
            other => panic!("expected BgTask, got {other:?}"),
        }
    }

    #[test]
    fn task_backgrounded_routes_to_child_session() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif =
            make_task_backgrounded_notif("child-sess", "tc-child-1", "task-child-1", "sleep 100");
        let changed = handle_task_backgrounded(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        // Parent scrollback must NOT have the bg task block.
        assert_eq!(agent.scrollback.len(), 0, "parent scrollback must be empty");
        assert!(
            agent.session.bg_tasks.is_empty(),
            "parent session must not have the bg task"
        );

        // Child view must have the bg task.
        let child = agent.subagent_views.get("child-sess").unwrap();
        assert_eq!(child.scrollback.len(), 1);
        assert!(child.session.bg_tasks.contains_key("task-child-1"));
        assert!(
            child
                .session
                .bg_tool_call_to_task
                .contains_key("tc-child-1")
        );
    }

    #[test]
    fn task_backgrounded_root_still_routes_to_parent() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif =
            make_task_backgrounded_notif("parent-sess", "tc-root-1", "task-root-1", "ls -la");
        let changed = handle_task_backgrounded(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(agent.scrollback.len(), 1);
        assert!(agent.session.bg_tasks.contains_key("task-root-1"));

        let child = agent.subagent_views.get("child-sess").unwrap();
        assert_eq!(
            child.scrollback.len(),
            0,
            "child scrollback must not be affected"
        );
    }

    #[test]
    fn task_backgrounded_monitor_prefix_marks_is_monitor() {
        // Reparented monitor / older backend: the command carries the "[monitor] <desc>" prefix but the notification has no monitor_description
        // The pager must still mark it a monitor and use the stripped text as the description so it renders as a Monitor row
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif = make_task_backgrounded_notif(
            "parent-sess",
            "tc-mon-1",
            "task-mon-1",
            "[monitor] event counter",
        );
        handle_task_backgrounded(&notif, &mut app);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let task = agent
            .session
            .bg_tasks
            .get("task-mon-1")
            .expect("bg task registered");
        assert!(
            task.is_monitor,
            "a `[monitor] ` command prefix should mark the task as a monitor"
        );
        assert_eq!(task.description.as_deref(), Some("event counter"));
    }

    /// Resume regression: the agent's cold-load reconciliation completes replay-restored dead tasks with `signal: "session_restart"`.
    /// That synthetic completion must finalize state QUIETLY: finish the replayed "Task started" entry and mark the task not-running.
    /// It must not push a fresh red "Task failed" block into the resumed scrollback.
    #[test]
    fn session_restart_completion_finalizes_without_failure_block() {
        let mut app = make_app_with_agent("sess-1");

        let replayed =
            make_replayed_task_backgrounded_notif("sess-1", "tc-r", "task-r", "tail -f x.log");
        handle_task_backgrounded(&replayed, &mut app);
        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            assert_eq!(agent.scrollback.len(), 1, "replay restores started block");
            assert!(agent.scrollback.needs_animation(), "restored row runs");
        }

        let notif = make_task_completed_notif_with_signal(
            "sess-1",
            "task-r",
            "tail -f x.log",
            None,
            Some("session_restart"),
        );
        let changed = handle_task_completed(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent.scrollback.len(),
            1,
            "stale-on-load completion must not push a 'Task failed' block"
        );
        assert!(
            !agent.scrollback.needs_animation(),
            "the replayed started entry must be finished (no running accent)"
        );
        let Some(task) = agent.session.bg_tasks.get("task-r") else {
            panic!("expected task-r");
        };
        assert_eq!(
            task.status,
            BgTaskStatus::Failed,
            "state still records the task as not running"
        );
    }

    /// A resumed background command finished after later turns were recorded.
    /// The completion belongs at the end of the turn that started it, with the snapshot's runtime.
    #[test]
    fn replayed_completion_stays_in_the_turn_that_ran_it() {
        use std::time::{Duration, SystemTime};

        let mut app = make_app_with_agent("sess-1");
        let replayed =
            make_replayed_task_backgrounded_notif("sess-1", "tc-bg", "task-bg", "sleep 12");
        handle_task_backgrounded(&replayed, &mut app);
        {
            let agent = app.agents.get_mut(&AgentId(0)).unwrap();
            agent
                .scrollback
                .push_block(RenderBlock::user_prompt("a later turn"));
        }
        let end = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_012);
        let start = end - Duration::from_secs(12);
        let notif =
            make_replayed_task_completed_notif("sess-1", "task-bg", "sleep 12", start, end);
        assert!(handle_task_completed(&notif, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(agent.scrollback.len(), 3);
        assert!(
            matches!(
                agent.scrollback.get(0).unwrap().block,
                RenderBlock::BgTask(_)
            ),
            "the started row stays first"
        );
        let RenderBlock::BgTask(done) = &agent.scrollback.get(1).unwrap().block else {
            panic!("completion must sit before the later turn");
        };
        let crate::scrollback::blocks::BgTaskKind::Completed { elapsed } = done.kind else {
            panic!("expected a completed task, got {:?}", done.kind);
        };
        assert_eq!(elapsed, Duration::from_secs(12));
        let shown = crate::util::format_duration(elapsed);
        assert_eq!(shown, "12s");
        assert!(!shown.contains("0.0s"));
        assert!(
            matches!(
                agent.scrollback.get(2).unwrap().block,
                RenderBlock::UserPrompt(_)
            ),
            "the later turn stays after the completion"
        );
    }

    /// Guard that the quiet path is NARROW: any other kill signal keeps the live behavior of pushing a completion/failure block.
    #[test]
    fn non_restart_signal_completion_still_pushes_failure_block() {
        let mut app = make_app_with_agent("sess-1");

        let bg = make_task_backgrounded_notif("sess-1", "tc-k", "task-k", "sleep 999");
        handle_task_backgrounded(&bg, &mut app);

        let notif = make_task_completed_notif_with_signal(
            "sess-1",
            "task-k",
            "sleep 999",
            None,
            Some("SIGKILL"),
        );
        handle_task_completed(&notif, &mut app);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent.scrollback.len(),
            2,
            "a real kill must still render started + failed blocks"
        );
    }

    #[test]
    fn task_completed_routes_to_child_session() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        // First, background a task on the child.
        let bg_notif =
            make_task_backgrounded_notif("child-sess", "tc-child-2", "task-child-2", "echo hi");
        handle_task_backgrounded(&bg_notif, &mut app);

        // Now complete it.
        let notif = make_task_completed_notif("child-sess", "task-child-2", "echo hi", Some(0));
        let changed = handle_task_completed(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent.scrollback.len(),
            0,
            "parent scrollback must not have completion block"
        );

        // Child must have both the started and completed blocks.
        let child = agent.subagent_views.get("child-sess").unwrap();
        assert_eq!(child.scrollback.len(), 2, "child: started + completed");
        let bg = child.session.bg_tasks.get("task-child-2").unwrap();
        assert!(matches!(bg.status, BgTaskStatus::Done));
    }

    #[test]
    fn task_completed_root_still_routes_to_parent() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        // Background and complete a task on the parent.
        let bg_notif =
            make_task_backgrounded_notif("parent-sess", "tc-root-2", "task-root-2", "echo root");
        handle_task_backgrounded(&bg_notif, &mut app);
        let notif = make_task_completed_notif("parent-sess", "task-root-2", "echo root", Some(0));
        let changed = handle_task_completed(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent.scrollback.len(),
            2,
            "parent: started + completed blocks"
        );
        let bg = agent.session.bg_tasks.get("task-root-2").unwrap();
        assert!(matches!(bg.status, BgTaskStatus::Done));

        let child = agent.subagent_views.get("child-sess").unwrap();
        assert_eq!(
            child.scrollback.len(),
            0,
            "child scrollback must not be affected"
        );
    }

    #[test]
    fn task_completed_failure_routes_to_child_session() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        let bg_notif = make_task_backgrounded_notif("child-sess", "tc-fail", "task-fail", "exit 1");
        handle_task_backgrounded(&bg_notif, &mut app);

        let notif = make_task_completed_notif("child-sess", "task-fail", "exit 1", Some(1));
        let changed = handle_task_completed(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent.scrollback.len(),
            0,
            "parent scrollback must not have failure block"
        );

        let child = agent.subagent_views.get("child-sess").unwrap();
        assert_eq!(child.scrollback.len(), 2, "child: started + failed");
        let bg = child.session.bg_tasks.get("task-fail").unwrap();
        assert!(matches!(bg.status, BgTaskStatus::Failed));
        assert_eq!(bg.exit_code, Some(1));
    }

    #[test]
    fn monitor_event_routes_to_child_session() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        // Background a task on the child so monitor event has somewhere to land.
        let bg_notif =
            make_task_backgrounded_notif("child-sess", "tc-child-3", "task-child-3", "tail -f");
        handle_task_backgrounded(&bg_notif, &mut app);

        let notif = make_monitor_event_notif("child-sess", "task-child-3", "new log line");
        let changed = handle_monitor_event(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            agent.session.bg_tasks.is_empty(),
            "parent must not have the bg task"
        );

        let child = agent.subagent_views.get("child-sess").unwrap();
        let task = child.session.bg_tasks.get("task-child-3").unwrap();
        assert_eq!(task.stdout, "new log line");
    }

    #[test]
    fn monitor_event_root_still_routes_to_parent() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        // Background a task on the parent.
        let bg_notif =
            make_task_backgrounded_notif("parent-sess", "tc-root-3", "task-root-3", "tail -f");
        handle_task_backgrounded(&bg_notif, &mut app);

        let notif = make_monitor_event_notif("parent-sess", "task-root-3", "root event");
        let changed = handle_monitor_event(&notif, &mut app);
        assert!(changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let task = agent.session.bg_tasks.get("task-root-3").unwrap();
        assert_eq!(task.stdout, "root event");

        let child = agent.subagent_views.get("child-sess").unwrap();
        assert!(
            child.session.bg_tasks.is_empty(),
            "child must not have the bg task"
        );
    }

    #[test]
    fn task_backgrounded_child_inactive_returns_false_but_mutates_state() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        // Insert a second agent and switch to it so the first agent is inactive.
        let other = make_agent(Some("other-sess"));
        app.agents.insert(AgentId(1), other);
        crate::app::dispatch::switch_to_agent(
            &mut app,
            AgentId(1),
            crate::app::dispatch::SwitchCause::New,
        );
        assert!(matches!(app.active_view, ActiveView::Agent(AgentId(1))));

        let notif =
            make_task_backgrounded_notif("child-sess", "tc-bg-inact", "task-bg-inact", "sleep 1");
        let changed = handle_task_backgrounded(&notif, &mut app);
        // The active view was not affected
        assert!(!changed);

        // But the bg task state must still land in the child view.
        let agent = app.agents.get(&AgentId(0)).unwrap();
        let child = agent.subagent_views.get("child-sess").unwrap();
        assert!(child.session.bg_tasks.contains_key("task-bg-inact"));
        assert_eq!(child.scrollback.len(), 1);
    }

    #[test]
    fn task_completed_child_inactive_returns_false_but_mutates_state() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");

        // Background a task on the child first.
        let bg_notif = make_task_backgrounded_notif(
            "child-sess",
            "tc-compl-inact",
            "task-compl-inact",
            "echo",
        );
        handle_task_backgrounded(&bg_notif, &mut app);

        // Now switch away.
        let other = make_agent(Some("other-sess"));
        app.agents.insert(AgentId(1), other);
        crate::app::dispatch::switch_to_agent(
            &mut app,
            AgentId(1),
            crate::app::dispatch::SwitchCause::New,
        );

        let notif = make_task_completed_notif("child-sess", "task-compl-inact", "echo", Some(0));
        let changed = handle_task_completed(&notif, &mut app);
        assert!(!changed);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let child = agent.subagent_views.get("child-sess").unwrap();
        let bg = child.session.bg_tasks.get("task-compl-inact").unwrap();
        assert!(matches!(bg.status, BgTaskStatus::Done));
        assert_eq!(child.scrollback.len(), 2);
    }

    #[test]
    fn task_backgrounded_unknown_session_returns_false() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif =
            make_task_backgrounded_notif("unknown-sess", "tc-unknown", "task-unknown", "sleep 1");
        let changed = handle_task_backgrounded(&notif, &mut app);
        assert!(!changed);
    }

    #[test]
    fn task_completed_unknown_session_returns_false() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif = make_task_completed_notif("unknown-sess", "task-unknown", "echo x", Some(0));
        let changed = handle_task_completed(&notif, &mut app);
        assert!(!changed);
    }

    #[test]
    fn monitor_event_unknown_session_returns_false() {
        let mut app = make_app_with_parent_and_child("parent-sess", "child-sess");
        let notif = make_monitor_event_notif("unknown-sess", "task-unknown", "event");
        let changed = handle_monitor_event(&notif, &mut app);
        assert!(!changed);
    }

    #[test]
    fn replayed_task_backgrounded_marks_restored_from_replay() {
        let mut app = make_app_with_agent("sess-1");

        let replayed =
            make_replayed_task_backgrounded_notif("sess-1", "tc-r", "task-r", "tail -f x.log");
        handle_task_backgrounded(&replayed, &mut app);
        let live = make_task_backgrounded_notif("sess-1", "tc-l", "task-l", "sleep 5");
        handle_task_backgrounded(&live, &mut app);

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            agent
                .session
                .bg_tasks
                .get("task-r")
                .is_some_and(|t| t.restored_from_replay),
            "isReplay-stamped TaskBackgrounded must mark restored_from_replay"
        );
        assert!(
            agent
                .session
                .bg_tasks
                .get("task-l")
                .is_some_and(|t| !t.restored_from_replay),
            "live TaskBackgrounded must not mark restored_from_replay"
        );
    }

    /// Base snapshot for the Completed-before-Backgrounded race tests; tweak fields per test (the shared helpers hardcode output/description).
    fn race_snapshot(
        task_id: &str,
        command: &str,
        exit_code: Option<i32>,
    ) -> xai_grok_tools::types::TaskSnapshot {
        xai_grok_tools::types::TaskSnapshot {
            task_id: task_id.into(),
            command: command.into(),
            display_command: None,
            cwd: "/tmp".into(),
            start_time: std::time::SystemTime::now(),
            end_time: Some(std::time::SystemTime::now()),
            output: String::new(),
            output_file: "/tmp/out.log".into(),
            truncated: false,
            exit_code,
            signal: None,
            completed: true,
            kind: Default::default(),
            block_waited: false,
            explicitly_killed: false,
            kill_result_delivered: false,
            owner_session_id: None,
            description: None,
            is_backgrounded: true,
            output_total_bytes: 0,
        }
    }

    fn completed_notif_from_snapshot(
        session_id: &str,
        task_snapshot: xai_grok_tools::types::TaskSnapshot,
        replayed: bool,
    ) -> acp::ExtNotification {
        let notif = SessionNotification {
            session_id: acp::SessionId::new(session_id),
            update: XaiSessionUpdate::TaskCompleted {
                task_snapshot,
                will_wake: false,
            },
            meta: replayed.then(crate::acp::meta::ReplayMetaStamp::replayed),
        };
        let raw = serde_json::value::to_raw_value(&notif).unwrap();
        acp::ExtNotification::new("x.ai/task_completed", std::sync::Arc::from(raw))
    }

    /// Short bg shells can exit (and `TaskCompleted` arrive) before their `TaskBackgrounded`.
    /// The late `TaskBackgrounded` must not resurrect the finished task as Running or push a stray "Task started" block.
    #[test]
    fn completed_before_backgrounded_does_not_resurrect_running() {
        let mut app = make_app_with_agent("sess-1");

        // TaskCompleted first, for a task the pager has never seen.
        let mut snapshot = race_snapshot("task-race", "echo done", Some(0));
        snapshot.output = "task output line".into();
        let done = completed_notif_from_snapshot("sess-1", snapshot, false);
        assert!(handle_task_completed(&done, &mut app));
        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            let task = agent
                .session
                .bg_tasks
                .get("task-race")
                .expect("unknown TaskCompleted must record terminal state");
            assert_eq!(task.status, BgTaskStatus::Done);
            assert_eq!(task.stdout, "task output line");
            assert_eq!(agent.scrollback.len(), 1, "completed block rendered");
            assert!(
                task.scrollback_entry_id.is_some(),
                "tombstone anchored to the completion block (viewer actions need an entry)"
            );
        }

        // The late TaskBackgrounded (with a wire description) arrives.
        let notif = SessionNotification {
            session_id: acp::SessionId::new("sess-1"),
            update: XaiSessionUpdate::TaskBackgrounded {
                tool_call_id: "tc-race".into(),
                task_id: "task-race".into(),
                command: "echo done".into(),
                cwd: "/tmp".into(),
                output_file: "/tmp/output.log".into(),
                monitor_description: None,
                description: Some("wait for build".into()),
            },
            meta: None,
        };
        let raw = serde_json::value::to_raw_value(&notif).unwrap();
        let late = acp::ExtNotification::new("x.ai/task_backgrounded", std::sync::Arc::from(raw));
        assert!(handle_task_backgrounded(&late, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let Some(task) = agent.session.bg_tasks.get("task-race") else {
            panic!("expected task-race");
        };
        assert_eq!(
            task.status,
            BgTaskStatus::Done,
            "late TaskBackgrounded must not overwrite a terminal status with Running"
        );
        assert_eq!(task.tool_call_id, "tc-race", "tool_call_id backfilled");
        assert_eq!(
            task.description.as_deref(),
            Some("wait for build"),
            "description backfilled from the late notification"
        );
        assert_eq!(task.stdout, "task output line", "snapshot stdout kept");
        assert_eq!(
            agent.session.bg_tool_call_to_task.get("tc-race"),
            Some(&"task-race".to_string())
        );
        assert_eq!(
            agent.scrollback.len(),
            1,
            "no stray 'Task started' block after the completion"
        );
        assert!(
            !agent.scrollback.needs_animation(),
            "nothing may animate as running for a finished task"
        );
    }

    /// Same race on the demotion path (foreground Execute auto-backgrounded).
    /// The pending Execute block is still demoted to a finished BgTask block and the terminal status survives.
    #[test]
    fn completed_before_backgrounded_demotion_finishes_execute_block() {
        let mut app = make_app_with_agent("sess-1");
        let tc_id = "call-race-demote";

        setup_pending_execute_tool(&mut app, tc_id);

        let done = make_task_completed_notif("sess-1", "task-demote", "sleep 9999", Some(1));
        assert!(handle_task_completed(&done, &mut app));
        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            let Some(task) = agent.session.bg_tasks.get("task-demote") else {
                panic!("expected task-demote");
            };
            assert_eq!(task.status, BgTaskStatus::Failed);
            assert_eq!(agent.scrollback.len(), 2, "Execute block + failed block");
        }

        let late = make_task_backgrounded_notif("sess-1", tc_id, "task-demote", "sleep 9999");
        assert!(handle_task_backgrounded(&late, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let Some(task) = agent.session.bg_tasks.get("task-demote") else {
            panic!("expected task-demote");
        };
        assert_eq!(
            task.status,
            BgTaskStatus::Failed,
            "terminal status survives the late demotion"
        );
        assert_eq!(agent.scrollback.len(), 2, "no extra block from the demotion");
        let entry = agent.scrollback.get(0).unwrap();
        assert!(
            matches!(entry.block, RenderBlock::BgTask(_)),
            "Execute block demoted to BgTask"
        );
        assert!(
            !agent.scrollback.needs_animation(),
            "the demoted entry must be finished, not animating"
        );
        assert!(
            agent.session.tracker.pending_tool_entry_id(tc_id).is_none(),
            "pending tool drained"
        );
    }

    /// A chunk that the shell stamps `InProgress` can arrive after `TaskCompleted`.
    /// The tasks row stays finished, the started block stays still, and the late bytes are kept.
    #[test]
    fn late_stdout_after_completion_does_not_flip_back_to_running() {
        let mut app = make_app_with_agent("sess-late");
        let tc_id = "call-late-out";
        let task_id = "task-late-out";

        let started = make_task_backgrounded_notif("sess-late", tc_id, task_id, "echo done");
        assert!(handle_task_backgrounded(&started, &mut app));
        let done = make_task_completed_notif("sess-late", task_id, "echo done", Some(0));
        assert!(handle_task_completed(&done, &mut app));
        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            let task = agent
                .session
                .bg_tasks
                .get(task_id)
                .expect("completed background command");
            assert_eq!(task.status, BgTaskStatus::Done);
            assert!(!agent.scrollback.needs_animation());
        }

        let (tx, _rx) = tokio::sync::oneshot::channel();
        let request = acp::SessionNotification::new(
            acp::SessionId::new("sess-late"),
            acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
                acp::ToolCallId::new(tc_id),
                acp::ToolCallUpdateFields::new()
                    .status(Some(acp::ToolCallStatus::InProgress))
                    .raw_output(Some(serde_json::json!({
                        "type": "Bash",
                        "output_for_prompt": "late line\n",
                    }))),
            )),
        );
        let _ = handle(
            AcpClientMessage::SessionNotification(xai_acp_lib::AcpArgs {
                request,
                response_tx: tx,
            }),
            &mut app,
        );

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let task = agent
            .session
            .bg_tasks
            .get(task_id)
            .expect("background command still recorded");
        assert_eq!(
            task.status,
            BgTaskStatus::Done,
            "late output must not mark a finished background command running"
        );
        assert_eq!(task.stdout, "late line\n");
        assert!(
            !agent.scrollback.needs_animation(),
            "late output must not animate the finished command"
        );
        let started_entry = agent
            .scrollback
            .get(0)
            .expect("task started block");
        assert!(
            !started_entry.is_running,
            "the started block stays finished when late output arrives"
        );
        assert_eq!(
            agent.scrollback.len(),
            2,
            "late output must not push another running block"
        );
    }

    /// Ctrl+B copies the execute transcript into the task, then later chunks
    /// arrive as `output_delta`. Those bytes append. A shorter ring in
    /// `output_for_prompt` must not replace the earlier lines.
    #[test]
    fn demoted_stdout_keeps_earlier_lines_when_later_chunks_are_deltas() {
        let mut app = make_app_with_agent("sess-demote-out");
        let tc_id = "call-demote-out";
        let task_id = "task-demote-out";
        setup_pending_execute_tool(&mut app, tc_id);
        {
            let agent = app.agents.get_mut(&AgentId(0)).unwrap();
            let eid = agent
                .session
                .tracker
                .pending_tool_entry_id(tc_id)
                .expect("execute block");
            let entry = agent.scrollback.get_by_id_mut(eid).expect("entry");
            let RenderBlock::ToolCall(crate::scrollback::blocks::ToolCallBlock::Execute(exec)) =
                &mut entry.block
            else {
                panic!("expected an execute block");
            };
            exec.output = Some("alpha\nbeta\n".to_string());
        }

        let started = make_task_backgrounded_notif("sess-demote-out", tc_id, task_id, "echo lines");
        assert!(handle_task_backgrounded(&started, &mut app));

        let (tx, _rx) = tokio::sync::oneshot::channel();
        let request = acp::SessionNotification::new(
            acp::SessionId::new("sess-demote-out"),
            acp::SessionUpdate::ToolCallUpdate(acp::ToolCallUpdate::new(
                acp::ToolCallId::new(tc_id),
                acp::ToolCallUpdateFields::new().raw_output(Some(serde_json::json!({
                    "type": "Bash",
                    "output_for_prompt": "beta\n",
                    "output_delta": [b'g', b'a', b'm', b'm', b'a', b'\n'],
                }))),
            )),
        );
        let _ = handle(
            AcpClientMessage::SessionNotification(xai_acp_lib::AcpArgs {
                request,
                response_tx: tx,
            }),
            &mut app,
        );

        let task = app
            .agents
            .get(&AgentId(0))
            .unwrap()
            .session
            .bg_tasks
            .get(task_id)
            .expect("demoted command");
        assert!(
            task.stdout.contains("alpha\n"),
            "earlier output must survive the move, got {:?}",
            task.stdout
        );
        assert!(
            task.stdout.contains("gamma\n"),
            "bytes after the move must be kept, got {:?}",
            task.stdout
        );
    }

    /// A completion tombstone prefers the snapshot's model-supplied description, so the race renders the same label as the normal order.
    #[test]
    fn unknown_completed_prefers_snapshot_description() {
        let mut app = make_app_with_agent("sess-1");

        let mut snapshot = race_snapshot("task-desc", "cargo build", Some(0));
        snapshot.description = Some("build the app".into());
        let done = completed_notif_from_snapshot("sess-1", snapshot, false);
        assert!(handle_task_completed(&done, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert_eq!(
            agent
                .session
                .bg_tasks
                .get("task-desc")
                .and_then(|t| t.description.as_deref()),
            Some("build the app")
        );
    }

    /// A monitor's completion tombstone keeps the Monitor rendering.
    #[test]
    fn unknown_completed_monitor_kind_marks_is_monitor() {
        let mut app = make_app_with_agent("sess-1");

        let mut snapshot = race_snapshot("task-mon", "tail -f x.log", Some(0));
        snapshot.kind = xai_grok_tools::computer::types::TaskKind::Monitor;
        let done = completed_notif_from_snapshot("sess-1", snapshot, false);
        assert!(handle_task_completed(&done, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            agent
                .session
                .bg_tasks
                .get("task-mon")
                .is_some_and(|t| t.is_monitor)
        );
    }

    /// A tombstone from a replayed completion is historical context: it must not read as new activity (mirrors restored `TaskBackgrounded`s).
    #[test]
    fn replayed_unknown_completed_marks_tombstone_restored() {
        let mut app = make_app_with_agent("sess-1");

        let snapshot = race_snapshot("task-replay", "echo hi", Some(0));
        let done = completed_notif_from_snapshot("sess-1", snapshot, true);
        assert!(handle_task_completed(&done, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        assert!(
            agent
                .session
                .bg_tasks
                .get("task-replay")
                .is_some_and(|t| t.restored_from_replay)
        );
    }

    /// A resumed session can deliver the task-started row and the workflow row after later turns
    /// are already in the transcript. Both belong in the turn that started them.
    /// A later update of the same workflow edits that row.
    #[test]
    fn resumed_background_task_and_workflow_stay_in_the_turn_that_started_them() {
        let mut app = make_app_with_agent("sess-1");
        let turn_one = 1_700_000_000_000i64;
        let started = turn_one + 500;
        let turn_two = turn_one + 60_000;
        {
            let agent = app.agents.get_mut(&AgentId(0)).unwrap();
            agent.session.loading_replay = true;
            agent.scrollback.push_block(RenderBlock::user_prompt("turn one"));
            stamp_prompt_at(&mut agent.scrollback, 0, turn_one);
            agent.scrollback.push_block(RenderBlock::user_prompt("turn two"));
            stamp_prompt_at(&mut agent.scrollback, 1, turn_two);
        }

        let task = task_backgrounded_at("sess-1", "tc-late", "task-late", "sleep 12", started);
        assert!(handle_task_backgrounded(&task, &mut app));
        let workflow = workflow_updated_at("sess-1", "wf-1", 1, started);
        assert!(handle_session_notification(&workflow, &mut app));
        let again = workflow_updated_at("sess-1", "wf-1", 2, started);
        assert!(handle_session_notification(&again, &mut app));
        let late = workflow_updated_at("sess-1", "wf-late", 1, turn_two + 5_000);
        assert!(handle_session_notification(&late, &mut app));

        let agent = app.agents.get(&AgentId(0)).unwrap();
        let labels: Vec<String> = (0..agent.scrollback.len())
            .map(|index| transcript_label(&agent.scrollback.get(index).unwrap().block))
            .collect();
        assert_eq!(
            labels,
            vec![
                "turn one".to_string(),
                "task:task-late".to_string(),
                "wf:wf-1".to_string(),
                "turn two".to_string(),
                "wf:wf-late".to_string(),
            ]
        );
    }

    fn stamp_prompt_at(
        scrollback: &mut crate::scrollback::state::ScrollbackState,
        index: usize,
        ms: i64,
    ) {
        let entry = scrollback.get_mut(index).expect("prompt row");
        entry.created_at = chrono::Utc
            .timestamp_millis_opt(ms)
            .single()
            .map(|utc: chrono::DateTime<chrono::Utc>| utc.with_timezone(&chrono::Local));
    }

    fn transcript_label(block: &RenderBlock) -> String {
        match block {
            RenderBlock::UserPrompt(prompt) => prompt.text.clone(),
            RenderBlock::BgTask(task) => format!("task:{}", task.task_id),
            RenderBlock::Workflow(workflow) => format!("wf:{}", workflow.run_id),
            _ => "other".to_string(),
        }
    }

    fn task_backgrounded_at(
        session_id: &str,
        tool_call_id: &str,
        task_id: &str,
        command: &str,
        agent_timestamp_ms: i64,
    ) -> acp::ExtNotification {
        let notif = SessionNotification {
            session_id: acp_fixtures::session_id(session_id),
            update: XaiSessionUpdate::TaskBackgrounded {
                tool_call_id: tool_call_id.into(),
                task_id: task_id.into(),
                command: command.into(),
                cwd: "/tmp".into(),
                output_file: "/tmp/output.log".into(),
                monitor_description: None,
                description: None,
            },
            meta: Some(serde_json::json!({
                "isReplay": true,
                "agentTimestampMs": agent_timestamp_ms,
            })),
        };
        acp_fixtures::ext_notification("x.ai/task_backgrounded", &notif)
    }

    fn workflow_updated_at(
        session_id: &str,
        run_id: &str,
        revision: u64,
        turn_start_ms: i64,
    ) -> acp::ExtNotification {
        let notif = SessionNotification {
            session_id: acp_fixtures::session_id(session_id),
            update: XaiSessionUpdate::WorkflowUpdated {
                run_id: run_id.into(),
                revision,
                name: "review".into(),
                objective: "check the diff".into(),
                status: "active".into(),
                foreground: false,
                phases: Vec::new(),
                current_phase: None,
                agent_budget: None,
                agents_used: 0,
                agents_reserved: 0,
                agents_remaining: None,
                agent_usage_incomplete: false,
                elapsed_ms: 1_000,
                active_agents: 0,
                current_agent_label: None,
                agents: Vec::new(),
                last_event: None,
                last_event_detail: None,
                last_event_timestamp: None,
                pause_message: None,
                result_summary: None,
            },
            meta: Some(serde_json::json!({ "turnStartMs": turn_start_ms })),
        };
        acp_fixtures::ext_notification("x.ai/session_notification", &notif)
    }

    fn bg_ctx() -> crate::scrollback::types::BlockContext {
        crate::scrollback::types::BlockContext {
            mode: crate::scrollback::types::DisplayMode::Collapsed,
            is_running: false,
            width: 120,
            raw: false,
            max_lines: None,
            appearance: crate::appearance::AppearanceConfig::default(),
            is_selected: false,
            cwd: None,
        }
    }

    fn bg_line(block: &crate::scrollback::blocks::BgTaskBlock) -> String {
        use crate::scrollback::block::BlockContent;
        let output = block.output(&bg_ctx());
        let Some(line) = output.lines.first() else {
            panic!("expected a background-task line");
        };
        line.content
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// Quitting a session kills still-running background tasks with the cancelled signal.
    /// The transcript and the `/tasks` list say cancelled. A real failure and a single-task stop do not.
    #[test]
    fn session_quit_completion_shows_the_background_task_as_cancelled() {
        let mut app = make_app_with_agent("sess-quit");
        assert!(handle_task_backgrounded(
            &make_task_backgrounded_notif("sess-quit", "tc-quit", "task-quit", "sleep 60"),
            &mut app,
        ));
        assert!(handle_task_completed(
            &make_task_completed_notif_with_signal(
                "sess-quit",
                "task-quit",
                "sleep 60",
                None,
                Some(xai_grok_tools::computer::types::CANCELLED_SIGNAL),
            ),
            &mut app,
        ));

        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            let task = agent.session.bg_tasks.get("task-quit").expect("quit task");
            assert!(task.quit_cancelled());
            let tasks = crate::app::status_blocks::tasks_block_text(agent);
            assert!(
                tasks.contains("cancelled"),
                "tasks list must say cancelled: {tasks}"
            );
            assert!(
                !tasks.contains("failed"),
                "a quit must not list the task as failed: {tasks}"
            );
            let crate::scrollback::block::RenderBlock::BgTask(done) =
                &agent.scrollback.get(1).expect("completion row").block
            else {
                panic!("expected the completion block");
            };
            let text = bg_line(done);
            assert!(text.contains("cancelled"), "{text}");
            assert!(!text.contains("failed"), "{text}");
            assert!(!text.contains("killed"), "{text}");
        }

        assert!(handle_task_backgrounded(
            &make_task_backgrounded_notif("sess-quit", "tc-fail", "task-fail", "false"),
            &mut app,
        ));
        assert!(handle_task_completed(
            &make_task_completed_notif("sess-quit", "task-fail", "false", Some(1)),
            &mut app,
        ));
        assert!(handle_task_backgrounded(
            &make_task_backgrounded_notif("sess-quit", "tc-kill", "task-kill", "sleep 5"),
            &mut app,
        ));
        assert!(handle_task_completed(
            &make_task_completed_notif_with_signal(
                "sess-quit",
                "task-kill",
                "sleep 5",
                None,
                Some("killed"),
            ),
            &mut app,
        ));
        {
            let agent = app.agents.get(&AgentId(0)).unwrap();
            let crate::scrollback::block::RenderBlock::BgTask(failed) =
                &agent.scrollback.get(3).expect("failed row").block
            else {
                panic!("failed block");
            };
            assert_eq!(failed.task_id, "task-fail");
            let failed_text = bg_line(failed);
            assert!(failed_text.contains("failed"), "{failed_text}");
            let crate::scrollback::block::RenderBlock::BgTask(killed) =
                &agent.scrollback.get(5).expect("killed row").block
            else {
                panic!("killed block");
            };
            assert_eq!(killed.task_id, "task-kill");
            let killed_text = bg_line(killed);
            assert!(killed_text.contains("killed"), "{killed_text}");
            assert!(!killed_text.contains("cancelled"), "{killed_text}");
        }
    }

