use crate::{Bot, MessageWatcher};
use async_trait::async_trait;
use groqai::{ChatMessage, GroqError, MessageContent, Role};
use serenity::all::{Context, LightMethod, Message, Request, Route, UserId};
use std::sync::Arc;
use serde_json::json;
use tokio::sync::RwLock;
use crate::emotes::Emote;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseParty {
    Plaintiff,
    Defendant, ThirdParty(UserId),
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
        if reply.author.bot && reply.author.id != 1520135212023939164 { return }

        let mut g = bot.watched_messages.write().await;
        if reply.content.trim().eq_ignore_ascii_case("verdict") && (reply.author.id == self.plaintiff || reply.author.id == self.defendant) {
            if g.remove(&message.id).is_none() { return }
            let typing = reply.channel_id.start_typing(&ctx.http);
            let guilty_one = if rand::random::<bool>() { "defendant" } else { "plaintiff" };

            let groq = bot.config.bot_config.read().await.groq.clone();
            if let Some(groq) = groq {
                let guild = ctx.http.get_guild(reply.guild_id.expect("something is REALLY wrong (no guild id?)")).await.expect("something is REALLY wrong (could not find guild)");
                let plaintiff = match ctx.http.get_member(guild.id, self.plaintiff).await {
                    Ok(member) => member.nick.or(member.user.global_name).unwrap_or(member.user.name),
                    Err(e) => { eprintln!("{}", e); "?".into() }
                };
                let defendant = match ctx.http.get_member(guild.id, self.defendant).await {
                    Ok(member) => member.nick.or(member.user.global_name).unwrap_or(member.user.name),
                    Err(e) => { eprintln!("{}", e); "?".into() }
                };
                let mut msgs = vec![
                    ChatMessage::new_text(Role::System, include_str!("courtsysprompt.txt")),
                    ChatMessage::new_text(Role::System, format!("server name: '{}'{}{}\nplaintiff: {} ({}), defendant: {} ({}), channel: {} ({}), the {guilty_one} has been determined guilty\ncase reason: {}",
                                                                guild.name, guild.description.map_or_else(|| "".to_string(), |d| format!(", server description: '{d}'")),
                                                                bot.config.get_guild_config(&guild.id).await.read().await.extra_court_information.as_ref().map_or_else(|| "".to_string(), |i| format!(", extra info: '{i}'")),
                                                                self.plaintiff, plaintiff, self.defendant, defendant, reply.channel_id,
                                                                reply.channel(&ctx.http).await.ok().and_then(|c| c.guild()).map(|c| c.name).unwrap_or_else(|| "?".into()), self.reason)),
                ];

                for (party, msg) in self.messages.read().await.iter() {
                    msgs.push(ChatMessage::new_text(Role::User, format!("sent by: {}\n{msg}", party.as_readable())));
                }

                match groq.1.chat(&groq.0.model).temperature(rand::random_range(0.0..1.6)).messages(msgs).send().await {
                    Ok(response) => {
                        if let Some(choice) = response.choices.first() && let MessageContent::Text(message) = &choice.message.content {
                            // reply.reply(&ctx, message.chars().take(2000).collect::<String>()).await.unwrap();
                            let _ = ctx.http.request(Request::new(Route::ChannelMessages { channel_id: reply.channel_id }, LightMethod::Post).body(Some(serde_json::to_vec(&json!({
                                "flags": 32768,
                                "message_reference": {
                                    "message_id": reply.id.to_string(),
                                    "channel_id": reply.channel_id.to_string(),
                                    "fail_if_not_exists": false
                                },
                                "components": [
                                    {
                                        "type": 10,
                                        "content": format!("<@{}> <@{}>", self.plaintiff, self.defendant),
                                    },
                                    {
                                        "type": 24, // collapsible
                                        "items": [
                                            {
                                                "label": "the judge has spoken...",
                                                "components": [
                                                    {
                                                        "type": 10, // text display
                                                        "content": message.chars().take(4000).collect::<String>(),
                                                    }
                                                ],
                                            },
                                        ],
                                    },
                                ],
                            })).unwrap()))).await;
                        } else {
                            eprintln!("groqai didnt output what was expected?");
                            let _ = reply.reply(&ctx, format!("the ai model is not cooperating so {guilty_one} is guilty")).await;
                        }
                    },
                    Err(GroqError::RateLimited) => {
                        eprintln!("out of tokens");
                        let _ = reply.reply(&ctx, format!("im outta tokens sorry, so {guilty_one} is guilty i suppose")).await;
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