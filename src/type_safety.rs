//! Type safety — using the type system to prevent bugs at compile time.
//!
//! Prefer domain-specific types over primitives like `bool`, `u8`, or `Option`
//! to convey intent and enforce invariants statically.

/// Custom types over `bool` — convey meaning at the call site.
///
/// ```
/// enum Size { Small, Medium, Large, ExtraLarge }
/// enum Shape { Round, Square }
///
/// impl From<Size> for u8 {
///     fn from(value: Size) -> Self {
///         match value {
///             Size::Small => 37,
///             Size::Medium => 39,
///             Size::Large => 42,
///             Size::ExtraLarge => 45,
///         }
///     }
/// }
///
/// struct Widget { size: u8, shape: Shape }
/// fn make_widget(size: Size, shape: Shape) -> Widget {
///     Widget {
///         size: size.into(),
///         shape,
///     }
/// }
/// let _ = make_widget(Size::Small, Shape::Round);
/// ```
pub struct CustomTypeArgs;

/// Newtypes distinguish values that share a representation.
///
/// ```
/// struct Celsius(f64);
/// struct Fahrenheit(f64);
///
/// fn to_f(c: Celsius) -> Fahrenheit {
///     Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
/// }
/// assert_eq!(to_f(Celsius(0.0)).0, 32.0);
/// ```
pub struct NewtypeDistinction;

/// `#[non_exhaustive]` structs — adding fields later is not a `SemVer` break.
///
/// ```rust
/// #[non_exhaustive]
/// struct Config { pub timeout: u64 }
///
/// // downstream must use `..` to construct:
/// let c = Config { timeout: 30, ..Config { timeout: 0 } };
/// assert_eq!(c.timeout, 30);
/// ```
pub struct NonExhaustiveStruct;

/// Enum flags use `bitflags`, not `enum` — a set of options, not a single choice.
///
/// ```
/// struct Flags(u32);
/// impl Flags {
///     const READ: Flags = Flags(0b001);
///     const WRITE: Flags = Flags(0b010);
///     fn contains(&self, f: Flags) -> bool { (self.0 & f.0) != 0 }
/// }
/// let f = Flags::READ;
/// assert!(f.contains(Flags::READ));
/// ```
pub struct Bitflags;

/// Builder pattern — complex construction broken into steps.
///
/// ```
/// struct QueryBuilder { table: String, limit: Option<usize> }
/// impl QueryBuilder {
///     fn new(table: &str) -> Self { Self { table: table.into(), limit: None } }
///     fn limit(mut self, n: usize) -> Self { self.limit = Some(n); self }
///     fn build(self) -> String {
///         match self.limit {
///             Some(n) => format!("SELECT * FROM {} LIMIT {n}", self.table),
///             None => format!("SELECT * FROM {}", self.table),
///         }
///     }
/// }
/// let q = QueryBuilder::new("users").limit(10).build();
/// assert_eq!(q, "SELECT * FROM users LIMIT 10");
/// ```
pub struct Builder;

/// Non-consuming builder — methods take `&mut self`, return `&mut Self`.
///
/// ```
/// struct CmdBuilder { args: Vec<String> }
/// impl CmdBuilder {
///     fn new() -> Self { Self { args: Vec::new() } }
///     fn arg(&mut self, a: &str) -> &mut Self { self.args.push(a.into()); self }
///     fn run(&self) -> Vec<String> { self.args.clone() }
/// }
/// let mut b = CmdBuilder::new();
/// b.arg("foo").arg("bar");
/// assert_eq!(b.run(), vec!["foo", "bar"]);
/// ```
pub struct NonConsumingBuilder;

/// Consuming builder — methods take `self`, return `Self`.
///
/// ```
/// struct Task { name: String, stdout: Option<String> }
/// struct TaskBuilder { name: String, stdout: Option<String> }
/// impl TaskBuilder {
///     fn new(name: &str) -> Self { Self { name: name.into(), stdout: None } }
///     fn stdout(mut self, path: &str) -> Self { self.stdout = Some(path.into()); self }
///     fn build(self) -> Task { Task { name: self.name, stdout: self.stdout } }
/// }
/// let t = TaskBuilder::new("job").stdout("/dev/null").build();
/// assert_eq!(t.name, "job");
/// ```
pub struct ConsumingBuilder;

/// Typestate --ensures safety at compile time.
///
/// ```
/// #[derive(Default)]
/// struct Post<State> {
///     title: String,
///     content: Option<String>,
///     _marker: std::marker::PhantomData<State>,
/// }
///
/// #[derive(Default)]
/// struct Draft;
///
/// #[derive(Default)]
/// struct PendingReview;
///
/// #[derive(Default)]
/// struct Published;
///
/// impl<State: Default> Post<State> {
///     fn new(title: String, content: Option<String>) -> Self {
///         Self {
///             title,
///             content,
///             ..Default::default()
///         }
///     }
///
///     fn typestate(&self) -> &'static str {
///         std::any::type_name::<Self>()
///     }
/// }
///
/// impl Post<Draft> {
///     fn new_draft(title: &str) -> Self {
///         Self::new(title.to_string(), None)
///     }
///
///     fn add_content(mut self, content: &str) -> Self {
///         self.content = Some(content.to_string());
///         self
///     }
///
///     fn request_review(self) -> Post<PendingReview> {
///         Post::new(self.title, self.content)
///     }
/// }
///
/// impl Post<PendingReview> {
///     fn approve(self) -> Result<Post<Published> , Post<Draft>> {
///         if self.title.is_empty() {
///             println!("title is empty!");
///             return Err(self.reject());
///         }
///         if self.content.is_none() {
///             println!("content is none!");
///             return Err(self.reject());
///         }
///         Ok(Post::new(self.title, self.content))
///     }
///
///     fn reject(self) -> Post<Draft> {
///         Post::new(self.title, self.content)
///     }
/// }
///
/// impl Post<Published> {
///     fn title(&self) -> &str { &self.title }
///     fn content(&self) -> &str { &self.content.as_deref().unwrap_or("") }
/// }
///
/// let draft_post = Post::new_draft("Typestate pattern").add_content("TypeState ensures safety at compile time.");
/// let review_post = draft_post.request_review();
/// match review_post.approve() {
///     Ok(published_post) => println!("{} - {}", published_post.title(), published_post.content()),
///     Err(draft_post) => println!("publish failed! {}", draft_post.typestate()),
/// }
/// ```
pub struct TypeState;
