use crate::commands::*;

pub struct LobotomyCommand;

#[async_trait::async_trait]
impl Command for LobotomyCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        ctx.reply("So thats what they did to me").await?;
        Ok(())
    }

    fn long_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("ask iski"))
    }
}