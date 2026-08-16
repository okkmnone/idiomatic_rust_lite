//! Predictability — code that behaves as readers expect.
//!
//! Prefer methods over free functions when there is a clear receiver.
//! Avoid out-parameters. Return tuples or structs instead.
//! Keep constructors as static inherent methods.

/// Methods over free functions — use `impl Foo` when there's a receiver.
///
/// ```
/// struct Counter { n: u32 }
/// impl Counter {
///     fn increment(&mut self) { self.n += 1; }
///     fn value(&self) -> u32 { self.n }
/// }
/// let mut c = Counter { n: 0 };
/// c.increment();
/// assert_eq!(c.value(), 1);
/// ```
pub struct MethodOverFn;

/// Return tuples, not out-parameters — `fn foo() -> (A, B)`.
///
/// ```
/// fn min_max(v: &[i32]) -> (i32, i32) {
///     let min = *v.iter().min().unwrap();
///     let max = *v.iter().max().unwrap();
///     (min, max)
/// }
/// assert_eq!(min_max(&[3, 1, 2]), (1, 3));
/// ```
pub struct NoOutParam;

/// Constructors are static inherent methods — `Type::new()`, not free functions.
///
/// ```
/// struct Config { timeout: u64 }
/// impl Config {
///     fn new() -> Self { Self { timeout: 30 } }
/// }
/// let c = Config::new();
/// assert_eq!(c.timeout, 30);
/// ```
pub struct StaticConstructor;

/// `new()` and `Default` should agree when both exist.
///
/// ```
/// struct Settings { retries: u32 }
/// impl Default for Settings {
///     fn default() -> Self { Self::new() }
/// }
/// impl Settings {
///     fn new() -> Self { Self { retries: 3 } }
/// }
/// assert_eq!(Settings::new().retries, Settings::default().retries);
/// ```
pub struct NewAndDefault;

/// Only smart pointers implement `Deref` — don't use it for "magic" methods.
///
/// ```
/// use std::ops::Deref;
/// struct MyBox<T>(T);
/// impl<T> Deref for MyBox<T> {
///     type Target = T;
///     fn deref(&self) -> &T { &self.0 }
/// }
/// let b = MyBox(42);
/// assert_eq!(*b, 42);
/// ```
pub struct DerefForSmartPtr;

/// Conversions live on the most specific type — `str::as_bytes`, not `[u8]::as_str`.
///
/// ```
/// let bytes = "hello".as_bytes(); // method lives on str (more specific)
/// assert_eq!(bytes, b"hello");
/// ```
pub struct ConversionOnSpecific;

/// `into_inner()` — unwrap a wrapper type, transferring ownership of the inner value.
///
/// ```
/// struct Wrapper<T>(T);
/// impl<T> Wrapper<T> {
///     fn into_inner(self) -> T { self.0 }
/// }
/// let w = Wrapper(String::from("owned"));
/// let s: String = w.into_inner();
/// // w is consumed; s is now the owner of the String
/// assert_eq!(s, "owned");
/// ```
pub struct IntoInner;
