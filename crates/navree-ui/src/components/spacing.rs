//! Spacing: the closed steps of the distances a list of lines is measured in.

/// A distance between lines, or between a key and its value, in a step the toolkit knows.
///
/// Each step is written in rem, so it follows the page's density: the pixels named here are
/// the default's. A design that measures 10 px or 14 px between its lines picks the step
/// that is that, and no free number reaches a stylesheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Spacing {
    /// 7 px.
    Px7,
    /// 8 px.
    Px8,
    /// 9 px.
    Px9,
    /// 10 px.
    Px10,
    /// 12 px.
    Px12,
    /// 13 px.
    Px13,
    /// 14 px.
    Px14,
    /// 16 px.
    Px16,
}

impl Spacing {
    /// The attribute value the stylesheet's rule for the step is named by.
    pub(crate) const fn step(self) -> &'static str {
        match self {
            Self::Px7 => "7",
            Self::Px8 => "8",
            Self::Px9 => "9",
            Self::Px10 => "10",
            Self::Px12 => "12",
            Self::Px13 => "13",
            Self::Px14 => "14",
            Self::Px16 => "16",
        }
    }
}
