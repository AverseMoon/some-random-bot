use crate::commands::*;

pub struct PingCommand;

#[async_trait::async_trait]
impl Command for PingCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        ctx.reply("Pong :ping_pong:").await?;
        Ok(())
    }
}