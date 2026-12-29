use std::collections::HashMap;
use anyhow::anyhow;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use serenity::all::{GuildId, UserId};
use std::mem::DropGuard;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use groqai::{GroqClient, GroqClientBuilder};
use serde_with::{serde_as, DurationSeconds, TryFromIntoRef};
use tokio::sync::RwLock;
use crate::commands::text_command::TextCommand;
use crate::shashino_api::{Shashino, ShashinoConfig};

#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroqConfig {
    pub api_key: String,
    #[serde_as(as = "DurationSeconds<u64>")]
    pub timeout: Duration,
    pub model: String,
}

impl TryFrom<GroqConfig> for Arc<(GroqConfig, GroqClient)> {
    type Error = anyhow::Error;

    fn try_from(value: GroqConfig) -> Result<Self, Self::Error> {
        Ok(Arc::new((value.clone(), GroqClientBuilder::new(value.api_key)?.timeout(value.timeout).build()?)))
    }
}

impl TryFrom<&Arc<(GroqConfig, GroqClient)>> for GroqConfig {
    type Error = !;

    fn try_from(value: &Arc<(GroqConfig, GroqClient)>) -> Result<Self, Self::Error> {
        Ok(value.0.clone())
    }
}

fn default_autosave_interval() -> Duration { Duration::from_secs(60) }
fn default_text_commands() -> HashMap<String, TextCommand> {
    HashMap::from([
        ("ping".into(), TextCommand::new("pong")),
        ("lobotomy".into(), TextCommand::new("So thats what they did to me").long_help("ask iski")),
        ("bees".into(), TextCommand::new("i would send the bee movie script but i dont wanna")),
    ])
}

#[serde_as]
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BotConfig {
    pub super_duper_secret_token_do_not_share_this: String,

    #[serde_as(as = "DurationSeconds<u64>")]
    #[serde(default = "default_autosave_interval")]
    pub autosave_interval: Duration,

    pub default_user_config: UserConfig,
    pub default_guild_config: GuildConfig,

    #[serde_as(as = "Option<TryFromIntoRef<ShashinoConfig>>")]
    pub shashino: Option<Arc<Shashino>>,
    #[serde_as(as = "Option<TryFromIntoRef<GroqConfig>>")]
    pub groq: Option<Arc<(GroqConfig, GroqClient)>>,

    #[serde(default = "default_text_commands")]
    pub text_commands: HashMap<String, TextCommand>,
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            super_duper_secret_token_do_not_share_this: Default::default(),
            autosave_interval: default_autosave_interval(),
            default_user_config: Default::default(),
            default_guild_config: Default::default(),
            shashino: None, groq: None,
            text_commands: default_text_commands(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UserPerms {
    Peasant,
    BarelyAuthorized,
    SemiImportantPerson,
    Admin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserConfig {
    pub perms: UserPerms,
    pub orbs: u64,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self { orbs: 100, perms: UserPerms::Peasant }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildConfig {
    pub prefix: String,
    pub default_member_config: MemberConfig,
    pub extra_court_information: Option<String>
}

impl Default for GuildConfig {
    fn default() -> Self {
        Self { prefix: "^".to_owned(), default_member_config: Default::default(), extra_court_information: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MemberConfig {

}

impl Default for MemberConfig {
    fn default() -> Self {
        Self { }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemberId(pub GuildId, pub UserId);

#[derive(Default)]
pub struct ConfigManager {
    pub bot_config: Arc<RwLock<BotConfig>>,
    pub user_configs: DashMap<UserId, Arc<RwLock<UserConfig>>>,
    pub guild_configs: DashMap<GuildId, Arc<RwLock<GuildConfig>>>,
    pub member_configs: DashMap<MemberId, Arc<RwLock<MemberConfig>>>,
}

impl ConfigManager {
    pub async fn save(&self, path: PathBuf) -> anyhow::Result<()> {
        tokio::fs::create_dir_all(&path).await?;
        tokio::fs::write(path.join("bot.json"), serde_json::to_string_pretty(&*self.bot_config.read().await)?).await?;

        let users = path.join("users");
        tokio::fs::create_dir_all(&users).await?;
        for r in self.user_configs.iter() {
            tokio::fs::write(users.join(format!("{}.json", r.key())), serde_json::to_string_pretty(&*r.value().read().await)?).await?;
        }

        let guilds = path.join("guilds");
        tokio::fs::create_dir_all(&guilds).await?;
        for r in self.guild_configs.iter() {
            tokio::fs::write(guilds.join(format!("{}.json", r.key())), serde_json::to_string_pretty(&*r.value().read().await)?).await?;
        }

        let members = path.join("members");
        tokio::fs::create_dir_all(&members).await?;
        for r in self.member_configs.iter() {
            let k = r.key();
            tokio::fs::write(members.join(format!("{}.{}.json", k.0, k.1)), serde_json::to_string_pretty(&*r.value().read().await)?).await?;
        }

        Ok(())
    }

    pub async fn load(path: PathBuf) -> anyhow::Result<Self> {
        let errors = Vec::<anyhow::Error>::new();
        let result = Self {
            bot_config: {
                let path = path.join("bot.json");
                if tokio::fs::try_exists(&path).await? {
                    Arc::new(RwLock::new(serde_json::from_str(&*tokio::fs::read_to_string(&path).await?)?))
                } else {
                    Default::default()
                }
            },
            user_configs: {
                let path = path.join("users");
                if tokio::fs::try_exists(&path).await? {
                    let out = DashMap::new();
                    let mut rd = tokio::fs::read_dir(path).await?;
                    while let Some(e) = rd.next_entry().await? {
                        if let Err(er) = (async || {
                            let fname = e.file_name();
                            let fname = fname.to_string_lossy();
                            out.insert(
                                fname.strip_suffix(".json").unwrap_or(&fname).parse()?,
                                Arc::new(RwLock::new(serde_json::from_str(&*tokio::fs::read_to_string(e.path()).await?)?)),
                            );

                            Ok::<(), anyhow::Error>(())
                        })().await {
                            return Err(anyhow!("{} (in {})", er, e.path().display()))
                        }
                    }

                    out
                } else {
                    Default::default()
                }
            },
            guild_configs: {
                let path = path.join("guilds");
                if tokio::fs::try_exists(&path).await? {
                    let out = DashMap::new();
                    let mut rd = tokio::fs::read_dir(path).await?;
                    while let Some(e) = rd.next_entry().await? {
                        if let Err(er) = (async || {
                            let fname = e.file_name();
                            let fname = fname.to_string_lossy();
                            out.insert(
                                fname.strip_suffix(".json").unwrap_or(&fname).parse()?,
                                Arc::new(RwLock::new(serde_json::from_str(&*tokio::fs::read_to_string(e.path()).await?)?)),
                            );

                            Ok::<(), anyhow::Error>(())
                        })().await {
                            return Err(anyhow!("{} (in {})", er, e.path().display()))
                        }
                    }

                    out
                } else {
                    Default::default()
                }
            },
            member_configs: {
                let path = path.join("members");
                if tokio::fs::try_exists(&path).await? {
                    let out = DashMap::new();
                    let mut rd = tokio::fs::read_dir(path).await?;
                    while let Some(e) = rd.next_entry().await? {
                        if let Err(er) = (async || {
                            let fname = e.file_name();
                            let fname = fname.to_string_lossy();
                            let stripped = fname.strip_suffix(".json").unwrap_or(&fname);
                            let split = stripped.split_once('.').ok_or_else(|| anyhow!("invalid member filename format"))?;
                            out.insert(
                                MemberId(split.0.parse()?, split.1.parse()?),
                                Arc::new(RwLock::new(serde_json::from_str(&*tokio::fs::read_to_string(e.path()).await?)?)),
                            );

                            Ok::<(), anyhow::Error>(())
                        })().await {
                            return Err(anyhow!("{} (in {})", er, e.path().display()))
                        }
                    }

                    out
                } else {
                    Default::default()
                }
            },
        };

        if errors.is_empty() {
            Ok(result)
        } else {
            Err(anyhow!("there were errors while loading: {}", errors.into_iter().map(|e| format!("{}", e)).collect::<Vec<_>>().join(";")))
        }
    }


    pub async fn get_user_config(&self, id: &UserId) -> Arc<RwLock<UserConfig>> {
        match self.user_configs.get(id) {
            Some(config) => Some(config),
            None => {
                self.user_configs.insert(*id, Arc::new(RwLock::new(self.bot_config.read().await.default_user_config.clone()))); 
                self.user_configs.get(id)
            },
        }.unwrap().clone()
    }
    pub async fn get_guild_config(&self, id: &GuildId) -> Arc<RwLock<GuildConfig>> {
        match self.guild_configs.get(id) {
            Some(config) => Some(config),
            None => {
                self.guild_configs.insert(*id, Arc::new(RwLock::new(self.bot_config.read().await.default_guild_config.clone())));
                self.guild_configs.get(id)
            },
        }.unwrap().clone()
    }
    pub async fn get_member_config(&self, id: &MemberId) -> Arc<RwLock<MemberConfig>> {
        match self.member_configs.get(id) {
            Some(config) => Some(config),
            None => {
                self.member_configs.insert(*id, Arc::new(RwLock::new(self.get_guild_config(&id.0).await.read().await.default_member_config.clone())));
                self.member_configs.get(id)
            },
        }.unwrap().clone()
    }
}