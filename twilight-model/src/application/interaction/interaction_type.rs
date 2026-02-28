use serde::{Deserialize, Serialize};

/// Type of interaction.
///
/// See [Discord Docs/Interaction Object].
///
/// [Discord Docs/Interaction Object]: https://discord.com/developers/docs/interactions/receiving-and-responding#interaction-object-interaction-type
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(from = "u8", into = "u8")]
pub enum InteractionType {
    /// Interaction involves a ping (webhook-based interactions).
    ///
    /// See [Discord Docs/Receiving an Interaction].
    ///
    /// [Discord Docs/Receiving an Interaction]: https://discord.com/developers/docs/interactions/receiving-and-responding#receiving-an-interaction
    Ping,
    /// Interaction involves an application command.
    ApplicationCommand,
    /// Interaction involves a message [`Component`].
    ///
    /// [`Component`]: crate::channel::message::Component
    MessageComponent,
    /// Interaction involves an autocomplete request.
    ApplicationCommandAutocomplete,
    /// Interaction involves a modal submit.
    ModalSubmit,
    /// Variant value is unknown to the library.
    Unknown(u8),
}

impl From<u8> for InteractionType {
    fn from(value: u8) -> Self {
        match value {
            1 => InteractionType::Ping,
            2 => InteractionType::ApplicationCommand,
            3 => InteractionType::MessageComponent,
            4 => InteractionType::ApplicationCommandAutocomplete,
            5 => InteractionType::ModalSubmit,
            unknown => InteractionType::Unknown(unknown),
        }
    }
}

impl From<InteractionType> for u8 {
    fn from(value: InteractionType) -> Self {
        match value {
            InteractionType::Ping => 1,
            InteractionType::ApplicationCommand => 2,
            InteractionType::MessageComponent => 3,
            InteractionType::ApplicationCommandAutocomplete => 4,
            InteractionType::ModalSubmit => 5,
            InteractionType::Unknown(unknown) => unknown,
        }
    }
}

impl InteractionType {
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Ping => "Ping",
            Self::ApplicationCommand => "ApplicationCommand",
            Self::MessageComponent => "MessageComponent",
            Self::ApplicationCommandAutocomplete => "ApplicationCommandAutocomplete",
            Self::ModalSubmit => "ModalSubmit",
            Self::Unknown(_) => "Unknown",
        }
    }
}

// Note: TryFrom<u8> is not manually implemented because From<u8> provides a
// blanket TryFrom<u8> impl via the standard library. Use From<u8> instead,
// which maps unknown values to InteractionType::Unknown(u8).

#[cfg(test)]
mod tests {
    use super::InteractionType;
    use serde::{Deserialize, Serialize};
    use static_assertions::assert_impl_all;
    use std::{fmt::Debug, hash::Hash};

    assert_impl_all!(
        InteractionType: Clone,
        Copy,
        Debug,
        Deserialize<'static>,
        Eq,
        Hash,
        PartialEq,
        Serialize,
        Send,
        Sync
    );

    #[test]
    fn values() {
        assert_eq!(1u8, u8::from(InteractionType::Ping));
        assert_eq!(2u8, u8::from(InteractionType::ApplicationCommand));
        assert_eq!(3u8, u8::from(InteractionType::MessageComponent));
        assert_eq!(4u8, u8::from(InteractionType::ApplicationCommandAutocomplete));
        assert_eq!(5u8, u8::from(InteractionType::ModalSubmit));
    }

    #[test]
    fn kind() {
        assert_eq!("Ping", InteractionType::Ping.kind());
        assert_eq!(
            "ApplicationCommand",
            InteractionType::ApplicationCommand.kind()
        );
        assert_eq!("MessageComponent", InteractionType::MessageComponent.kind());
        assert_eq!(
            "ApplicationCommandAutocomplete",
            InteractionType::ApplicationCommandAutocomplete.kind()
        );
        assert_eq!("ModalSubmit", InteractionType::ModalSubmit.kind());
    }

    #[test]
    fn from_u8() {
        assert_eq!(InteractionType::Ping, InteractionType::from(1));
        assert_eq!(
            InteractionType::ApplicationCommand,
            InteractionType::from(2)
        );
        assert_eq!(
            InteractionType::MessageComponent,
            InteractionType::from(3)
        );
        assert_eq!(
            InteractionType::ApplicationCommandAutocomplete,
            InteractionType::from(4),
        );
        assert_eq!(InteractionType::ModalSubmit, InteractionType::from(5));
        assert_eq!(InteractionType::Unknown(u8::MAX), InteractionType::from(u8::MAX));
    }

    #[test]
    fn unknown_variant() {
        let value = InteractionType::from(99u8);
        assert_eq!(InteractionType::Unknown(99), value);
        assert_eq!(99u8, u8::from(value));
    }
}
