//! Closures — anonymous functions that capture their environment.
//!
//! The three closure traits form a hierarchy:
//! - [`Fn`] — borrows the environment immutably.
//! - [`FnMut`] — borrows the environment mutably.
//! - [`FnOnce`] — takes ownership of the environment (can only be called once).
//!
//! Every closure implements all three traits it *can*: `Fn` closures also
//! implement `FnMut` and `FnOnce`, and so on down the chain.

/// `Fn` — immutable capture. Can be called repeatedly without side effects.
///
/// ```
/// let offset = 10;
/// let add = |x| x + offset;
/// assert_eq!(add(5), 15);
/// assert_eq!(add(5), 15); // can call again
/// ```
pub struct FnExample;

/// `FnMut` — mutable capture. Each call may mutate captured state.
///
/// ```
/// let mut count = 0;
/// let mut inc = || { count += 1; };
/// inc();
/// inc();
/// assert_eq!(count, 2);
/// ```
pub struct FnMutExample;

/// `FnOnce` — ownership capture. Consumed on first call.
///
/// ```
/// let name = String::from("Rust");
/// let greet = || -> String { format!("Hello, {name}!") };
/// assert_eq!(greet(), "Hello, Rust!");
/// // greet(); // ERROR: already moved
/// ```
pub struct FnOnceExample;

/// `move` closures take ownership of captured variables.
///
/// ```
/// let data = vec![1, 2, 3];
/// let owns = move || data;
/// assert_eq!(owns(), vec![1, 2, 3]);
/// // println!("{data:?}"); // ERROR: moved
/// ```
pub struct MoveClosure;

/// `impl Fn` in argument position — accepts any callable matching the trait.
///
/// ```
/// fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
///     f(x)
/// }
/// assert_eq!(apply(|x| x * 2, 5), 10);
/// ```
pub struct ImplFnArg;

/// Returning `impl Fn` from functions.
///
/// ```
/// fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
///     move |x| x + n
/// }
/// let add5 = make_adder(5);
/// assert_eq!(add5(3), 8);
/// ```
pub struct ImplFnReturn;

/// `Box<dyn Fn>` when the concrete closure type varies at runtime.
///
/// ```
/// fn make_op(op: &str) -> Box<dyn Fn(i32, i32) -> i32> {
///     match op {
///         "+" => Box::new(|a, b| a + b),
///         _   => Box::new(|a, b| a - b),
///     }
/// }
/// assert_eq!(make_op("+")(1, 2), 3);
/// ```
pub struct BoxedFnReturn;

/// Closure as a callback — the idiomatic pattern for hooks, handlers, etc.
///
/// ```
/// fn for_each(v: &[i32], mut f: impl FnMut(i32)) {
///     for &x in v {
///         f(x);
///     }
/// }
/// let mut sum = 0;
/// for_each(&[1, 2, 3], |x| sum += x);
/// assert_eq!(sum, 6);
/// ```
pub struct CallbackPattern;
