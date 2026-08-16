//! Iterators — Rust's most powerful abstraction.
//!
//! The [`Iterator`] trait requires only [`next`](Iterator::next).
//! All other methods have default implementations built on `next`.

/// The core trait. Returns `Option<Item>` from each call to [`next`](Iterator::next).
///
/// ```
/// let mut it = [1, 2, 3].into_iter();
/// assert_eq!(it.next(), Some(1));
/// assert_eq!(it.next(), Some(2));
/// assert_eq!(it.next(), Some(3));
/// assert_eq!(it.next(), None);
/// ```
pub struct IteratorTrait;

/// Transform each element.
///
/// ```
/// let v: Vec<_> = [1, 2, 3].into_iter().map(|x| x * 2).collect();
/// assert_eq!(v, [2, 4, 6]);
/// ```
pub struct Map;

/// Keep elements satisfying a predicate.
///
/// ```
/// let v: Vec<_> = (0..5).filter(|x| x % 2 == 0).collect();
/// assert_eq!(v, [0, 2, 4]);
/// ```
pub struct Filter;

/// Chain two iterators end-to-end.
///
/// ```
/// let v: Vec<_> = [1, 2].into_iter().chain([3, 4]).collect();
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub struct Chain;

/// Pair each element with its index.
///
/// ```
/// let v: Vec<_> = ["a", "b"].into_iter().enumerate().collect();
/// assert_eq!(v, [(0, "a"), (1, "b")]);
/// ```
pub struct Enumerate;

/// Pair elements from two iterators by position (shortest wins).
///
/// ```
/// let v: Vec<_> = [1, 2, 3].into_iter().zip(["a", "b"]).collect();
/// assert_eq!(v, [(1, "a"), (2, "b")]);
/// ```
pub struct Zip;

/// Flatten one level of nesting.
///
/// ```
/// let v: Vec<_> = vec![vec![1, 2], vec![3]].into_iter().flatten().collect();
/// assert_eq!(v, [1, 2, 3]);
/// ```
pub struct Flatten;

/// Short-circuit: take at most `n` elements.
///
/// ```
/// let v: Vec<_> = (0..100).take(3).collect();
/// assert_eq!(v, [0, 1, 2]);
/// ```
pub struct Take;

/// Skip the first `n` elements.
///
/// ```
/// let v: Vec<_> = (0..5).skip(3).collect();
/// assert_eq!(v, [3, 4]);
/// ```
pub struct Skip;

/// Collect into a container. Requires `FromIterator`.
///
/// ```
/// let v: Vec<_> = (1..=3).collect();
/// assert_eq!(v, [1, 2, 3]);
/// let s: String = ['h', 'i'].into_iter().collect();
/// assert_eq!(s, "hi");
/// ```
pub struct Collect;

/// Fold from left with an accumulator.
///
/// ```
/// let sum = (1..=3).fold(0, |acc, x| acc + x);
/// assert_eq!(sum, 6);
/// ```
pub struct Fold;

/// Test whether any element matches.
///
/// ```
/// assert!((1..10).any(|x| x == 5));
/// ```
pub struct Any;

/// Test whether all elements match.
///
/// ```
/// assert!((1..=5).all(|x| x > 0));
/// ```
pub struct All;

/// Find the first matching element.
///
/// ```
/// assert_eq!((1..10).find(|&x| x > 4), Some(5));
/// ```
pub struct Find;

/// Count elements (consumes the iterator).
///
/// ```
/// assert_eq!((1..=100).count(), 100);
/// ```
pub struct Count;

/// Sum elements (requires `Sum` trait on the item type).
///
/// ```
/// assert_eq!((1..=4).sum::<i32>(), 10);
/// ```
pub struct Sum;

/// Return `impl Iterator` from functions — zero-cost, no heap allocation.
///
/// ```
/// fn evens(limit: u32) -> impl Iterator<Item = u32> {
///     (0..limit).filter(|x| x % 2 == 0)
/// }
/// let v: Vec<_> = evens(8).collect();
/// assert_eq!(v, [0, 2, 4, 6]);
/// ```
pub struct ImplIteratorReturn;

/// Return `Box<dyn Iterator>` only when the concrete type varies at runtime.
///
/// ```
/// fn boxed_iter(take_three: bool) -> Box<dyn Iterator<Item = i32>> {
///     if take_three {
///         Box::new(0..3)
///     } else {
///         Box::new(0..1)
///     }
/// }
/// let v: Vec<_> = boxed_iter(true).collect();
/// assert_eq!(v, [0, 1, 2]);
/// ```
pub struct BoxedIteratorReturn;
