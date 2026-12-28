use std::borrow::Cow;
use std::sync::Arc;
use async_trait::async_trait;
use crate::commands::{Command, CommandContext, CommandError, CommandResult};
use crate::court::CourtCase;
use crate::util::Selector;

pub struct SueCommand;

#[async_trait]
impl Command for SueCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        if ctx.msg.guild_id == None {
            return CommandError::ns("use this in a server you goober")
        }

        let args = ctx.args.trim();
        if args.is_empty() { return CommandError::ns("usage: sue <user> <reason?>"); }
        let (user, reason) = args.split_once(' ').unwrap_or((args, ""));

        if let Some(user) = Selector::default().guild(ctx.msg.guild_id).select_user(&ctx.ctx, user).await {
            let plaintiff = ctx.msg.author.id;
            let defendant = user.id;

            if plaintiff == defendant {
                return CommandError::ns("you cant sue yourself silly");
            }
            if user.bot && defendant != 1520135212023939164 {
                return CommandError::ns("you cant sue a bot");
            }

            ctx.bot.watched_messages.write().await.insert(ctx.reply(&match rand::random_range(0..3) {
                0 => format!("<@{defendant}>, this piece of shit is sueing you it seems...\n-# reply to the most recent message in the reply chain in order to add information to the case. when ready, <@{plaintiff}> or <@{defendant}> may reply with `verdict` to call in the judge."),
                1 => format!("congrats <@{defendant}>, you have been awarded dumbass of the day by <@{plaintiff}>!\n-# if you disagree with this, reply to the most recent message in the reply chain with whatever bullshit makes your case sound better. and when ready, <@{plaintiff}> or <@{defendant}> may reply `verdict` to request the judge."),
                _ => format!("well <@{defendant}>, it appears you are in quite the situation as <@{plaintiff}> sued you!\n-# in order to add your evidence to this case to prove just how stupid you are, reply to the most recent message in the reply chain with your 10 page essay (but pls dont tokens are expensive). at any moment, <@{plaintiff}> or <@{defendant}> may say `verdict` to call for the judge.")
            }).await?.id, Arc::new(CourtCase {
                plaintiff, defendant,
                reason: reason.to_string(),
                messages: Default::default(),
            }));
            Ok(())
        } else {
            CommandError::ns("idk who that is so sorry bud you cant sue them")
        }
    }

    fn short_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("sue somebody - dougdoug style"))
    }
}