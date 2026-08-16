//! Dependability — making wrong usage hard.
//!
//! Validate inputs eagerly, use `debug_assert!` for expensive invariants,
//! and never panic or block in destructors.

/// Validate with types — `TryFrom` rejects bad input at the boundary.
///
/// ```
/// struct Positive(i64);
/// impl TryFrom<i64> for Positive {
///     type Error = &'static str;
///     fn try_from(v: i64) -> Result<Self, Self::Error> {
///         if v > 0 { Ok(Self(v)) } else { Err("must be positive") }
///     }
/// }
/// assert!(Positive::try_from(1).is_ok());
/// assert!(Positive::try_from(-1).is_err());
/// ```
pub struct ValidateWithType;

/// `debug_assert!` — expensive checks that vanish in release builds.
///
/// ```
/// fn find(v: &[i32], target: i32) -> Option<usize> {
///     debug_assert!(v.windows(2).all(|w| w[0] <= w[1]), "must be sorted");
///     v.iter().position(|&x| x == target)
/// }
/// assert_eq!(find(&[1, 2, 3], 2), Some(1));
/// ```
pub struct DebugAssert;

/// `_unchecked` suffix — opt out of runtime checks when the caller guarantees validity.
///
/// ```
/// struct Sorted<T>(Vec<T>);
/// impl<T: Ord> Sorted<T> {
///     fn new(mut v: Vec<T>) -> Self { v.sort(); Self(v) }
///     fn binary_search_unchecked(&self, t: &T) -> Option<usize> {
///         self.0.iter().position(|x| x == t)
///     }
/// }
/// let s = Sorted::new(vec![1, 2, 3]);
/// assert_eq!(s.binary_search_unchecked(&2), Some(1));
/// ```
pub struct UncheckedSuffix;

/// Destructors must not fail — provide `close()` instead.
///
/// ```
/// struct Conn { open: bool }
/// impl Conn {
///     fn close(&mut self) -> Result<(), &'static str> {
///         self.open = false;
///         Ok(())
///     }
/// }
/// impl Drop for Conn {
///     fn drop(&mut self) { /* log/ignore errors */ }
/// }
/// let mut c = Conn { open: true };
/// assert!(c.close().is_ok());
/// ```
pub struct DropNoFail;

/// Destructors must not block — do expensive work in `close()` or `flush()`.
///
/// ```
/// struct Buf { data: Vec<u8> }
/// impl Buf {
///     fn flush(&mut self) { self.data.clear(); }
/// }
/// impl Drop for Buf {
///     fn drop(&mut self) { /* best-effort only */ }
/// }
/// ```
pub struct DropNoBlock;
