use std::borrow::Cow;
use crate::commands::*;

pub struct HalpCommand;

#[async_trait::async_trait]
impl Command for HalpCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        if ctx.args.is_empty() {
            let mut s = String::with_capacity(2000);
            s.push_str("command list:");

            for (name, command) in &ctx.bot.commands.commands_by_name {
                let Some(help_text) = command.short_help_text() else { continue };
                s.push_str(&format!("\n- `{name}`: {help_text}"));
            }

            ctx.reply(&s).await?;
            Ok(())
        } else if let Some(command) = &ctx.bot.commands.commands_by_name.get(ctx.args.trim()) {
            if let Some(text) = command.long_help_text() {
                ctx.reply(&text).await?;
                Ok(())
            } else if let Some(short) = command.short_help_text() {
                ctx.reply(&short).await?;
                Ok(())
            } else {
                CommandError::ns("help: unknown command") // gaslighting >:3
            }
        } else {
            CommandError::ns("help: unknown command")
        }
    }

    fn short_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("help with commmand usages"))
    }

    fn long_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("help with command usages\nusages:\n- `help`: lists all commands with a shortened help text\n- `help <command>`: shows the long help text for the given command"))
    }
}