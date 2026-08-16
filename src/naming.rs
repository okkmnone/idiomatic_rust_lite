//! Common function naming conventions in Rust.
//!
//! These are the idiomatic names established by `std` and the ecosystem.
//! Follow them unless you have a clear reason not to — users already know
//! what `new`, `as_ref`, `into_inner`, etc. mean.

// ---------------------------------------------------------------------------
// Construction
// ---------------------------------------------------------------------------

/// `new()` — primary constructor. Not a keyword, but a universal convention.
/// Returns `Self`. Takes no `&self` — it *creates* the value.
///
/// ```
/// struct Config { timeout: u64 }
/// impl Config {
///     fn new() -> Self { Self { timeout: 30 } }
/// }
/// assert_eq!(Config::new().timeout, 30);
/// ```
pub struct New;

/// `from()` — `From<T>` trait. Infallible conversion from another type.
/// Implementing `From` gives you `Into` for free.
///
/// ```
/// struct Meters(f64);
/// struct Feet(f64);
/// impl From<Meters> for Feet {
///     fn from(m: Meters) -> Self { Feet(m.0 * 3.28084) }
/// }
/// ```
pub struct From;

/// `try_from()` — `TryFrom<T>` trait. Fallible conversion returning `Result`.
///
/// ```
/// struct Percent(u8);
/// impl TryFrom<u16> for Percent {
///     type Error = &'static str;
///     fn try_from(v: u16) -> Result<Self, Self::Error> {
///         if v <= 100 { Ok(Percent(v as u8)) } else { Err("out of range") }
///     }
/// }
/// ```
pub struct TryFrom;

/// `with_x()` — alternative constructors parameterized by a value.
/// Use when `new()` is not enough but you don't need a full builder.
///
/// ```
/// struct Config { timeout: u64 }
/// impl Config {
///     fn with_timeout(timeout: u64) -> Self { Self { timeout } }
/// }
/// assert_eq!(Config::with_timeout(60).timeout, 60);
/// ```
pub struct WithCtor;

/// `default()` — `Default` trait. Canonical "no-argument" construction.
/// Often used as a fallback via `.unwrap_or_default()`.
///
/// ```
/// #[derive(Default)]
/// struct Config { retries: u32 }
/// assert_eq!(Config::default().retries, 0);
/// ```
pub struct DefaultTrait;

/// `builder()` — returns a builder object for complex construction.
/// Each field is set via a method; `build()` produces `Self`.
///
/// ```
/// struct ConnectionBuilder { host: String, port: u16 }
/// impl ConnectionBuilder {
///     fn new() -> Self { Self { host: "localhost".into(), port: 8080 } }
///     fn host(mut self, h: &str) -> Self { self.host = h.into(); self }
///     fn port(mut self, p: u16) -> Self { self.port = p; self }
///     fn build(self) -> Self { self }
/// }
/// let c = ConnectionBuilder::new().host("example.com").port(443).build();
/// ```
pub struct Builder;

// ---------------------------------------------------------------------------
// Borrowing — `as_*` family
// ---------------------------------------------------------------------------

/// `as_ref(&self) -> &T` — cheap borrowed conversion. `AsRef<T>` trait.
/// Returns a reference; no allocation, no copy.
///
/// ```
/// let s = String::from("hello");
/// let r: &str = s.as_ref();
/// assert_eq!(r, "hello");
/// ```
pub struct AsRefMethod;

/// `as_mut(&mut self) -> &mut T` — cheap mutable borrow. `AsMut<T>` trait.
///
/// ```
/// let mut v = vec![1, 2, 3];
/// let slice: &mut [i32] = v.as_mut();
/// slice[0] = 99;
/// assert_eq!(v[0], 99);
/// ```
pub struct AsMutMethod;

/// `as_ptr(&self) -> *const T` — raw pointer without borrowing.
/// The pointer is valid while the container is alive. `Copy`-able.
///
/// ```
/// let v = vec![10, 20, 30];
/// let ptr = v.as_ptr();
/// assert_eq!(unsafe { *ptr }, 10);
/// ```
pub struct AsPtr;

/// `as_mut_ptr(&mut self) -> *mut T` — mutable raw pointer.
/// Useful for FFI. The pointer is valid while the container is alive.
///
/// ```
/// let mut v = vec![0; 3];
/// let ptr = v.as_mut_ptr();
/// unsafe { *ptr = 42; }
/// assert_eq!(v[0], 42);
/// ```
pub struct AsMutPtr;

/// `as_str(&self) -> &str` — specific to string-like types.
/// Borrows the inner string slice. Not a trait method — just a convention.
///
/// ```
/// let s = String::from("hello");
/// assert_eq!(s.as_str(), "hello");
/// ```
pub struct AsStr;

/// `as_bytes(&self) -> &[u8]` — raw byte view without allocation.
///
/// ```
/// assert_eq!("hello".as_bytes(), b"hello");
/// ```
pub struct AsBytes;

// ---------------------------------------------------------------------------
// Ownership transfer — `into_*` / `to_*` family
// ---------------------------------------------------------------------------

/// `into()` — `Into<T>` trait. Consumes `self`, returns `T`.
/// Free via blanket impl of `From`.
///
/// ```
/// let s = String::from("hello");
/// let bytes: Vec<u8> = s.into();
/// assert_eq!(bytes, b"hello");
/// ```
pub struct IntoMethod;

/// `into_inner(self) -> T` — unwrap the wrapper, consume self, return the
/// inner value. Used by newtypes, wrappers, and `Cell`/`Mutex`-like types.
///
/// ```
/// struct Wrapper(Box<i32>);
/// impl Wrapper {
///     fn into_inner(self) -> Box<i32> { self.0 }
/// }
/// let w = Wrapper(Box::new(42));
/// let inner: Box<i32> = w.into_inner();
/// assert_eq!(*inner, 42);
/// ```
pub struct IntoInner;

/// `to_owned(&self) -> T` — create an owned copy from a reference.
/// `ToOwned` trait (generalization of `Clone` for non-`Clone` types like `str`).
///
/// ```
/// let s: &str = "hello";
/// let owned: String = s.to_owned();
/// assert_eq!(owned, "hello");
/// ```
pub struct ToOwned;

/// `to_string()` — `Display` trait provides this for free.
/// Allocates a new `String`. Prefer `to_owned()` on `str` if you don't need
/// formatting.
///
/// ```
/// assert_eq!(42.to_string(), "42");
/// ```
pub struct ToString;

// ---------------------------------------------------------------------------
// Predicates — `is_*` / `has_*` / `contains`
// ---------------------------------------------------------------------------

/// `is_x(&self) -> bool` — boolean query on the value.
/// Always takes `&self`, never consumes.
///
/// ```
/// assert!(42i32.is_positive());
/// assert!(!String::from("hi").is_empty());
/// ```
pub struct IsPred;

/// `has_x(&self) -> bool` — existence check (less common than `is_`).
/// Use when testing for *presence* of something, not a property.
///
/// ```
/// let v = vec![1, 2, 3];
/// assert!(v.iter().any(|&x| x == 2));
/// ```
pub struct HasPred;

/// `contains(&self, item) -> bool` — membership test.
/// On slices/strings it's `slice.contains(&elem)`.
///
/// ```
/// assert!([1, 2, 3].contains(&2));
/// assert!("hello".contains("ell"));
/// ```
pub struct Contains;

// ---------------------------------------------------------------------------
// Collection access
// ---------------------------------------------------------------------------

/// `len(&self) -> usize` — element count. Always pair with `is_empty`.
///
/// ```
/// assert_eq!(vec![1, 2, 3].len(), 3);
/// ```
pub struct Len;

/// `is_empty(&self) -> bool` — should be `len() == 0` internally.
/// Provides fast check and enables `if let Some(x) = iter.next()`.
///
/// ```
/// assert!(Vec::<i32>::new().is_empty());
/// ```
pub struct IsEmpty;

/// `get(&self, idx) -> Option<&T>` — index without panicking.
/// On maps: `get(key) -> Option<&V>`.
///
/// ```
/// let v = vec![10, 20, 30];
/// assert_eq!(v.get(1), Some(&20));
/// assert_eq!(v.get(99), None);
/// ```
pub struct Get;

/// `get_mut(&mut self, idx) -> Option<&mut T>` — mutable index without panic.
///
/// ```
/// let mut v = vec![10, 20, 30];
/// if let Some(val) = v.get_mut(1) { *val = 99; }
/// assert_eq!(v[1], 99);
/// ```
pub struct GetMut;

// ---------------------------------------------------------------------------
// Mutation — `push` / `pop` / `insert` / `remove`
// ---------------------------------------------------------------------------

/// `push(val)` — append to the end (stack, `Vec`, `String`).
///
/// ```
/// let mut v = vec![1, 2];
/// v.push(3);
/// assert_eq!(v, [1, 2, 3]);
/// ```
pub struct Push;

/// `pop() -> Option<T>` — remove and return the last element.
///
/// ```
/// let mut v = vec![1, 2, 3];
/// assert_eq!(v.pop(), Some(3));
/// assert_eq!(v, [1, 2]);
/// ```
pub struct Pop;

/// `insert(idx, val)` — insert at position (Vec) or key (BTreeMap/HashMap).
///
/// ```
/// let mut v = vec![1, 3];
/// v.insert(1, 2);
/// assert_eq!(v, [1, 2, 3]);
/// ```
pub struct Insert;

/// `remove(idx) -> T` — remove at position, shift remaining left.
///
/// ```
/// let mut v = vec![1, 2, 3];
/// assert_eq!(v.remove(1), 2);
/// assert_eq!(v, [1, 3]);
/// ```
pub struct Remove;

// ---------------------------------------------------------------------------
// Iteration
// ---------------------------------------------------------------------------

/// `iter(&self) -> impl Iterator<Item = &T>` — borrowing iteration.
///
/// ```
/// let v = vec![1, 2, 3];
/// let sum: i32 = v.iter().sum();
/// assert_eq!(sum, 6);
/// ```
pub struct Iter;

/// `iter_mut(&mut self) -> impl Iterator<Item = &mut T>` — mutable borrowing iteration.
///
/// ```
/// let mut v = vec![1, 2, 3];
/// v.iter_mut().for_each(|x| *x *= 2);
/// assert_eq!(v, [2, 4, 6]);
/// ```
pub struct IterMut;

/// `into_iter(self) -> impl Iterator<Item = T>` — consuming iteration.
/// Called by `for x in collection`.
///
/// ```
/// let v = vec![1, 2, 3];
/// let v2: Vec<_> = v.into_iter().map(|x| x * 2).collect();
/// assert_eq!(v2, [2, 4, 6]);
/// ```
pub struct IntoIter;

/// `extend(iter)` — append items from an iterator. `Extend` trait.
///
/// ```
/// let mut v = vec![1, 2];
/// v.extend([3, 4]);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub struct Extend;

// ---------------------------------------------------------------------------
// Conventions summary
// ---------------------------------------------------------------------------

/// | Prefix | Signature pattern | Meaning |
/// |---|---|---|
/// | `new` | `fn new() -> Self` | Primary constructor |
/// | `with_` | `fn with_x(v) -> Self` | Alternative constructor |
/// | `from` | `From<T>` | Infallible conversion |
/// | `try_from` | `TryFrom<T>` | Fallible conversion |
/// | `into` | `Into<T>` | Consume, convert |
/// | `as_ref` | `fn as_ref(&self) -> &T` | Cheap borrow |
/// | `as_mut` | `fn as_mut(&mut self) -> &mut T` | Cheap mutable borrow |
/// | `as_ptr` | `fn as_ptr(&self) -> *const T` | Raw pointer |
/// | `as_str` | `fn as_str(&self) -> &str` | String slice borrow |
/// | `into_inner` | `fn into_inner(self) -> T` | Unwrap wrapper |
/// | `to_owned` | `fn to_owned(&self) -> T` | Borrow → owned |
/// | `to_string` | `Display` | Format to `String` |
/// | `is_` | `fn is_x(&self) -> bool` | Boolean predicate |
/// | `get` | `fn get(k) -> Option<&V>` | Fallible access |
/// | `push`/`pop` | stack-like | Append / remove last |
/// | `insert`/`remove` | map-like | Add / remove by key |
/// | `iter` | `fn iter(&self)` | Borrowing iteration |
/// | `into_iter` | `fn into_iter(self)` | Consuming iteration |
pub struct Summary;
