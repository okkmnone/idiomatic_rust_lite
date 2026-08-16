//! Future proofing — designing APIs that can evolve without breaking users.
//!
//! Use sealed traits, `#[non_exhaustive]`, private fields, and newtype
//! hiding to preserve your ability to make changes later.

/// Sealed trait — only implementable inside this crate.
///
/// ```
/// mod private { pub trait Sealed {} }
/// pub trait MyTrait: private::Sealed {
///     fn method(&self) -> i32;
/// }
/// struct Foo;
/// impl private::Sealed for Foo {}
/// impl MyTrait for Foo {
///     fn method(&self) -> i32 { 42 }
/// }
/// assert_eq!(Foo.method(), 42);
/// ```
pub struct SealedTrait;

/// Private struct fields — hide representation, expose getters.
///
/// ```
/// struct Point { x: f64, y: f64 }
/// impl Point {
///     pub fn new(x: f64, y: f64) -> Self { Self { x, y } }
///     pub fn x(&self) -> f64 { self.x }
///     pub fn y(&self) -> f64 { self.y }
/// }
/// let p = Point::new(1.0, 2.0);
/// assert_eq!(p.x(), 1.0);
/// ```
pub struct PrivateFields;

/// Newtype hiding — wrap complex return types to hide implementation.
///
/// ```
/// struct Even(u32);
/// impl Even {
///     pub fn value(&self) -> u32 { self.0 }
/// }
/// fn make_even(n: u32) -> Even { Even(n * 2) }
/// assert_eq!(make_even(3).value(), 6);
/// ```
pub struct NewtypeHide;

/// No duplicate derived bounds — `#[derive(Clone)]` is enough.
///
/// ```rust
/// #[derive(Clone, Debug)]
/// struct Good<T> { inner: T }
/// // Not: struct Bad<T: Clone + Debug> { inner: T }
/// ```
pub struct NoDuplicateBounds;

/// `#[doc(hidden)]` — remove internal details from public rustdoc.
///
/// ```rust
/// pub struct Api;
/// #[doc(hidden)]
/// pub struct _Internal { pub value: i32 }
/// let _ = Api;
/// ```
pub struct DocHidden;

/// `pub(crate)` — restrict visibility to the current crate.
///
/// ```
/// pub(crate) fn internal_helper() -> i32 { 42 }
/// assert_eq!(internal_helper(), 42);
/// ```
pub struct PubCrate;
