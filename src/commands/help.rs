use crate::commands::*;

pub struct HalpCommand;

#[async_trait::async_trait]
impl Command for HalpCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        if ctx.args.is_empty() {
            for (name, command) in &ctx.bot.commands.commands_by_name {

            }

            Ok(())
        } else {
            if let Some(command) = &ctx.bot.commands.commands_by_name.get(ctx.args) && let Some(text) = command.long_help_text() {
                ctx.reply(&*text).await?;
                Ok(())
            } else {
                Err(CommandError::notify(anyhow!("help: command does not exist"))) // if the command does not have help text we gaslight them into thinking it does not exist >:3
            }
        }
    }
}