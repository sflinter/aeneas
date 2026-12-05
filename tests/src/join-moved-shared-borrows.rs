//@ [!lean] skip

//! Regression tests for an internal error when joining the contexts after a
//! branching.
//!
//! In all the functions below, a value whose type contains *shared* borrows
//! (and no mutable borrows) is moved in one branch and not in the other. When
//! joining, the value which is moved in only one of the branches is converted
//! to a region abstraction, while the place which receives it is joined with
//! a different value, which introduces a second region abstraction for the
//! same symbolic value. Those two abstractions get merged when collapsing the
//! joined context. We used to introduce an output in the continuation of the
//! first abstraction but not of the second, with the consequence that the
//! marker of this output was never eliminated, leading to:
//!
//! "Internal error, please file an issue" (InterpReduceCollapse, sanity check
//! that there are no markers remaining after the collapse).

pub enum State {
    A { c: &'static u32 },
    B,
}

fn get(s: &State) -> &State {
    s
}

/// Minimal case: the borrows are for the static region.
pub fn move_in_one_branch_static(s: &mut State, b: bool, current: State) -> &State {
    *s = if b { current } else { State::B };
    get(s)
}

pub enum StateRef<'a> {
    A { c: &'a u32 },
    B,
}

fn get_ref<'a, 'b>(s: &'b StateRef<'a>) -> &'b StateRef<'a> {
    s
}

/// Same as above, with a region parameter rather than the static region.
pub fn move_in_one_branch<'a, 'b>(
    s: &'b mut StateRef<'a>,
    b: bool,
    current: StateRef<'a>,
) -> &'b StateRef<'a> {
    *s = if b { current } else { StateRef::B };
    get_ref(s)
}

/// The pattern which originally triggered the issue: a state machine which
/// takes its current state, computes the next state from it, then returns a
/// view over the updated state.
pub struct Machine {
    pub state: State,
}

impl Machine {
    fn take(&mut self) -> State {
        std::mem::replace(&mut self.state, State::B)
    }

    fn output(&self) -> &State {
        &self.state
    }

    pub fn advance(&mut self, input: Option<&'static u32>) -> &State {
        let current = self.take();
        self.state = match input {
            None => current,
            Some(c) => State::A { c },
        };
        self.output()
    }
}
