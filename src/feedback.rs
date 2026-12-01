//! Shared feedback semantics for Alert, Message, and Notification.

use crate::Theme;

/// Element Plus feedback type shared by alerts and transient messages.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackType {
    Primary,
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl FeedbackType {
    pub(crate) fn color(self, theme: &Theme) -> u32 {
        let colors = theme.colors();
        match self {
            Self::Primary => colors.brand_u32(),
            Self::Info => colors.info_u32(),
            Self::Success => colors.success_u32(),
            Self::Warning => colors.warning_u32(),
            Self::Error => colors.danger_u32(),
        }
    }

    pub(crate) fn tint(self, theme: &Theme, level: u32) -> u32 {
        theme.tint(self.color(theme), level)
    }

    pub(crate) const fn icon(self) -> &'static str {
        match self {
            Self::Primary => "info-filled",
            Self::Info => "info-filled",
            Self::Success => "success-filled",
            Self::Warning => "warning-filled",
            Self::Error => "circle-close-filled",
        }
    }
}

/// Alert color treatment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FeedbackEffect {
    #[default]
    Light,
    Dark,
}
