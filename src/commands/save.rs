use std::sync::atomic::Ordering;
use anyhow::anyhow;
use async_trait::async_trait;
use serenity::all::{EditMessage, GuildId, UserId};
use crate::commands::{Command, CommandContext, CommandError, CommandResult};
use crate::config::{MemberId, UserPerms};

pub struct SaveCommand;

#[async_trait]
impl Command for SaveCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        if ctx.user_config.read().await.perms < UserPerms::Admin { return CommandError::ns("u arent qualified") };

        if let Some(id) = ctx.args.strip_prefix("user") {
            let id = match id.trim() {
                "" => ctx.msg.author.id,
                x => x.parse::<UserId>().map_err(|e| CommandError::Notify(e.into()))?,
            };
            drop(ctx.bot.config.get_user_config(&id).await);
            ctx.reply(&format!("config added in memory if it did not exist, you can find it at configs/users/{id}.json after the next save!")).await?;
            return Ok(());
        }
        if let Some(id) = ctx.args.strip_prefix("guild") {
            let id = match id.trim() {
                "" => ctx.msg.guild_id.ok_or_else(|| CommandError::Notify(anyhow!("provide a guild id or send this in a guild you goober")))?,
                x => x.parse::<GuildId>().map_err(|e| CommandError::Notify(e.into()))?,
            };
            drop(ctx.bot.config.get_guild_config(&id).await);
            ctx.reply(&format!("config added in memory if it did not exist, you can find it at configs/guilds/{id}.json after the next save!")).await?;
            return Ok(());
        }
        if let Some(id) = ctx.args.strip_prefix("member") {
            let id = match id.trim() {
                "" => MemberId(ctx.msg.guild_id.ok_or_else(|| CommandError::Notify(anyhow!("provide a member id or send this in a guild you goober")))?, ctx.msg.author.id),
                x if let Some((g, u)) = x.split_once(':') => MemberId(
                    g.trim().parse::<GuildId>().map_err(|e| CommandError::Notify(e.into()))?,
                    u.trim().parse::<UserId>().map_err(|e| CommandError::Notify(e.into()))?,
                ),
                _ => return CommandError::ns("invalid member id format (use `guildId:userId`)"),
            };
            drop(ctx.bot.config.get_member_config(&id).await);
            ctx.reply(&format!("config added in memory if it did not exist, you can find it at configs/members/{}.{}.json after the next save!", id.0, id.1)).await?;
            return Ok(());
        }


        match ctx.args {
            "p" | "pause" | "pause_autosave" => { ctx.bot.save_shit.pause_autosave.store(true, Ordering::Relaxed); ctx.reply("autosaving paused").await?; },
            "u" | "unpause" | "unpause_autosave" => { ctx.bot.save_shit.pause_autosave.store(false, Ordering::Relaxed); ctx.reply("autosaving unpaused").await?; },

            "l" | "load" => {
                let mut m = ctx.reply("loading...").await?;
                let http = ctx.ctx.http.clone();
                let ss = ctx.bot.save_shit.clone();
                tokio::spawn(async move {
                    let n = ss.loaded.notified();
                    ss.load.notify_one();
                    n.await;
                    m.edit(&http, EditMessage::new().content("load finished (check logs for any errors)")).await.unwrap();
                });
            },
            "" | "s" | "save" => {
                let mut m = ctx.reply("saving...").await?;
                let http = ctx.ctx.http.clone();
                let ss = ctx.bot.save_shit.clone();
                tokio::spawn(async move {
                    let n = ss.saved.notified();
                    ss.save.notify_one();
                    n.await;
                    m.edit(&http, EditMessage::new().content("save finished (check logs for any errors)")).await.unwrap();
                });
            },

            _ => return CommandError::ns("unknown subcommand"),
        }

        Ok(())
    }
}