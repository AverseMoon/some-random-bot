use std::process::exit;
use crate::commands::*;
use crate::config::*;

pub struct KysCommand;

#[async_trait::async_trait]
impl Command for KysCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        println!("{:?}", ctx.user_config);
        // 100% totally not a 1 in 1000 chance to ignore perms
        if ctx.user_config.read().await.perms < UserPerms::Admin && !rand::random_ratio(1, 1000) {
            return Err(CommandError::notify(anyhow!("i was told to not blindly follow a stranger's instructions")));
        }

        let n = ctx.bot.save_shit.saved.notified();
        ctx.bot.save_shit.save.notify_one();
        n.await;

        let _ = ctx.reply("goodbye cruel world").await;
        exit(-1)
    }
}