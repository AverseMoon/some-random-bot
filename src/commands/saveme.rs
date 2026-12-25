use crate::commands::*;
use crate::config::MemberId;

pub struct SaveMeCommand;

#[async_trait::async_trait]
impl Command for SaveMeCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        match ctx.args {
            "" | "user" => {
                let id = ctx.msg.author.id;
                drop(ctx.bot.config.get_user_config(&id));
                ctx.bot.save_shit.save.notify_one();
                ctx.reply(&format!("done! look for /configs/users/{}.json", id)).await?;
                Ok(())
            },
            "guild" if let Some(id) = ctx.msg.guild_id => {
                drop(ctx.bot.config.get_guild_config(&id));
                ctx.bot.save_shit.save.notify_one();
                ctx.reply(&format!("done! look for /configs/guilds/{}.json", id)).await?;
                Ok(())
            },
            "member" if let Some(gid) = ctx.msg.guild_id => {
                let uid = ctx.msg.author.id;
                drop(ctx.bot.config.get_member_config(&MemberId(gid, uid)));
                ctx.bot.save_shit.save.notify_one();
                ctx.reply(&format!("done! look for /configs/members/{}.{}.json", gid, uid)).await?;
                Ok(())
            },

            _ => Err(CommandError::notify(anyhow!("unknown option {}", ctx.args))),
        }
    }
}