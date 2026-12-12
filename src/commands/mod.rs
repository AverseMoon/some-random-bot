pub mod ping;
pub mod lobotomy;

use std::collections::HashMap;
use serenity::all::*;
use anyhow::{anyhow, Result};
use thiserror::Error;

#[async_trait::async_trait]
pub trait Command: Send + Sync {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()>;
}

#[derive(Debug, Error)]
pub enum CommandError {
    /// notify the user of this error
    #[error(transparent)]
    Notify(anyhow::Error),
    /// log the error and do not tell the user
    #[error(transparent)]
    Log(#[from] anyhow::Error),
}

impl CommandError {
    pub fn notify<T: Into<anyhow::Error>>(err: T) -> Self {
        CommandError::Notify(err.into())
    }

    pub fn log<T: Into<anyhow::Error>>(err: T) -> Self {
        CommandError::Log(err.into())
    }
}

pub type CommandResult<T> = Result<T, CommandError>;

#[derive(Default)]
pub struct Commands {
    pub commands_by_name: HashMap<String, Box<dyn Command>>,
}

impl Commands {
    pub async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        self.commands_by_name.get(ctx.name).ok_or_else(|| anyhow!("command not found: {}", ctx.name))?.execute(ctx).await
    }
    
    pub fn register(&mut self, name: impl Into<String>, command: impl Command + 'static) {
        self.commands_by_name.insert(name.into(), Box::new(command));
    }
}

pub struct CommandContext<'a> {
    pub name: &'a str,
    pub args: &'a str,
    pub ctx: &'a Context,
    pub msg: &'a Message,
}

impl<'a> CommandContext<'a> {
    pub async fn reply(&self, content: &str) -> Result<Message> {
        Ok(self.msg.reply(&self.ctx.http, content).await?)
    }
}