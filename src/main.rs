mod commands;
mod config;
mod shashino_api;
mod orbs;

use std::{env, fs};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::Arc;
use std::time::Duration;
use serenity::all::*;
use tokio::runtime::Handle;
use tokio::sync::{Notify, RwLock};
use crate::commands::*;
use crate::commands::help::HalpCommand;
use crate::commands::kys::KysCommand;
use crate::commands::lobotomy::LobotomyCommand;
use crate::commands::orbs::OrbsCommand;
use crate::commands::ping::PingCommand;
use crate::commands::saveme::SaveMeCommand;
use crate::config::{ConfigManager, GuildConfig, MemberId};
use crate::orbs::CurrencyProvider;

/// stores stuff to save shit
#[derive(Default)]
pub struct SaveShit {
    pub data_folder: PathBuf,

    /// notifier to request a save
    pub save: Notify,
    /// notifier to request a full reload
    pub load: Notify,

    /// notifier for when a save has been finished
    pub saved: Notify,
}

#[derive(Default)]
pub struct Bot {
    pub commands: Commands,

    pub config: ConfigManager,
    pub save_shit: Arc<SaveShit>,
}

impl Bot {
    pub async fn save(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        tokio::fs::create_dir_all(&path).await?;
        self.config.save(path.as_ref().join("configs")).await?;
        Ok(())
    }

    pub async fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        Ok(Self {
            commands: Default::default(),

            config: ConfigManager::load(path.as_ref().join("configs")).await?,
            save_shit: Arc::new(SaveShit { data_folder: path.as_ref().to_path_buf(), ..Default::default() }),
        })
    }
}

pub struct BotWrapper(RwLock<Bot>);

impl BotWrapper {
    pub async fn save_worker(self: Arc<Self>) {
        let ss = self.0.read().await.save_shit.clone();

        loop {
            if let Err(e) = self.0.read().await.save(&ss.data_folder).await {
                eprintln!("save error: {}", e);
            }

            ss.saved.notify_waiters();
            tokio::select! { // await autosave interval and notifier at same time, saving when either finish
                _ = tokio::time::sleep(Duration::from_secs(60)) => {
                }
                _ = ss.save.notified() => {
                    println!("save requested...");
                }
                _ = ss.load.notified() => {
                    println!("load requested...");
                    match Bot::load(ss.data_folder.clone()).await {
                        Ok(b) => *self.0.write().await = b,
                        Err(e) => eprintln!("load error: {}", e),
                    }
                }
                _ = tokio::signal::ctrl_c() => {
                    println!("saving before shutting down!");
                    if let Err(e) = self.0.read().await.save(&ss.data_folder).await {
                        eprintln!("save error: {}", e);
                    }
                    exit(0)
                }
            }
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for BotWrapper {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot { return; }
        let bot = self.0.read().await;
        let guild = match msg.guild_id {
            Some(g) => bot.config.get_guild_config(&g).await,
            None => Arc::new(RwLock::new(bot.config.bot_config.read().await.default_guild_config.clone())),
        };

        let Some(content) = msg.content.strip_prefix(&guild.read().await.prefix) else { return }; // try to remove the prefix (if it begins with the prefix), otherwise return
        let content = content.trim_end().to_string(); // trim leading whitespaces, and then clone it to a String so we can borrow the Message later

        let (name, args) = content.split_once(' ') // split the first occurrence of space
            .unwrap_or_else(|| (&*content, "")); // if there are no spaces found, we just use the original message content

        let user = bot.config.get_user_config(&msg.author.id).await;
        let member = match msg.guild_id {
            Some(g) => bot.config.get_member_config(&MemberId(g, msg.author.id)).await,
            None => Arc::new(RwLock::new(guild.read().await.default_member_config.clone())),
        };

        let context = CommandContext {
            name, args,
            ctx: &ctx, msg: &msg,
            bot: &bot,

            bot_config: bot.config.bot_config.clone(),
            user_config: user,
            guild_config: guild,
            member_config: member,
        };

        let Err(error) = bot.commands.execute(context).await else { return };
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
        env::var("BOT_TOKEN").unwrap_or_else(|_| fs::read_to_string("./.token").expect("No token found"));
    let data_folder: PathBuf = env::var("BOT_INSTANCE_FOLDER").map(|f| f.into()).unwrap_or_else(|_| "./data".into());

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut bot = Bot::load(data_folder).await.unwrap();

    // register your commands here!
    let commands = &mut bot.commands;
    commands.register("ping", PingCommand);
    commands.register("lobotomy", LobotomyCommand);
    commands.register("kys", KysCommand);
    commands.register("help", HalpCommand);
    commands.register("saveme", SaveMeCommand);
    commands.register("orbs", {
        let mut currency_providers: HashMap<String, (Arc<dyn CurrencyProvider>, (u32, u32))> = HashMap::new();
        if let Some(shashino) = bot.config.bot_config.read().await.shashino.clone() {
            currency_providers.insert("shashinos".into(), (shashino.clone(), (10, 1)));
            currency_providers.insert("chips".into(), (shashino, (10, 1)));
        }
        OrbsCommand { currency_providers }
    });

    let handler = Arc::new(BotWrapper(RwLock::new(bot))); // wrap it in an rwlock for the ^load command
    tokio::spawn(handler.clone().save_worker());

    let mut client = Client::builder(super_duper_extremely_secret_do_not_share_this_ever_token.trim(), intents)
        .event_handler_arc(handler)
        .await?;
    Ok(client.start().await?)
}