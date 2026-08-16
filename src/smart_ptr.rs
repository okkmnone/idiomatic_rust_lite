//! Smart pointers — owning, sharing, and interior mutability.
//!
//! | Pointer | Ownership | Thread-safe | Interior mutability |
//! |---|---|---|---|
//! | [`Box<T>`] | Single owner | No | No |
//! | [`Rc<T>`] | Shared (reference-counted) | No | No |
//! | [`Arc<T>`] | Shared (atomic ref-counted) | Yes | No |
//! | [`Cell<T>`] | Single owner | No | Yes (copy types) |
//! | [`RefCell<T>`] | Single owner | No | Yes (runtime borrow check) |
//! | [`Mutex<T>`] | Single owner | Yes | Yes (locking) |
//! | [`RwLock<T>`] | Single owner | Yes | Yes (read/write locking) |

/// `Box<T>` — heap allocation, single owner, deterministic drop.
///
/// ```
/// let b = Box::new(42);
/// assert_eq!(*b, 42);
/// ```
pub struct BoxExample;

/// `Rc<T>` — reference-counted shared ownership (single-threaded).
///
/// ```
/// use std::rc::Rc;
/// let a = Rc::new(5);
/// let b = Rc::clone(&a);
/// assert_eq!(Rc::strong_count(&a), 2);
/// ```
pub struct RcExample;

/// `Arc<T>` — atomic reference-counted shared ownership (multi-threaded).
///
/// ```
/// use std::sync::Arc;
/// let a = Arc::new(10);
/// let b = Arc::clone(&a);
/// assert_eq!(Arc::strong_count(&a), 2);
/// ```
pub struct ArcExample;

/// `Cell<T>` — copy-based interior mutability (no borrow check overhead).
///
/// ```
/// use std::cell::Cell;
/// let c = Cell::new(1);
/// c.set(2);
/// assert_eq!(c.get(), 2);
/// ```
pub struct CellExample;

/// `RefCell<T>` — runtime borrow checking. Panics on violation.
///
/// ```
/// use std::cell::RefCell;
/// let r = RefCell::new(vec![1, 2]);
/// r.borrow_mut().push(3);
/// assert_eq!(*r.borrow(), vec![1, 2, 3]);
/// ```
pub struct RefCellExample;

/// `Mutex<T>` — thread-safe locking. `.lock()` returns a `MutexGuard`.
///
/// ```
/// use std::sync::Mutex;
/// let m = Mutex::new(0);
/// *m.lock().unwrap() += 1;
/// assert_eq!(*m.lock().unwrap(), 1);
/// ```
pub struct MutexExample;

/// `RwLock<T>` — multiple readers or one writer.
///
/// ```
/// use std::sync::RwLock;
/// let lock = RwLock::new(vec![1, 2]);
/// {
///     let r = lock.read().unwrap();
///     assert_eq!(r.len(), 2);
/// }
/// lock.write().unwrap().push(3);
/// ```
pub struct RwLockExample;

/// `Pin<P>` — guarantees the pointed-to value won't be moved in memory.
/// Required for self-referential structs and async futures.
///
/// ```
/// use std::pin::Pin;
/// let mut val = 42;
/// let x = Pin::new(&mut val);
/// assert_eq!(*x, 42);
/// ```
pub struct PinExample;
