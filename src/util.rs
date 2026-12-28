use serde::Deserialize;
use serenity::all::{ChannelId, Context, GuildId, User, UserId};

#[derive(Clone, Copy, Default)]
pub struct Selector {
    pub user: Option<UserId>,
    pub channel: Option<ChannelId>,
    pub guild: Option<GuildId>,
}

impl Selector {
    pub fn user(mut self, user: Option<UserId>) -> Self {
        self.user = user;
        self
    }

    pub fn channel(mut self, channel: Option<ChannelId>) -> Self {
        self.channel = channel;
        self
    }

    pub fn guild(mut self, guild: Option<GuildId>) -> Self {
        self.guild = guild;
        self
    }

    pub async fn select_user(&self, ctx: &Context, query: impl AsRef<str>) -> Option<User> {
        let query = query.as_ref().trim();
        let query_digits = query.strip_prefix("<@").unwrap_or(query);
        let query_digits = query_digits.strip_suffix('>').unwrap_or(query_digits);

        if query_digits.chars().all(|c| c.is_ascii_digit()) {
            Some(ctx.http.get_user(query_digits.parse().ok()?).await.ok()?)
        } else if let Some(guild) = self.guild {
            let members = ctx.http.get_guild_members(guild, None, None).await.ok()?; // TODO: improve this to get around the cap of 1000 members
            let count = members.len();
            match query {
                "random" => Some(members.into_iter().nth(rand::random_range(0..count))?.user),
                x => Some(members.into_iter().filter(|m| m.nick.as_ref().map(|n| n.contains(x)).unwrap_or(false) || m.user.display_name().contains(x) || m.user.name.contains(x)).nth(0)?.user),
            }
        } else {
            None
        }
    }
}