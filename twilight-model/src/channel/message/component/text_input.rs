use serde::{Deserialize, Serialize};

/// Pop-up [`Component`] that renders on modals.
///
/// [`Component`]: super::Component
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TextInput {
    /// User defined identifier for the input text.
    pub custom_id: String,
    /// Optional id for the text input.
    pub id: Option<i32>,
    /// Text appearing over the input field.
    #[deprecated = "Deprecated by Discord in favor of label and description on the Label component."]
    pub label: Option<String>,
    /// The maximum length of the text.
    pub max_length: Option<u16>,
    /// The minimum length of the text.
    ///
    /// Defaults to `0`.
    pub min_length: Option<u16>,
    /// Placeholder for the text input.
    pub placeholder: Option<String>,
    /// Whether the user is required to input a text.
    ///
    /// Defaults to `true`.
    pub required: Option<bool>,
    /// Style variant of the input text.
    pub style: TextInputStyle,
    /// Pre-filled value for input text.
    pub value: Option<String>,
}

/// Style of an [`TextInput`].
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(from = "u8", into = "u8")]
pub enum TextInputStyle {
    /// Intended for short single-line text.
    Short,
    /// Intended for much longer inputs.
    Paragraph,
    /// Variant value is unknown to the library.
    Unknown(u8),
}

impl From<u8> for TextInputStyle {
    fn from(value: u8) -> Self {
        match value {
            1 => TextInputStyle::Short,
            2 => TextInputStyle::Paragraph,
            unknown => TextInputStyle::Unknown(unknown),
        }
    }
}

impl From<TextInputStyle> for u8 {
    fn from(value: TextInputStyle) -> Self {
        match value {
            TextInputStyle::Short => 1,
            TextInputStyle::Paragraph => 2,
            TextInputStyle::Unknown(unknown) => unknown,
        }
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use serde_test::Token;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(
        TextInput: custom_id,
        label,
        style,
        placeholder,
        min_length,
        max_length,
        value
    );
    assert_impl_all!(TextInput: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_impl_all!(
        TextInputStyle: Clone,
        Copy,
        Debug,
        Deserialize<'static>,
        Eq,
        Hash,
        PartialEq,
        Send,
        Serialize,
        Sync
    );

    #[test]
    fn values() {
        assert_eq!(1u8, u8::from(TextInputStyle::Short));
        assert_eq!(2u8, u8::from(TextInputStyle::Paragraph));
    }

    #[test]
    fn text_input_style() {
        serde_test::assert_tokens(&TextInputStyle::Short, &[Token::U8(1)]);
        serde_test::assert_tokens(&TextInputStyle::Paragraph, &[Token::U8(2)]);
    }

    #[test]
    fn unknown_variant() {
        let value = TextInputStyle::from(99u8);
        assert_eq!(TextInputStyle::Unknown(99), value);
        assert_eq!(99u8, u8::from(value));
    }
}
