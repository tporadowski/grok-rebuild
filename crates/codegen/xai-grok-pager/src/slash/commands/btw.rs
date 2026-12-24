//! `/btw` asks a side question without interrupting the running agent.
//!
//! The dispatch layer fires the returned `Action::SendBtw` as an ACP ext method (`x.ai/btw`) that bypasses the prompt queue.

use crate::app::actions::Action;
use crate::slash::command::{CommandExecCtx, CommandResult, SlashCommand, slash_meta};

pub struct BtwCommand;

impl SlashCommand for BtwCommand {
    slash_meta! {
        name: "btw",
        aliases: ["side"],
        description: "Ask a side question without interrupting",
        usage: "/btw <question>",
        takes_args: true,
        args_required: true,
        session_scoped: true,
        arg_placeholder: "<question>",
    }

    fn run(&self, _ctx: &mut CommandExecCtx, args: &str) -> CommandResult {
        CommandResult::Action(Action::SendBtw {
            question: args.trim().to_string(),
            images: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acp::model_state::ModelState;
    use crate::app::bundle::BundleState;
    use crate::slash::command::CommandExecCtx;

    #[test]
    fn side_is_an_alias_for_btw() {
        let cmd = BtwCommand;
        assert_eq!(cmd.aliases(), &["side"]);
        let models = ModelState::default();
        let bundle = BundleState::default();
        let mut ctx = CommandExecCtx {
            models: &models,
            session_id: None,
            bundle_state: &bundle,
            screen_mode: crate::app::ScreenMode::Inline,
            billing_surface_visible: true,
            usage_command_visible: true,
            pager_state: crate::settings::PagerLocalSnapshot {
                multiline_mode: false,
                yolo_mode: false,
                ..crate::settings::PagerLocalSnapshot::default()
            },
        };
        assert!(matches!(
            cmd.run(&mut ctx, "  what does WBC stand for? "),
            CommandResult::Action(Action::SendBtw { question, images })
                if question == "what does WBC stand for?" && images.is_empty()
        ));
    }
}
