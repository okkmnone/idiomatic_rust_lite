//! Trait patterns — generics, trait objects, sealed traits, `impl Trait`.

/// Generics — monomorphized, zero-cost at runtime.
///
/// ```
/// fn largest<'a, T: Ord>(a: &'a T, b: &'a T) -> &'a T {
///     if a >= b { a } else { b }
/// }
/// assert_eq!(largest(&3, &5), &5);
/// ```
pub struct Generics;

/// `impl Trait` in argument position — equivalent to a generic parameter.
///
/// ```
/// fn print_ref(s: impl std::fmt::Display) {
///     let _ = format!("{s}");
/// }
/// print_ref(42);
/// ```
pub struct ImplTraitArg;

/// `impl Trait` in return position — opaque type, caller cannot name it.
///
/// ```
/// fn double(x: i32) -> impl std::fmt::Display {
///     x * 2
/// }
/// assert_eq!(format!("{}", double(5)), "10");
/// ```
pub struct ImplTraitReturn;

/// Trait objects (`dyn Trait`) — dynamic dispatch via vtable pointer.
///
/// ```
/// trait Greet {
///     fn hello(&self) -> &str;
/// }
/// struct Alice;
/// impl Greet for Alice {
///     fn hello(&self) -> &str { "Hi, I'm Alice" }
/// }
/// let g: &dyn Greet = &Alice;
/// assert_eq!(g.hello(), "Hi, I'm Alice");
/// ```
pub struct DynTrait;

/// Sealed trait — prevents downstream implementation.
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
/// ```
pub struct SealedTrait;

/// `#[non_exhaustive]` enum — adding variants later is not a `SemVer` break.
///
/// ```
/// #[non_exhaustive]
/// enum Color { Red, Green, Blue }
///
/// let c = Color::Red;
/// // match c { Color::Red => 1 } // ERROR: non_exhaustive
/// match c {
///     Color::Red => 1,
///     _ => 0, // required wildcard
/// };
/// ```
pub struct NonExhaustiveEnum;

/// `From` for infallible conversion enables `Into` for free.
///
/// ```
/// struct Meters(f64);
/// struct Feet(f64);
/// impl From<Meters> for Feet {
///     fn from(m: Meters) -> Self { Feet(m.0 * 3.28084) }
/// }
/// let f: Feet = Meters(1.0).into();
/// ```
pub struct FromForInto;

/// `TryFrom` for fallible conversion — returns `Result`.
///
/// ```
/// struct Percent(u8);
/// impl TryFrom<u16> for Percent {
///     type Error = &'static str;
///     fn try_from(v: u16) -> Result<Self, Self::Error> {
///         if v <= 100 { Ok(Percent(v as u8)) } else { Err("out of range") }
///     }
/// }
/// assert!(Percent::try_from(50u16).is_ok());
/// assert!(Percent::try_from(200u16).is_err());
/// ```
pub struct TryFromExample;

/// Trait upcasting (1.86) — `&dyn Sub` coerces to `&dyn Super` directly.
///
/// ```
/// trait Animal { fn name(&self) -> &str; }
/// trait Pet: Animal { fn cuddle(&self); }
/// struct Dog;
/// impl Animal for Dog { fn name(&self) -> &str { "Dog" } }
/// impl Pet for Dog { fn cuddle(&self) {} }
///
/// let pet: &dyn Pet = &Dog;
/// let animal: &dyn Animal = pet; // trait upcasting
/// assert_eq!(animal.name(), "Dog");
/// ```
pub struct TraitUpcasting;
