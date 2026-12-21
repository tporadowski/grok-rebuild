//! Regression tests: rewind must remove the rewound turn even when the session contains synthetic-origin turns.
//! Synthetic origins include auto-wake task/subagent completions, notification drains, and scheduler fires.
//!
//! Those turns increment `prompt_index` but push a *synthetic* `User` item.
//! Truncation that counts only non-synthetic `User` items therefore leaves the "rewound" turn in the model's context.

use super::support::{create_test_actor, create_test_actor_with_chat_persistence};

use crate::sampling::ConversationItem;
use crate::session::storage::StorageAdapter;
use crate::session::{RewindMode, RewindRequest};

/// Build the canonical session shape that triggered the bug.
/// ```text [Sys, User(user_info), U0(real), A0, U1(auto-wake, synthetic), A1, U2(real), A2] prompt_index = 3, prompt_texts = [P0, TASK_WAKE, P2] ```.
/// Turn 1 is a background-task auto-wake (`PromptOrigin::TaskCompleted`): it consumed a prompt index but its user item is synthetic.
fn seed_conversation(mark_turn_starts: bool) -> Vec<ConversationItem> {
    let turn_user = |text: &str, idx: usize| {
        let mut item = ConversationItem::user(text);
        if mark_turn_starts {
            item.set_prompt_index(idx);
        }
        item
    };
    let auto_wake = |text: &str, idx: usize| {
        let mut item = ConversationItem::task_completed(text);
        if mark_turn_starts {
            item.set_prompt_index(idx);
        }
        item
    };
    vec![
        ConversationItem::system("SYS"),
        ConversationItem::user("<user_info>OS: test</user_info>"),
        turn_user("P0", 0),
        ConversationItem::assistant("A0"),
        auto_wake("Background task abc completed", 1),
        ConversationItem::assistant("A1"),
        turn_user("P2", 2),
        ConversationItem::assistant("A2"),
    ]
}

async fn run_rewind_over_synthetic_turn(mark_turn_starts: bool) {
    let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
    let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
    let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

    let mut snap = actor
        .chat_state_handle
        .snapshot()
        .await
        .expect("snapshot available");
    snap.conversation = seed_conversation(mark_turn_starts);
    snap.prompt_index = 3;
    snap.prompt_texts = vec![
        "P0".into(),
        "Background task abc completed".into(),
        "P2".into(),
    ];
    snap.last_compaction_prompt_index = None;
    actor.chat_state_handle.restore_snapshot(snap);

    // Rewind to prompt #2: "restore state before P2 ran"
    let resp = actor
        .handle_rewind(RewindRequest {
            target_prompt_index: 2,
            force: true,
            mode: RewindMode::ConversationOnly,
        })
        .await
        .expect("handle_rewind ok");
    assert!(resp.success, "rewind should succeed: {resp:?}");
    assert_eq!(resp.prompt_text.as_deref(), Some("P2"));

    let conv = actor.chat_state_handle.get_conversation().await;
    let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();

    assert!(
        !texts.iter().any(|t| t == "P2" || t == "A2"),
        "rewound turn must not stay in the model's context \
         (mark_turn_starts={mark_turn_starts}): {texts:?}"
    );
    assert_eq!(
        texts,
        vec![
            "SYS",
            "<user_info>OS: test</user_info>",
            "P0",
            "A0",
            "Background task abc completed",
            "A1",
        ],
        "conversation must keep prompts 0..=1 only"
    );
    assert_eq!(actor.chat_state_handle.get_prompt_index().await, 2);
}

/// Marker-less items come from sessions persisted before `UserItem.prompt_index` existed.
/// The counting fallback must classify the synthetic auto-wake item as a turn start.
#[tokio::test(flavor = "current_thread")]
async fn rewind_removes_turn_after_synthetic_auto_wake_unmarked() {
    let local = tokio::task::LocalSet::new();
    local.run_until(run_rewind_over_synthetic_turn(false)).await;
}

/// Marked items (what `turn.rs` stamps on every turn start): the explicit per-item prompt index takes priority.
#[tokio::test(flavor = "current_thread")]
async fn rewind_removes_turn_after_synthetic_auto_wake_marked() {
    let local = tokio::task::LocalSet::new();
    local.run_until(run_rewind_over_synthetic_turn(true)).await;
}

/// Opening or executing `/rewind` aborts a compaction that is still summarizing.
/// A compact that starts after that scope ends gets a fresh token.
#[tokio::test(flavor = "current_thread")]
async fn rewind_cancels_a_compaction_that_is_still_summarizing() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            let (listing, listing_scope) = actor.compaction.cancel.enter();
            let _points = actor.get_rewind_points().await;
            assert!(
                listing.is_cancelled(),
                "opening /rewind must abort the summarizer"
            );
            drop(listing_scope);

            let (executing, executing_scope) = actor.compaction.cancel.enter();
            assert!(
                !executing.is_cancelled(),
                "a compact that starts after the listing scope ends is a new run"
            );
            let _ = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: false,
                    mode: RewindMode::ConversationOnly,
                })
                .await;
            assert!(
                executing.is_cancelled(),
                "executing /rewind must abort the summarizer"
            );
            drop(executing_scope);
        })
        .await;
}

/// `/rewind` lists the prompts the user typed and skips an automatic task-wake turn between them.
#[tokio::test(flavor = "current_thread")]
async fn rewind_points_list_only_prompts_the_user_typed() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            for mark_turn_starts in [false, true] {
                let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
                let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
                let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;
                let mut snap = actor
                    .chat_state_handle
                    .snapshot()
                    .await
                    .expect("snapshot available");
                snap.conversation = seed_conversation(mark_turn_starts);
                snap.prompt_index = 3;
                snap.prompt_texts = vec![
                    "P0".into(),
                    "Background task abc completed".into(),
                    "P2".into(),
                ];
                actor.chat_state_handle.restore_snapshot(snap);

                let points = actor.get_rewind_points().await;
                let listed: Vec<(usize, Option<&str>)> = points
                    .rewind_points
                    .iter()
                    .map(|point| (point.prompt_index, point.prompt_preview.as_deref()))
                    .collect();
                assert_eq!(
                    listed,
                    vec![(0, Some("P0")), (2, Some("P2"))],
                    "mark_turn_starts={mark_turn_starts}"
                );
            }
        })
        .await;
}

/// Rewind on a session with no prompts: the picker has nothing to offer and an execute request is rejected (no silent no-op "success").
#[tokio::test(flavor = "current_thread")]
async fn rewind_with_no_prompts_lists_no_points_and_rejects_execute() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            let points = actor.get_rewind_points().await;
            assert!(
                points.rewind_points.is_empty(),
                "fresh session must expose zero rewind points: {points:?}"
            );

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(!resp.success, "rewind with no prompts must be rejected");
            assert!(
                resp.error
                    .as_deref()
                    .unwrap_or("")
                    .contains("Cannot rewind"),
                "rejection must carry a clear error: {resp:?}"
            );
        })
        .await;
}

/// Rewind to the conversation start (target = 0) keeps only the session preamble, even when turn 0 exists alongside synthetic auto-wake turns.
/// The preamble is the System item, the user_info item, and any pre-turn synthetic reminders.
#[tokio::test(flavor = "current_thread")]
async fn rewind_to_start_keeps_only_preamble() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            let mut conversation = seed_conversation(true);
            // Pre-turn reminder in the preamble prefix must survive target=0.
            conversation.insert(2, ConversationItem::system_reminder("skills"));
            let mut snap = actor
                .chat_state_handle
                .snapshot()
                .await
                .expect("snapshot available");
            snap.conversation = conversation;
            snap.prompt_index = 3;
            snap.prompt_texts = vec![
                "P0".into(),
                "Background task abc completed".into(),
                "P2".into(),
            ];
            actor.chat_state_handle.restore_snapshot(snap);

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "rewind to start should succeed: {resp:?}");
            assert_eq!(resp.prompt_text.as_deref(), Some("P0"));

            let conv = actor.chat_state_handle.get_conversation().await;
            let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();
            assert_eq!(
                texts,
                vec!["SYS", "<user_info>OS: test</user_info>", "skills"],
                "target 0 must keep only the preamble prefix"
            );
            assert_eq!(actor.chat_state_handle.get_prompt_index().await, 0);

            // With prompt_index back at 0 the session behaves like a fresh one: no points, further rewinds rejected
            assert!(actor.get_rewind_points().await.rewind_points.is_empty());
            let again = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(!again.success, "no prompts left to rewind: {again:?}");
        })
        .await;
}

/// Two sequential rewinds narrow the history correctly each time.
/// The second rewind operates on the already-truncated conversation, with markers still present on the surviving items.
#[tokio::test(flavor = "current_thread")]
async fn rewind_twice_narrows_history_each_time() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            // 5 turns: real, wake, real, wake, real.
            let marked = |text: &str, idx: usize| {
                let mut item = ConversationItem::user(text);
                item.set_prompt_index(idx);
                item
            };
            let marked_wake = |text: &str, idx: usize| {
                let mut item = ConversationItem::task_completed(text);
                item.set_prompt_index(idx);
                item
            };
            let mut snap = actor
                .chat_state_handle
                .snapshot()
                .await
                .expect("snapshot available");
            snap.conversation = vec![
                ConversationItem::system("SYS"),
                ConversationItem::user("<user_info>OS: test</user_info>"),
                marked("P0", 0),
                ConversationItem::assistant("A0"),
                marked_wake("W1", 1),
                ConversationItem::assistant("A1"),
                marked("P2", 2),
                ConversationItem::assistant("A2"),
                marked_wake("W3", 3),
                ConversationItem::assistant("A3"),
                marked("P4", 4),
                ConversationItem::assistant("A4"),
            ];
            snap.prompt_index = 5;
            snap.prompt_texts = vec![
                "P0".into(),
                "W1".into(),
                "P2".into(),
                "W3".into(),
                "P4".into(),
            ];
            actor.chat_state_handle.restore_snapshot(snap);

            // First rewind: to turn 3 (drops W3, A3, P4, A4).
            let first = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 3,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(first.success, "{first:?}");
            assert_eq!(first.prompt_text.as_deref(), Some("W3"));
            let conv = actor.chat_state_handle.get_conversation().await;
            let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();
            assert_eq!(
                texts,
                vec![
                    "SYS",
                    "<user_info>OS: test</user_info>",
                    "P0",
                    "A0",
                    "W1",
                    "A1",
                    "P2",
                    "A2",
                ],
                "first rewind keeps turns 0..=2"
            );
            assert_eq!(actor.chat_state_handle.get_prompt_index().await, 3);

            // Second rewind: to turn 1 (drops W1, A1, P2, A2).
            let second = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 1,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(second.success, "{second:?}");
            assert_eq!(second.prompt_text.as_deref(), Some("W1"));
            let conv = actor.chat_state_handle.get_conversation().await;
            let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();
            assert_eq!(
                texts,
                vec!["SYS", "<user_info>OS: test</user_info>", "P0", "A0"],
                "second rewind keeps only turn 0"
            );
            assert_eq!(actor.chat_state_handle.get_prompt_index().await, 1);

            // Picker after two rewinds offers exactly turn 0.
            let points = actor.get_rewind_points().await;
            let indices: Vec<usize> = points
                .rewind_points
                .iter()
                .map(|p| p.prompt_index)
                .collect();
            assert_eq!(indices, vec![0]);
        })
        .await;
}

/// Midpoint rewind with synthetic turns on both sides of the cut, in both marker and counting-fallback modes.
#[tokio::test(flavor = "current_thread")]
async fn rewind_to_midpoint_with_synthetic_turns_on_both_sides() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            for mark_turn_starts in [false, true] {
                let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
                let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
                let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

                let user = |text: &str, idx: usize| {
                    let mut item = ConversationItem::user(text);
                    if mark_turn_starts {
                        item.set_prompt_index(idx);
                    }
                    item
                };
                let wake = |text: &str, idx: usize| {
                    let mut item = ConversationItem::task_completed(text);
                    if mark_turn_starts {
                        item.set_prompt_index(idx);
                    }
                    item
                };
                let mut snap = actor
                    .chat_state_handle
                    .snapshot()
                    .await
                    .expect("snapshot available");
                snap.conversation = vec![
                    ConversationItem::system("SYS"),
                    ConversationItem::user("<user_info>OS: test</user_info>"),
                    user("P0", 0),
                    ConversationItem::assistant("A0"),
                    wake("W1", 1),
                    ConversationItem::assistant("A1"),
                    user("P2", 2),
                    ConversationItem::assistant("A2"),
                    wake("W3", 3),
                    ConversationItem::assistant("A3"),
                    user("P4", 4),
                    ConversationItem::assistant("A4"),
                ];
                snap.prompt_index = 5;
                snap.prompt_texts = vec![
                    "P0".into(),
                    "W1".into(),
                    "P2".into(),
                    "W3".into(),
                    "P4".into(),
                ];
                actor.chat_state_handle.restore_snapshot(snap);

                let resp = actor
                    .handle_rewind(RewindRequest {
                        target_prompt_index: 2,
                        force: true,
                        mode: RewindMode::ConversationOnly,
                    })
                    .await
                    .expect("handle_rewind ok");
                assert!(resp.success, "mark={mark_turn_starts}: {resp:?}");
                assert_eq!(resp.prompt_text.as_deref(), Some("P2"));

                let conv = actor.chat_state_handle.get_conversation().await;
                let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();
                assert_eq!(
                    texts,
                    vec![
                        "SYS",
                        "<user_info>OS: test</user_info>",
                        "P0",
                        "A0",
                        "W1",
                        "A1",
                    ],
                    "midpoint rewind keeps turns 0..=1 (mark={mark_turn_starts})"
                );
                assert_eq!(actor.chat_state_handle.get_prompt_index().await, 2);
            }
        })
        .await;
}

/// Rewind to the auto-wake turn itself (target = 1) must cut the auto-wake item and everything after it.
#[tokio::test(flavor = "current_thread")]
async fn rewind_to_synthetic_auto_wake_turn_cuts_at_the_wake() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            let mut snap = actor
                .chat_state_handle
                .snapshot()
                .await
                .expect("snapshot available");
            snap.conversation = seed_conversation(true);
            snap.prompt_index = 3;
            snap.prompt_texts = vec![
                "P0".into(),
                "Background task abc completed".into(),
                "P2".into(),
            ];
            actor.chat_state_handle.restore_snapshot(snap);

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 1,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "rewind should succeed: {resp:?}");

            let conv = actor.chat_state_handle.get_conversation().await;
            let texts: Vec<String> = conv.iter().map(|c| c.text_content()).collect();
            assert_eq!(
                texts,
                vec!["SYS", "<user_info>OS: test</user_info>", "P0", "A0"],
                "auto-wake turn and everything after it must be removed"
            );
            assert_eq!(actor.chat_state_handle.get_prompt_index().await, 1);
        })
        .await;
}

/// `/rewind` publishes the scaled estimate of the kept conversation, and a files-only rewind publishes nothing.
#[tokio::test(flavor = "current_thread")]
async fn rewind_response_carries_scaled_context_tokens() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;

            let mut snap = actor
                .chat_state_handle
                .snapshot()
                .await
                .expect("snapshot available");
            snap.conversation = vec![
                ConversationItem::user("preamble"),
                ConversationItem::user("x".repeat(4000)),
                ConversationItem::user("y".repeat(4000)),
            ];
            snap.prompt_index = 2;
            snap.prompt_texts = vec!["kept".into(), "dropped".into()];
            snap.total_tokens = 100_000;
            snap.estimate_at_last_response = 80_000;
            snap.last_compaction_prompt_index = None;
            actor.chat_state_handle.restore_snapshot(snap);

            let seeded = actor
                .chat_state_handle
                .snapshot()
                .await
                .expect("seeded snapshot");
            let keep = crate::sampling::conversation_truncate_for_prompt(&seeded.conversation, 1);
            let kept = seeded.conversation.get(..keep).expect("cut in range");
            let base = xai_chat_state::estimate_conversation_tokens(kept);
            let expected = xai_chat_state::scaled_context_tokens(100_000, 80_000, base);
            assert!(
                keep < seeded.conversation.len() && expected > 0 && expected < 100_000,
                "fixture must scale the kept conversation under the pre-cut total (base {base}, expected {expected})"
            );
            let kept_texts: Vec<String> = kept.iter().map(|item| item.text_content()).collect();

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 1,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "{resp:?}");
            assert_eq!(resp.context_tokens, Some(expected));
            assert_eq!(
                actor
                    .chat_state_handle
                    .try_get_estimated_total_tokens()
                    .await,
                Some(expected)
            );
            let conv = actor.chat_state_handle.get_conversation().await;
            let texts: Vec<String> = conv.iter().map(|item| item.text_content()).collect();
            assert_eq!(texts, kept_texts);

            let files = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: true,
                    mode: RewindMode::FilesOnly,
                })
                .await
                .expect("files-only rewind ok");
            assert!(files.success, "{files:?}");
            assert!(files.context_tokens.is_none());
            assert_eq!(
                actor
                    .chat_state_handle
                    .try_get_estimated_total_tokens()
                    .await,
                Some(expected)
            );
        })
        .await;
}

fn marked_prompt(text: &str, idx: usize) -> ConversationItem {
    let mut item = ConversationItem::user(text);
    item.set_prompt_index(idx);
    item
}

async fn seed_timeline(
    actor: &super::SessionActor,
    conversation: Vec<ConversationItem>,
    prompt_texts: Vec<String>,
    turns: u32,
) {
    let prompt_index = prompt_texts.len();
    let mut snap = actor
        .chat_state_handle
        .snapshot()
        .await
        .expect("snapshot available");
    snap.conversation = conversation;
    snap.prompt_index = prompt_index;
    snap.prompt_texts = prompt_texts;
    snap.last_compaction_prompt_index = None;
    actor.chat_state_handle.restore_snapshot(snap);
    for _ in 0..turns {
        actor.signals_handle().increment_turn();
    }
    actor.signals_handle().record_tool_call("bash");
    let signals = actor.signals_handle().snapshot().await.expect("signals");
    assert_eq!(signals.turn_count, turns);
    assert_eq!(signals.tool_call_count, 1);
}

/// `/context` reads the signals turn counter. A rewind target is the number of turns that remain.
#[tokio::test(flavor = "current_thread")]
async fn context_turn_count_follows_a_rewind_whose_turn_start_was_not_stored() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, mut persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;
            // Prompts 0, 1, and 2 have run. Prompt 2's turn start was never stored.
            seed_timeline(
                &actor,
                vec![
                    ConversationItem::system("SYS"),
                    ConversationItem::user("<user_info>OS: test</user_info>"),
                    marked_prompt("P0", 0),
                    ConversationItem::assistant("A0"),
                    marked_prompt("P1", 1),
                    ConversationItem::assistant("A1"),
                    ConversationItem::assistant("A2"),
                ],
                vec!["P0".into(), "P1".into(), "unshown".into()],
                3,
            )
            .await;

            let preview = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 2,
                    force: false,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("preview ok");
            assert!(!preview.success);
            assert_eq!(actor.build_session_info().await.context.turn_count, 3);

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 2,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "{resp:?}");
            assert_eq!(actor.chat_state_handle.get_prompt_index().await, 2);

            let info = actor.build_session_info().await;
            assert_eq!(info.context.turn_count, 2);
            let signals = actor.signals_handle().snapshot().await.expect("signals");
            assert_eq!(signals.turn_count, 2);
            assert_eq!(signals.user_message_count, 2);
            assert_eq!(signals.tool_call_count, 1);

            let mut persisted = false;
            while let Ok(msg) = persistence_rx.try_recv() {
                if let crate::session::persistence::PersistenceMsg::Signals(signals) = msg {
                    assert_eq!(signals.turn_count, 2);
                    persisted = true;
                }
            }
            assert!(persisted, "rewind must persist the shortened turn count");

            let files = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 0,
                    force: true,
                    mode: RewindMode::FilesOnly,
                })
                .await
                .expect("files-only ok");
            assert!(files.success, "{files:?}");
            assert_eq!(actor.build_session_info().await.context.turn_count, 2);
        })
        .await;
}

/// A reload keeps the clipped count when the rewind turn's start was never stored.
/// The reloaded transcript's user-item seed is a different number, and it has no tool call.
#[tokio::test(flavor = "current_thread")]
async fn context_turn_count_survives_reload_when_the_rewind_turn_start_was_missed() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let session_dir = tempfile::tempdir().expect("tempdir");
            let session_info = crate::session::info::Info {
                id: agent_client_protocol::SessionId::new("v103-x09-reload"),
                cwd: session_dir.path().to_string_lossy().to_string(),
            };
            let sampling_client = crate::sampling::Client::new(xai_grok_sampler::SamplerConfig {
                api_key: Some("test-key".to_string()),
                base_url: "http://localhost".to_string(),
                model: "test-model".to_string(),
                context_window: 200_000,
                ..Default::default()
            })
            .expect("sampling client");
            let persistence = crate::session::persistence::new_with_explicit_dir(
                &session_info,
                session_dir.path().to_path_buf(),
                agent_client_protocol::ModelId::new("test-model"),
                sampling_client,
                crate::test_support::TEST_MODEL.to_owned(),
                crate::session::persistence::ExplicitSessionOpen::New {
                    identity: None,
                    next_trace_turn: None,
                },
            )
            .await
            .expect("persistence actor");
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor_with_chat_persistence(
                0,
                200_000,
                80,
                gateway_tx,
                persistence.tx.clone(),
                Box::new(
                    crate::session::chat_persistence::ChannelChatPersistence::new(
                        persistence.tx.clone(),
                    ),
                ),
            )
            .await
            .0;
            // Prompts 0 and 1 are stored. An unmarked followup is not a turn.
            // Prompt 2, the turn that rewinds, never stored its start.
            seed_timeline(
                &actor,
                vec![
                    ConversationItem::system("SYS"),
                    ConversationItem::user("<user_info>OS: test</user_info>"),
                    marked_prompt("P0", 0),
                    ConversationItem::assistant("A0"),
                    ConversationItem::user("mid-turn followup"),
                    marked_prompt("P1", 1),
                    ConversationItem::assistant("A1"),
                    ConversationItem::assistant("A2"),
                ],
                vec!["P0".into(), "P1".into(), "unshown".into()],
                3,
            )
            .await;

            let mut stale = crate::session::signals::SessionSignals::default();
            stale.turn_count = 7;
            stale.tool_call_count = 0;
            persistence
                .tx
                .send(crate::session::persistence::PersistenceMsg::Signals(stale))
                .expect("stale signals");
            flush_persistence(&persistence.tx).await;

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 2,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "{resp:?}");
            assert_eq!(actor.build_session_info().await.context.turn_count, 2);
            flush_persistence(&persistence.tx).await;

            let storage = crate::session::storage::JsonlStorageAdapter::with_explicit_session_dir(
                session_dir.path().to_path_buf(),
            );
            let loaded = storage
                .load_session_without_updates(&session_info)
                .await
                .expect("reload");
            let texts: Vec<String> = loaded
                .chat_history
                .iter()
                .map(|item| item.text_content())
                .collect();
            assert!(texts.iter().any(|text| text == "A2"), "{texts:?}");
            assert!(
                texts.iter().any(|text| text == "mid-turn followup"),
                "{texts:?}"
            );
            assert!(!texts.iter().any(|text| text == "unshown"), "{texts:?}");
            let user_items = loaded
                .chat_history
                .iter()
                .filter(|item| matches!(item, ConversationItem::User(_)))
                .count();
            let reseed_turns = user_items.saturating_sub(1);
            let mut reseed_tools = 0u32;
            for item in &loaded.chat_history {
                if let ConversationItem::Assistant(assistant) = item {
                    reseed_tools += u32::try_from(assistant.tool_calls.len()).unwrap_or(u32::MAX);
                }
            }
            assert_eq!(
                user_items, 4,
                "user_info, P0, the unmarked followup, and P1"
            );
            assert_ne!(
                reseed_turns, 2,
                "a reseed of this transcript must not equal the rewind target"
            );
            assert_eq!(reseed_tools, 0);

            let persisted = loaded
                .signals
                .expect("the rewind clip must leave signals.json");
            assert_eq!(persisted.turn_count, 2);
            assert_eq!(persisted.tool_call_count, 1);

            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (fresh_tx, _fresh_rx) = tokio::sync::mpsc::unbounded_channel();
            let fresh = create_test_actor(0, 200_000, 80, gateway_tx, fresh_tx).await;
            let mut snap = fresh
                .chat_state_handle
                .snapshot()
                .await
                .expect("fresh snapshot");
            snap.conversation = loaded.chat_history;
            fresh.chat_state_handle.restore_snapshot(snap);
            fresh.signals_handle().restore_signals(persisted);
            let info = fresh.build_session_info().await;
            assert_eq!(info.context.turn_count, 2);
            assert_eq!(info.context.tool_call_count, 1);
        })
        .await;
}

async fn flush_persistence(
    tx: &tokio::sync::mpsc::UnboundedSender<crate::session::persistence::PersistenceMsg>,
) {
    let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
    tx.send(crate::session::persistence::PersistenceMsg::FlushAndAck { respond_to: ack_tx })
        .expect("flush send");
    ack_rx.await.expect("flush ack").expect("flush ok");
}

/// The same counter drops when every turn start is present.
#[tokio::test(flavor = "current_thread")]
async fn context_turn_count_follows_a_rewind_when_turn_starts_are_stored() {
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let (gateway_tx, _gateway_rx) = tokio::sync::mpsc::unbounded_channel();
            let (persistence_tx, _persistence_rx) = tokio::sync::mpsc::unbounded_channel();
            let actor = create_test_actor(0, 200_000, 80, gateway_tx, persistence_tx).await;
            seed_timeline(
                &actor,
                seed_conversation(true),
                vec![
                    "P0".into(),
                    "Background task abc completed".into(),
                    "P2".into(),
                ],
                3,
            )
            .await;

            let resp = actor
                .handle_rewind(RewindRequest {
                    target_prompt_index: 1,
                    force: true,
                    mode: RewindMode::ConversationOnly,
                })
                .await
                .expect("handle_rewind ok");
            assert!(resp.success, "{resp:?}");
            assert_eq!(actor.build_session_info().await.context.turn_count, 1);

            actor.signals_handle().increment_turn();
            let next = actor.signals_handle().snapshot().await.expect("signals");
            assert_eq!(next.turn_count, 2);
        })
        .await;
}
