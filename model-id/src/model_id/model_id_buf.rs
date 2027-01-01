// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Owned stable model identifiers for dynamic inputs.

use core::borrow::Borrow;
use core::fmt;
use core::str::FromStr;

use super::ModelId;
use super::ModelIdError;

/// A validated, owned stable identifier for a model type.
///
/// # Examples
///
/// ```
/// use qubit_model_id::{ModelId, ModelIdBuf};
///
/// let owned = ModelIdBuf::try_from("example.Account").expect("valid model ID");
/// assert_eq!(owned.as_str(), ModelId::new("example.Account").as_str());
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ModelIdBuf(
    /// Validated identifier bytes owned independently of the caller's input.
    Box<str>,
);

impl ModelIdBuf {
    /// Parses and owns a dynamic model ID.
    ///
    /// # Parameters
    ///
    /// - `value`: The candidate stable model-ID string.
    ///
    /// # Returns
    ///
    /// An owned validated model ID.
    ///
    /// # Errors
    ///
    /// Returns [`ModelIdError`] when `value` does not follow the stable-ID
    /// protocol.
    pub fn parse(value: &str) -> Result<Self, ModelIdError> {
        ModelId::validate(value)?;
        Ok(Self(value.into()))
    }

    /// Returns the complete stable model ID.
    ///
    /// # Returns
    ///
    /// The validated ID borrowed from this owned buffer.
    #[must_use]
    #[inline]
    pub fn as_str(&self) -> &str {
        let Self(value) = self;
        value
    }
}

impl TryFrom<String> for ModelIdBuf {
    /// The validation error returned for an invalid model-ID string.
    type Error = ModelIdError;

    /// Validates and takes ownership of a dynamic model-ID string.
    ///
    /// # Parameters
    ///
    /// - `value`: The string to validate and store.
    ///
    /// # Returns
    ///
    /// An owned model ID containing the validated string.
    ///
    /// # Errors
    ///
    /// Returns [`ModelIdError`] when `value` violates the stable-ID protocol.
    fn try_from(value: String) -> Result<Self, Self::Error> {
        ModelId::validate(&value)?;
        Ok(Self(value.into_boxed_str()))
    }
}

impl TryFrom<&str> for ModelIdBuf {
    /// The validation error returned for an invalid model-ID string.
    type Error = ModelIdError;

    /// Validates and copies a dynamic model-ID string.
    ///
    /// # Parameters
    ///
    /// - `value`: The string to validate and copy.
    ///
    /// # Returns
    ///
    /// An owned model ID containing a copy of the validated string.
    ///
    /// # Errors
    ///
    /// Returns [`ModelIdError`] when `value` violates the stable-ID protocol.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl FromStr for ModelIdBuf {
    /// The validation error returned for an invalid model-ID string.
    type Err = ModelIdError;

    /// Parses and owns a dynamic model-ID string.
    ///
    /// # Parameters
    ///
    /// - `value`: The string to validate and copy.
    ///
    /// # Returns
    ///
    /// An owned model ID containing a copy of the validated string.
    ///
    /// # Errors
    ///
    /// Returns [`ModelIdError`] when `value` violates the stable-ID protocol.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

impl From<ModelId> for ModelIdBuf {
    /// Copies a validated static model ID into an owned value.
    ///
    /// # Parameters
    ///
    /// - `value`: The validated static ID to copy.
    ///
    /// # Returns
    ///
    /// An owned copy of the supplied ID.
    fn from(value: ModelId) -> Self {
        Self(value.as_str().into())
    }
}

impl Borrow<str> for ModelIdBuf {
    /// Borrows the stable model ID as a string slice.
    ///
    /// # Returns
    ///
    /// The ID borrowed from this owned buffer.
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for ModelIdBuf {
    /// Returns the stable model ID as a string slice.
    ///
    /// # Returns
    ///
    /// The ID borrowed from this owned buffer.
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for ModelIdBuf {
    /// Formats the stable model ID.
    ///
    /// # Parameters
    ///
    /// - `formatter`: The output formatter receiving the ID text.
    ///
    /// # Returns
    ///
    /// `Ok(())` after successfully writing the ID.
    ///
    /// # Errors
    ///
    /// Returns `fmt::Error` when the formatter rejects the write.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
