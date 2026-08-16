//! Flexibility — designing APIs that adapt to diverse caller needs.
//!
//! Prefer generics and trait bounds that accept the widest range of inputs,
//! expose intermediate results to avoid redundant work, and let callers
//! decide where data is copied.

/// `impl IntoIterator` — accept any iterable, not just slices or `Vec`.
///
/// ```
/// fn sum_iter<I: IntoIterator<Item = i32>>(iter: I) -> i32 {
///     iter.into_iter().sum()
/// }
/// assert_eq!(sum_iter(vec![1, 2, 3]), 6);
/// assert_eq!(sum_iter([1, 2, 3]), 6);
/// assert_eq!(sum_iter(1..=3), 6);
/// ```
pub struct ImplIntoIterator;

/// `impl AsRef<Path>` — accept `&str`, `String`, `PathBuf`, etc.
///
/// ```
/// use std::path::Path;
/// fn is_toml(p: impl AsRef<Path>) -> bool {
///     p.as_ref().extension().is_some_and(|e| e == "toml")
/// }
/// assert!(is_toml("config.toml"));
/// ```
pub struct ImplAsRef;

/// Caller controls ownership — take `T` when you need it, `&T` when you don't.
///
/// ```
/// fn absorb(v: Vec<i32>) -> usize { v.len() }   // needs ownership
/// fn inspect(v: &[i32]) -> i32 { v[0] }          // only borrows
/// assert_eq!(absorb(vec![1, 2]), 2);
/// assert_eq!(inspect(&[1, 2]), 1);
/// ```
pub struct CallerControl;

/// Expose intermediate results — `binary_search` returns the insertion point.
///
/// ```
/// let v = vec![1, 3, 5, 7];
/// match v.binary_search(&4) {
///     Ok(i) => println!("found at {i}"),
///     Err(i) => assert_eq!(i, 2), // would-be insertion index
/// }
/// ```
pub struct ExposeIntermediate;

/// `where Self: Sized` — keep a method off the trait object.
///
/// ```
/// trait Serialize {
///     fn serialize(&self) -> String;
///     fn serialize_to(&self, path: &str) where Self: Sized {
///         let _ = (path, self.serialize());
///     }
/// }
/// ```
pub struct SizedWhere;

/// Trait objects for heterogeneous collections.
///
/// ```
/// trait Widget { fn draw(&self) -> &str; }
/// struct Button;
/// impl Widget for Button { fn draw(&self) -> &str { "button" } }
/// struct Label;
/// impl Widget for Label { fn draw(&self) -> &str { "label" } }
///
/// let widgets: Vec<Box<dyn Widget>> = vec![Box::new(Button), Box::new(Label)];
/// let names: Vec<_> = widgets.iter().map(|w| w.draw()).collect();
/// assert_eq!(names, ["button", "label"]);
/// ```
pub struct DynTraitObjects;

/// Generic functions minimize assumptions — accept `impl Trait` or `T: Bound`.
///
/// ```
/// fn print_item(item: impl std::fmt::Display) {
///     let _ = format!("{item}");
/// }
/// print_item(42);
/// print_item("hello");
/// ```
pub struct GenericMinimize;
