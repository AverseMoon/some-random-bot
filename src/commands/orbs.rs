use crate::commands::*;
use crate::orbs::{CurrencyProvider, TransactionResult};

pub struct OrbsCommand {
    pub currency_providers: HashMap<String, (Arc<dyn CurrencyProvider>, (u32, u32))>,
}

#[async_trait]
impl Command for OrbsCommand {
    async fn execute(&self, ctx: CommandContext<'_>) -> CommandResult<()> {
        let mut parts = ctx.args.splitn(4, " ");

        match parts.next() {
            Some("import") => match parts.next() {
                Some(provider) => {
                    let Some((p, (n, d))) = self.currency_providers.get(provider) else { return CommandError::ns("that currency does not exist") };
                    match parts.next() {
                        Some(amount) => {
                            let Some(mut amount) = p.parse_amount(ctx.msg.author.id, amount).await else { return CommandError::ns("whatever the hell that amount you entered is i cant read it") };
                            let rem = amount % *n as u64;
                            amount -= rem;
                            if amount == 0 {
                                ctx.reply(&*format!("cannot transfer 0 currency (P.S. the conversion ratio for `{provider}` is {n}:{d} and i round ***down***)")).await?;
                                return Ok(())
                            }
                            match p.withdraw(ctx.msg.author.id, amount).await {
                                TransactionResult::Success => {
                                    let mut c = ctx.user_config.write().await;
                                    c.orbs = c.orbs.saturating_add((amount / *n as u64) * *d as u64);
                                    ctx.reply(&*format!("successfully imported {amount} {provider} at the conversion ratio {n}:{d}!")).await?;
                                },
                                TransactionResult::DidNotComplete => {
                                    return CommandError::ns("insufficient funds in the external currency provider to complete the transaction (probably, though this could be another error)");
                                },
                                TransactionResult::Error(e) => {
                                    let id = rand::random::<u32>(); // with a u32 the chances of a collision are low enough it shouldnt typically occur, and probably wouldnt be a big pain if it happened
                                    eprintln!("transaction error {:8X}: {}", id, e);
                                    return CommandError::ns(format!("error while processing transaction, search the logs for this id for more details: {:8X}", id));
                                },
                            }

                            Ok(())
                        }
                        None => CommandError::n(anyhow!("must provide a currency amount")),
                    }
                },
                None => CommandError::n(anyhow!("must provide a currency name")),
            },

            // TODO: export command
            // TODO: transfer command

            Some("") | None => {
                ctx.reply(&*format!("you have {} orbs!", ctx.user_config.read().await.orbs)).await?;
                Ok(())
            },
            Some(..) => CommandError::ns("invalid subcommand, valid ones are: import/export/transfer"),
        }
    }

    fn short_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("tools for working with orbs"))
    }

    fn long_help_text(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed("tools for working with orbs\nusages:\n- `orbs`: gets your orb count\n- `orbs <import/export> <currency> <amount>`: transfer orbs between other bot currencies\n- `orbs transfer <user> <amount>`: transfer orbs to somebody else"))
    }
}