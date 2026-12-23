//! Bounds on the memory and work of a running program.
//!
//! The step budget ([`crate::interp`]) stops endless loops, but one step can be expensive:
//! doubling a string forty times, or searching a huge array. Submitted code also runs on the
//! server, where a program must never be able to exhaust memory, so:
//!
//! - every operation whose cost depends on the size of its values **charges** that size
//!   here (roughly one unit per byte or element touched), *before* allocating when the
//!   result can be much larger than the inputs. Past [`LIMIT`], the program stops with
//!   [`crate::error::ErrorKind::TooMuchMemory`];
//! - walking nested values (printing, comparing, copying) stops [`MAX_NESTED`] levels down,
//!   so arrays that contain themselves are harmless;
//! - arrays and dictionaries are registered and emptied one by one at the end of the run
//!   ([`Run`]): cycles do not leak, and freeing a deep structure does not recurse.
//!
//! The state is per thread: a program runs from start to end on one thread.

use crate::value::Val;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// Units a program may charge: about 64 MB.
pub const LIMIT: u64 = 64_000_000;

/// Deepest level reached inside nested arrays and dictionaries.
pub const MAX_NESTED: u32 = 50;

/// An array or dictionary, as registered for clean-up.
enum Container {
    Array(Rc<RefCell<Vec<Val>>>),
    Dict(Rc<RefCell<Vec<(Val, Val)>>>),
}

thread_local! {
    static USED: Cell<u64> = const { Cell::new(0) };
    static NESTED: Cell<u32> = const { Cell::new(0) };
    /// The containers of the current run; dead when no run is in progress.
    static POOL: RefCell<Weak<RefCell<Vec<Container>>>> = const { RefCell::new(Weak::new()) };
}

/// Charges `units`. Returns `false` once the limit is passed: the caller then gives up, and
/// the interpreter reports the error.
#[must_use]
pub fn charge(units: usize) -> bool {
    USED.with(|u| {
        u.set(u.get().saturating_add(units as u64));
        u.get() <= LIMIT
    })
}

/// Whether the limit is passed.
pub fn exceeded() -> bool {
    USED.with(Cell::get) > LIMIT
}

/// Starts counting from zero (each run of a script has its own allowance).
pub fn reset() {
    USED.with(|u| u.set(0));
}

/// Runs `f` one level down inside a nested value, or returns `None` (and stops the program)
/// when that is too deep.
pub fn nested<T>(f: impl FnOnce() -> T) -> Option<T> {
    let depth = NESTED.with(Cell::get);
    if depth >= MAX_NESTED || !charge(8) {
        USED.with(|u| u.set(LIMIT + 1));
        return None;
    }
    NESTED.with(|n| n.set(depth + 1));
    let result = f();
    NESTED.with(|n| n.set(depth));
    Some(result)
}

fn register(c: Container) {
    if let Some(pool) = POOL.with(|p| p.borrow().upgrade()) {
        pool.borrow_mut().push(c);
    }
}

/// Registers a new array.
pub fn register_array(a: &Rc<RefCell<Vec<Val>>>) {
    register(Container::Array(Rc::clone(a)));
}

/// Registers a new dictionary.
pub fn register_dict(d: &Rc<RefCell<Vec<(Val, Val)>>>) {
    register(Container::Dict(Rc::clone(d)));
}

/// While it lives, new containers are registered; dropping it empties them. Values made
/// during a run must not be used after it.
pub struct Run {
    pool: Rc<RefCell<Vec<Container>>>,
    outer: Weak<RefCell<Vec<Container>>>,
}

impl Run {
    /// Starts a run (runs may be nested).
    pub fn start() -> Self {
        let pool = Rc::new(RefCell::new(Vec::new()));
        let outer = POOL.with(|p| p.replace(Rc::downgrade(&pool)));
        NESTED.with(|n| n.set(0));
        Self { pool, outer }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        POOL.with(|p| p.replace(std::mem::take(&mut self.outer)));
        // Every container is still held by the pool, so emptying one never frees another:
        // no recursion, however deep the nesting.
        for c in self.pool.borrow().iter() {
            match c {
                Container::Array(a) => drop(a.take()),
                Container::Dict(d) => drop(d.take()),
            }
        }
    }
}
