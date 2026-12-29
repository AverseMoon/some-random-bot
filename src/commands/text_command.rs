use std::borrow::Cow;
use std::collections::HashMap;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use crate::commands::{Command, CommandContext, CommandResult};

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TextCommand {
    pub text: Cow<'static, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_help: Option<Cow<'static, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_help: Option<Cow<'static, str>>,
}

impl TextCommand {
    pub fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Self {
            text: text.into(),
            short_help: None,
            long_help: None,
        }
    }

    pub fn short_help(mut self, text: impl Into<Cow<'static, str>>) -> Self {
        self.short_help = Some(text.into());
        self
    }

    pub fn long_help(mut self, text: impl Into<Cow<'static, str>>) -> Self {
        self.long_help = Some(text.into());
        self
    }
}

#[async_trait]
impl Command for TextCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        ctx.reply(&self.text).await?;
        Ok(())
    }

    fn short_help_text(&self) -> Option<Cow<'_, str>> {
        self.short_help.clone()
    }

    fn long_help_text(&self) -> Option<Cow<'_, str>> {
        self.long_help.clone()
    }
}