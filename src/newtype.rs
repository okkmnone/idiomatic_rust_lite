//! Newtype pattern — a single-field tuple struct that wraps a primitive
//! or library type to enforce type safety at zero cost.
//!
//! The wrapper is `#[repr(transparent)]`-equivalent: identical layout and
//! zero runtime overhead, but the compiler treats it as a distinct type.

/// Basic newtype — prevents mixing domain values.
///
/// ```
/// struct UserId(u64);
/// struct OrderId(u64);
///
/// fn get_user(id: UserId) -> String {
///     format!("user {}", id.0)
/// }
///
/// let uid = UserId(42);
/// // let oid = OrderId(42);
/// // get_user(oid); // ERROR: wrong type
/// assert_eq!(get_user(uid), "user 42");
/// ```
pub struct BasicNewtype;

/// Newtype with `Display` — clean formatting without leaking the inner type.
///
/// ```
/// use std::fmt;
///
/// struct Meters(f64);
///
/// impl fmt::Display for Meters {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{:.2} m", self.0)
///     }
/// }
/// assert_eq!(Meters(1.5).to_string(), "1.50 m");
/// ```
pub struct NewtypeDisplay;

/// Newtype with `From`/`Into` — infallible conversion from the inner type.
///
/// ```
/// struct Email(String);
///
/// impl From<String> for Email {
///     fn from(s: String) -> Self { Self(s) }
/// }
/// let e: Email = "a@b.com".to_string().into();
/// ```
pub struct NewtypeFrom;

/// Newtype with `TryFrom` — validation on construction.
///
/// ```
/// struct Positive(i64);
///
/// impl TryFrom<i64> for Positive {
///     type Error = &'static str;
///     fn try_from(v: i64) -> Result<Self, Self::Error> {
///         if v > 0 { Ok(Self(v)) } else { Err("must be positive") }
///     }
/// }
/// assert!(Positive::try_from(1).is_ok());
/// assert!(Positive::try_from(0).is_err());
/// ```
pub struct NewtypeTryFrom;
