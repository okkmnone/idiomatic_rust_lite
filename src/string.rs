//! `&str` vs `String` vs `Cow<str>` — choosing the right string type.
//!
//! - **`&str`** — borrowed, unsized, preferred in function signatures.
//! - **`String`** — owned, heap-allocated, returned when ownership transfer is needed.
//! - **`Cow<str>`** — borrow-or-owned; avoids allocation when the input is already `&str`.

/// Take `&str` in function arguments for maximum flexibility.
///
/// ```
/// fn greet(name: &str) -> String {
///     format!("Hello, {name}!")
/// }
/// assert_eq!(greet("Rust"), "Hello, Rust!");
/// ```
pub struct TakeRefStr;

/// Return `String` when the caller must own the result.
///
/// ```
/// fn make_greeting(name: &str) -> String {
///     format!("Hello, {name}!")
/// }
/// let s = make_greeting("world");
/// assert_eq!(s, "Hello, world!");
/// ```
pub struct ReturnString;

/// `Cow<'_, str>` when the function *might* need to allocate.
///
/// ```
/// use std::borrow::Cow;
///
/// fn ensure_prefix(s: &str) -> Cow<'_, str> {
///     if s.starts_with("pre:") {
///         Cow::Borrowed(s)          // no allocation
///     } else {
///         Cow::Owned(format!("pre:{s}")) // allocation
///     }
/// }
/// assert_eq!(ensure_prefix("pre:fix"), "pre:fix");     // borrowed
/// assert_eq!(ensure_prefix("fix"), "pre:fix");          // owned
/// ```
pub struct CowStr;

/// `String::from` vs `.to_string()` vs `.to_owned()` — all produce `String`.
///
/// ```
/// let a = String::from("hello");
/// let b = "hello".to_string();
/// let c = "hello".to_owned();
/// assert_eq!(a, b);
/// assert_eq!(b, c);
/// ```
pub struct StringCreation;

/// `.parse()` converts `&str` to any type implementing `FromStr`.
///
/// ```
/// let n: i32 = "42".parse().unwrap();
/// assert_eq!(n, 42);
/// ```
pub struct Parse;

/// `format!` creates a `String` without returning one directly.
///
/// ```
/// let s = format!("{:<10}", "left");
/// assert_eq!(s, "left      ");
/// ```
pub struct FormatMacro;

/// Slicing `&str` by byte index (must lie on UTF-8 boundaries).
///
/// ```
/// let s = "Hello, world!";
/// assert_eq!(&s[0..5], "Hello");
/// ```
pub struct StrSlice;

/// `.contains()`, `.starts_with()`, `.ends_with()` on `&str`.
///
/// ```
/// assert!("Hello, world!".contains("world"));
/// assert!("Hello".starts_with("He"));
/// ```
pub struct StrMethods;
