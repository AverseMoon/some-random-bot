use std::mem;
use std::ops::{Index, IndexMut};
use anyhow::anyhow;
use serenity::all::{Context, Emoji};

macro_rules! emotes {
    ($vis:vis $name:ident [$($e:ident),*$(,)?]) => {
        #[allow(non_camel_case_types)]
        #[repr(usize)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        $vis enum $name {
            $($e,)*
            __LAST,
        }

        impl Emote {
            pub fn by_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($e) => Some(Self::$e),)*
                    _ => None,
                }
            }

            pub fn from_usize(x: usize) -> Option<Self> {
                if x < Self::__LAST as usize {
                    Some(unsafe { mem::transmute(x) })
                } else {
                    None
                }
            }
        }
    };
}

emotes!(pub Emote [
    neuroNOTED,
]);

#[derive(Clone, Debug, Default)]
pub struct Emotes([Option<Emoji>; Emote::__LAST as usize]);
impl Emotes {
    pub async fn load(&mut self, ctx: &Context) -> anyhow::Result<()> {
        for emoji in ctx.get_application_emojis().await? {
            if let Some(emote) = Emote::by_name(&emoji.name) {
                self[emote] = Some(emoji);
            }
        }

        let mut err: Option<String> = None;
        for (emote, emoji) in self.0.iter().enumerate() {
            let emote: Emote = unsafe { mem::transmute(emote) };
            if emoji.is_none() {
                err = Some(format!("{} {emote:?}", err.as_ref().map(|s| s.as_str()).unwrap_or("missing emotes:")));
            }
        }

        if let Some(err) = err {
            Err(anyhow!(err))?
        } else {
            Ok(())
        }
    }
}

impl Index<Emote> for Emotes {
    type Output = Option<Emoji>;

    fn index(&self, index: Emote) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl IndexMut<Emote> for Emotes {
    fn index_mut(&mut self, index: Emote) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}