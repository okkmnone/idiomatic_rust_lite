//! Error handling — library error types with `thiserror`.
//!
//! Libraries define their own error enums; binaries use `anyhow` or `eyre`.
//! Every public error enum should be `#[non_exhaustive]` so new variants
//! can be added without a `SemVer` break.

/// `thiserror`-derived error enum — the standard for library crates.
///
/// ```
/// # // Minimal stand-in since thiserror is not a dependency:
/// # #[derive(Debug)]
/// # enum CodecError {
/// #     Truncated { offset: usize },
/// #     InvalidTag { tag: u32 },
/// #     Io(std::io::Error),
/// # }
/// # impl std::fmt::Display for CodecError {
/// #     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
/// #         match self {
/// #             Self::Truncated { offset } => write!(f, "truncated at {offset}"),
/// #             Self::InvalidTag { tag } => write!(f, "invalid tag {tag:#x}"),
/// #             Self::Io(e) => write!(f, "io: {e}"),
/// #         }
/// #     }
/// # }
/// # impl std::error::Error for CodecError {}
/// ```
pub struct ErrorEnum;

/// `#[non_exhaustive]` — allows adding variants without breaking downstream.
///
/// ```ignore
/// #[derive(thiserror::Error, Debug)]
/// #[non_exhaustive]
/// pub enum MyError {
///     #[error("not found")]
///     NotFound,
///     #[error("permission denied")]
///     PermissionDenied,
/// }
/// ```
pub struct NonExhaustive;

/// `#[error(transparent)]` — forwards `Display` and `source()` from an inner error.
///
/// ```ignore
/// #[derive(thiserror::Error, Debug)]
/// pub enum MyError {
///     #[error(transparent)]
///     Io(#[from] std::io::Error),
/// }
/// ```
pub struct Transparent;

/// The standard `Result` type alias every library exports.
///
/// ```ignore
/// pub type Result<T, E = Error> = std::result::Result<T, E>;
/// ```
pub struct ResultAlias;

/// The `?` operator converts errors via `From` and propagates them.
///
/// ```
/// fn parse_num(s: &str) -> Result<i32, std::num::ParseIntError> {
///     Ok(s.parse()?)   // ParseIntError converts via From
/// }
/// assert!(parse_num("42").is_ok());
/// assert!(parse_num("abc").is_err());
/// ```
pub struct QuestionMark;
