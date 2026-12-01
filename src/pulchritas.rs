// SPDX-License-Identifier: BSD-3-Clause
// Copyright 2024-2026 UxuginPython
pub trait Get<T> {
    fn get(&self) -> T;
}
pub trait Give<T> {
    fn give(&mut self, input: T);
}
pub trait Update {
    fn update(&mut self);
}
pub mod wrappers {
    #[repr(transparent)]
    pub struct Normal<T>(pub T);
    #[repr(transparent)]
    pub struct Undirected<T>(pub T);
}
pub mod upstream_modifier {
    use super::*;
    pub struct RemoveUndirectedWrapper<S> {
        upstream: S,
    }
    //TODO: implement everything
}
pub mod downstream_modifiers {
    use super::*;
    ///Example downstream modifier. Use a real `Integral` stream for actual use.
    pub struct RectangularSum<T, S> {
        upstream: S,
        sum: T,
    }
    impl<T: core::ops::AddAssign, S: Get<T>> Update for RectangularSum<T, S> {
        fn update(&mut self) {
            self.sum += self.upstream.get();
        }
    }
    impl<T: Copy, S> Get<T> for RectangularSum<T, S> {
        fn get(&self) -> T {
            self.sum
        }
    }
    impl<T, U, S: Give<wrappers::Normal<U>>> Give<wrappers::Normal<U>> for RectangularSum<T, S> {
        fn give(&mut self, input: wrappers::Normal<U>) {
            self.upstream.give(input);
        }
    }
}
