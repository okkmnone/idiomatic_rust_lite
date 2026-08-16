//! Type conversions — the Rust way.
//!
//! Rust distinguishes **infallible** conversions (`From`/`Into`) from
//! **fallible** ones (`TryFrom`/`TryInto`). Additionally, `AsRef`/`AsMut`
//! provide cheap *borrowed* conversions without ownership transfer.

// ---------------------------------------------------------------------------
// From / Into — infallible, one-directional
// ---------------------------------------------------------------------------

/// `From<T>` produces `Self` from `T`. Always succeeds.
///
/// Implementing `From` gives you `Into` for free.
///
/// # When to use
///
/// - The conversion is unambiguous and cannot fail.
/// - The source is consumed (ownership transfers).
///
/// # Example
///
/// ```rust
/// // struct Inches(f64);
/// // struct Cm(f64);
/// // impl From<Inches> for Cm { fn from(i: Inches) -> Self { Cm(i.0 * 2.54) } }
/// // let c: Cm = Inches(1.0).into(); // free via blanket impl
/// ```
pub struct FromExample;

/// `Into<T>` is the *consumer-side* mirror of `From`.
///
/// Prefer taking `impl Into<String>` (or similar) in function **arguments**
/// on non-hot-paths for ergonomics. On hot paths, prefer `&str` — `Into`
/// monomorphises every caller.
///
/// # Return type
///
/// `into()` consumes `self` and returns `T`.
///
/// # Example
///
/// ```rust
/// // fn greet(name: impl Into<String>) { let s: String = name.into(); }
/// // greet("Alice");       // &str -> String
/// // greet(String::new()); // String -> String (identity)
/// ```
pub struct IntoExample;

// ---------------------------------------------------------------------------
// TryFrom / TryInto — fallible
// ---------------------------------------------------------------------------

/// `TryFrom<T>` produces `Result<Self, Self::Error>` from `T`.
///
/// # When to use
///
/// - The conversion can fail (validation, narrowing, parsing).
/// - Prefer over raw `From` when zero might be invalid, a string might not
///   parse, or a cast would truncate.
///
/// # Example
///
/// ```rust
/// // struct PositiveU32(u32);
/// // impl TryFrom<i64> for PositiveU32 {
/// //     type Error = &'static str;
/// //     fn try_from(v: i64) -> Result<Self, Self::Error> {
/// //         if v > 0 { Ok(Self(v as u32)) } else { Err("non-positive") }
/// //     }
/// // }
/// ```
pub struct TryFromExample;

/// `TryInto<T>` is the consumer-side mirror of `TryFrom`.
///
/// ```rust
/// // let v: Result<u8, _> = 256i32.try_into(); // Err(TryFromIntError)
/// // let v: Result<u8, _> = 42i32.try_into();  // Ok(42u8)
/// ```
pub struct TryIntoExample;

// ---------------------------------------------------------------------------
// AsRef / AsMut — borrowed, cheap
// ---------------------------------------------------------------------------

/// `AsRef<T>` returns `&T` from `&self`. Zero-cost borrow, no allocation.
///
/// # When to use
///
/// - API accepts `impl AsRef<str>` to be ergonomic with both `&str` and
///   `String`.
/// - No ownership transfer; the original value is untouched.
///
/// # Return type
///
/// `as_ref()` returns `&T`.
///
/// # Example
///
/// ```rust
/// // fn read_file(path: impl AsRef<std::path::Path>) { ... }
/// // read_file("foo.txt");           // &str -> &Path
/// // read_file(PathBuf::from("x"));  // &PathBuf -> &Path
/// ```
pub struct AsRefExample;

/// `AsMut<T>` returns `&mut T` from `&mut self`.
///
/// ```rust
/// // let mut buf = Vec::new();
/// // let slice: &mut [u8] = buf.as_mut(); // &mut Vec<u8> -> &mut [u8]
/// ```
pub struct AsMutExample;

// ---------------------------------------------------------------------------
// Display — human-readable formatting
// ---------------------------------------------------------------------------

/// `Display` provides `{}` formatting. Implemented by the standard library
/// for all primitive types.
///
/// # Relationship to `ToString`
///
/// Implementing `Display` automatically provides `ToString` via a blanket
/// impl. Do **not** implement `ToString` directly.
///
/// # Example
///
/// ```rust
/// use std::fmt;
///
/// struct Meter(f64);
///
/// impl fmt::Display for Meter {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{:.2} m", self.0)
///     }
/// }
///
/// assert_eq!(Meter(1.5).to_string(), "1.50 m");
/// ```
pub struct DisplayExample;

/// `Debug` provides `{:?}` formatting. Derive it on every data type.
///
/// ```rust
/// #[derive(Debug)]
/// struct Point { x: f64, y: f64 }
///
/// // format!("{:?}", Point { x: 1.0, y: 2.0 })
/// // => "Point { x: 1.0, y: 2.0 }"
/// ```
pub struct DebugExample;

// ---------------------------------------------------------------------------
// FromStr — parsing from &str
// ---------------------------------------------------------------------------

/// `FromStr` parses a string slice into `Self`.
///
/// # Return type
///
/// `from_str(s)` returns `Result<Self, Self::Err>`.
///
/// # Example
///
/// ```rust
/// // use std::str::FromStr;
/// // let n: i32 = "42".parse().unwrap();     // uses FromStr
/// // let n: i32 = i32::from_str("42").unwrap(); // explicit
/// ```
pub struct FromStrExample;
