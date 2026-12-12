// i commented my code just for you iski, so you better be reading this at some point in time

mod commands;

use std::{env, fs};
use serenity::all::*;
use crate::commands::*;
use crate::commands::lobotomy::LobotomyCommand;
use crate::commands::ping::PingCommand;

const PREFIX: &str = "^";

#[derive(Default)]
struct Handler {
    pub commands: Commands,
}

#[async_trait::async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot { return; }
        let Some(content) = msg.content.strip_prefix(PREFIX) else { return }; // try to remove the prefix (if it begins with the prefix), otherwise return
        let content = content.trim_end().to_string(); // trim leading whitespaces, and then clone it to a String so we can move the Message later

        let (name, args) = content.split_once(' ') // split the first occurrence of space
            .unwrap_or_else(|| (&*content, "")); // if there are no spaces found, we just use the original message content

        let context = CommandContext {
            name, args,
            ctx: &ctx, msg: &msg,
        };

        let Err(error) = self.commands.execute(context).await else { return };
        match error {
            CommandError::Notify(error) => {
                let _ = msg.reply(&ctx.http, error.to_string()).await;
                eprintln!("Error while handling command '{}': {}", content, error);
            }
            CommandError::Log(error) => {
                eprintln!("Error while handling command '{}': {}", content, error);
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let super_duper_extremely_secret_do_not_share_this_ever_token =
        env::var("TOKEN").unwrap_or_else(|_| fs::read_to_string("./.token").expect("No token found"));

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut handler = Handler::default();

    // register your commands here!
    handler.commands.register("ping", PingCommand);
    handler.commands.register("lobotomy", LobotomyCommand);

    let mut client = Client::builder(super_duper_extremely_secret_do_not_share_this_ever_token.trim(), intents)
        .event_handler(handler)
        .await?;
    Ok(client.start().await?)
}