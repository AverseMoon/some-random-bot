use std::sync::Arc;
use anyhow::anyhow;
use async_trait::async_trait;
use groqai::{ChatMessage, GroqError, MessageContent, Role};
use serenity::all::{Context, Message, MessageId, UserId};
use tokio::sync::{RwLock, RwLockReadGuard};
use crate::{Bot, Emote, MessageWatcher};
use crate::commands::CommandError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseParty {
    Plaintiff, Defendant, ThirdParty(UserId),
}

impl CaseParty {
    pub fn as_readable(&self) -> String {
        match self {
            CaseParty::Plaintiff => "plaintiff".to_string(),
            CaseParty::Defendant => "defendant".to_string(),
            CaseParty::ThirdParty(tp) => format!("{tp} (third party)"),
        }
    }
}

#[derive(Debug)]
pub struct CourtCase {
    pub plaintiff: UserId,
    pub defendant: UserId,

    pub reason: String,
    pub messages: RwLock<Vec<(CaseParty, String)>>,
}

#[async_trait]
impl MessageWatcher for CourtCase {
    async fn replied_to(self: Arc<Self>, bot: &Bot, ctx: &Context, message: &Message, reply: &Message) {
        let mut g = bot.watched_messages.write().await;
        if reply.content.trim().eq_ignore_ascii_case("verdict") && (reply.author.id == self.plaintiff || reply.author.id == self.defendant) {
            g.remove(&message.id);
            let typing = reply.channel_id.start_typing(&ctx.http);
            let guilty_one = if rand::random::<bool>() { "defendant" } else { "plaintiff" };

            let groq = bot.config.bot_config.read().await.groq.clone();
            if let Some(groq) = groq {
                let guild = ctx.http.get_guild(reply.guild_id.expect("something is REALLY wrong (no guild id?)")).await.expect("something is REALLY wrong (could not find guild)");
                let mut msgs = vec![
                    ChatMessage::new_text(Role::System, "You are an unfathomably biased, unprofessional, and unqualified discord judge that swears a lot. Your job is to justify why a specific party won a fake court case, and determine the punishment for the loser. You are allowed to make laws and such up to your heart's content with the provided information. You may mention people with <@id>, and use any discord markdown. Additionally, keep down on the emojis, and don't use professional english or terms."),
                    ChatMessage::new_text(Role::System, format!("server name: '{}'{}\nplaintiff: {}, defendant: {}, the {guilty_one} has been determined guilty\ncase reason: {}", guild.name, guild.description.map_or_else(|| "".to_string(), |d| format!(", server description: '{d}'")), self.plaintiff, self.defendant, self.reason)),
                ];

                for (party, msg) in self.messages.read().await.iter() {
                    msgs.push(ChatMessage::new_text(Role::User, format!("sent by: {}\n{msg}", party.as_readable())));
                }

                match groq.1.chat(&groq.0.model).messages(msgs).send().await {
                    Ok(response) => {
                        if let Some(choice) = response.choices.first() && let MessageContent::Text(message) = &choice.message.content {
                            let _ = reply.reply(&ctx, message).await;
                        } else {
                            eprintln!("groqai didnt output what was expected?");
                            let _ = reply.reply(&ctx, format!("the ai model is not cooperating so {guilty_one} is guilty")).await;
                        }
                    },
                    Err(GroqError::RateLimited) => {
                        eprintln!("out of tokens");
                        let _ = reply.reply(&ctx, format!("im outta tokens sorry, so {guilty_one} is guilty then")).await;
                    },
                    Err(err) => {
                        eprintln!("{}", err);
                        let _ = reply.reply(&ctx, format!("there was an error, anyways i guess {guilty_one} is guilty")).await;
                    },
                }
            } else {
                let _ = reply.reply(&ctx, format!("tell my stupid ass owner to set up the groq api or whatever, anyways i guess {guilty_one} is guilty")).await;
            }

            typing.stop();
            return;
        }
        let mut lock = self.messages.write().await;
        if let Some(w) = g.remove(&message.id) {
            g.insert(reply.id, w);
        }
        let msg = (match reply.author.id {
            x if x == self.plaintiff => CaseParty::Plaintiff,
            x if x == self.defendant => CaseParty::Defendant,
            x => CaseParty::ThirdParty(x)
        }, reply.content.clone());
        lock.push(msg);
        if let Some(e) = &bot.emotes[Emote::neuroNOTED] { let _ = reply.react(&ctx, e.clone()).await; }
    }
}