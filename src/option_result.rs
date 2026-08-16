//! `Option` and `Result` — the bread and butter of Rust error handling.
//!
//! Both types are `#[must_use]`: ignoring them is a compiler warning.
//! The `?` operator propagates errors/`None` upward, keeping happy paths
//! clean.

// ---------------------------------------------------------------------------
// Option combinators
// ---------------------------------------------------------------------------

/// `map` transforms the inner value, leaving `None` alone.
///
/// ```rust
/// // let x: Option<i32> = Some(2).map(|v| v * 3); // Some(6)
/// // let x: Option<i32> = None.map(|v| v * 3);    // None
/// ```
pub struct OptionMap;

/// `and_then` (`flat_map`) chains operations that themselves return `Option`.
///
/// ```rust
/// // fn half_even(v: i32) -> Option<i32> {
/// //     if v % 2 == 0 { Some(v / 2) } else { None }
/// // }
/// // let x = Some(10).and_then(half_even); // Some(5)
/// // let x = Some(7).and_then(half_even);  // None
/// ```
pub struct OptionAndThen;

/// `unwrap_or` provides a default when `None`.
///
/// ```rust
/// // let x: i32 = None.unwrap_or(0); // 0
/// // let x: i32 = Some(5).unwrap_or(0); // 5
/// ```
pub struct OptionUnwrapOr;

/// `unwrap_or_else` lazily computes the default — cheaper when default
/// construction is expensive.
///
/// ```rust
/// // let x = None.unwrap_or_else(|| expensive_computation());
/// ```
pub struct OptionUnwrapOrElse;

/// `ok_or` / `ok_or_else` converts `Option<T>` into `Result<T, E>`.
///
/// ```rust
/// // let r: Result<i32, &str> = Some(1).ok_or("missing");
/// // assert_eq!(r, Ok(1));
/// // let r: Result<i32, &str> = None.ok_or("missing");
/// // assert_eq!(r, Err("missing"));
/// ```
pub struct OptionOkOr;

/// `transpose` swaps `Option<Result<T, E>>` ↔ `Result<Option<T>, E>`.
///
/// Useful when you have an optional computation that might *also* fail.
///
/// ```rust
/// // let a: Option<Result<i32, &str>> = Some(Ok(1));
/// // let b: Result<Option<i32>, &str> = Ok(Some(1));
/// // assert_eq!(a, b.transpose());
/// ```
pub struct OptionTranspose;

/// `flatten` collapses `Option<Option<T>>` into `Option<T>`.
///
/// ```rust
/// // let x: Option<i32> = Some(Some(42)).flatten(); // Some(42)
/// // let x: Option<i32> = Some(None).flatten();     // None
/// ```
pub struct OptionFlatten;

/// `is_some` / `is_none` — boolean checks. Prefer `if let` over these
/// when you need the inner value.
///
/// ```rust
/// // if let Some(v) = my_option { use(v); }
/// // // preferred over: if my_option.is_some() { my_option.unwrap() }
/// ```
pub struct OptionIsSome;

// ---------------------------------------------------------------------------
// Result combinators
// ---------------------------------------------------------------------------

/// `map` transforms the `Ok` value; `Err` passes through unchanged.
///
/// ```rust
/// // let r: Result<i32, _> = Ok("42").map(|s| s.len()); // Ok(2)
/// ```
pub struct ResultMap;

/// `map_err` transforms the `Err` value.
///
/// ```rust
/// // let r: Result<i32, String> = Err(404).map_err(|e| format!("code {e}"));
/// ```
pub struct ResultMapErr;

/// `and_then` chains fallible operations.
///
/// ```rust
/// // fn parse_and_double(s: &str) -> Result<i32, _> {
/// //     s.parse::<i32>().and_then(|n| Ok(n * 2))
/// // }
/// ```
pub struct ResultAndThen;

/// `or_else` chains recovery on the `Err` path.
///
/// ```rust
/// // fn fallback(r: Result<i32, &str>) -> Result<i32, &str> {
/// //     r.or_else(|_| Ok(0))
/// // }
/// ```
pub struct ResultOrElse;

/// `?` propagates `Err` (or `None` for `Option`) upward.
///
/// ```rust
/// // fn read_config() -> Result<Config, Error> {
/// //     let data = std::fs::read_to_string("cfg.toml")?; // propagates io::Error
/// //     let cfg: Config = toml::from_str(&data)?;         // propagates toml error
/// //     Ok(cfg)
/// // }
/// ```
pub struct QuestionMark;

/// `unwrap_or_default` uses `Default::default()` for the `Err` case.
///
/// ```rust
/// // let n: i32 = "abc".parse().unwrap_or_default(); // 0
/// ```
pub struct ResultUnwrapOrDefault;

/// `transpose` swaps `Result<Option<T>, E>` ↔ `Option<Result<T, E>>`.
///
/// ```rust
/// // let a: Result<Option<i32>, &str> = Ok(Some(1));
/// // let b: Option<Result<i32, &str>> = Some(Ok(1));
/// // assert_eq!(a, b.transpose());
/// ```
pub struct ResultTranspose;

// ---------------------------------------------------------------------------
// Pattern matching on Option / Result
// ---------------------------------------------------------------------------

/// `match` is exhaustive — you *must* handle every variant.
///
/// ```rust
/// // match maybe_value {
/// //     Some(v) => handle(v),
/// //     None => default(),
/// // }
/// ```
pub struct MatchExhaustive;

/// `if let` when you only care about one branch.
///
/// ```rust
/// // if let Some(v) = maybe_value { use(v); }
/// ```
pub struct IfLet;

/// `let else` (edition 2024) for early returns.
///
/// ```rust
/// // fn process(input: Option<&str>) -> String {
/// //     let Some(s) = input else { return String::new(); };
/// //     s.to_uppercase()
/// // }
/// ```
pub struct LetElse;
