//! What a window may keep between asks (C206): a thing derived from the
//! search, found again only by a key equal to everything it was derived
//! from.
//!
//! A window keeps four (`crate::Window`): the corpus, in the search's own
//! holder; the league's listing; the league's places counted under the
//! query; and the list of values the rows carry under the query, the
//! order and the columns a person added (`crate::columns::Values`),
//! apart from the counts so that a change of order or of the columns
//! does not count the places again. Beside them it keeps the leagues the
//! store holds, under the store and its facts revision, the facts half of
//! every basis (C98): a form that makes no query stands at no corpus,
//! and its document offers them too.
//!
//! The ruling is held by what cannot be written here, not by a reader's
//! care:
//!
//! - **No maker reads what its key does not hold.** [`Kept::of`] takes
//!   what the thing is made from, `from`, and a maker that is a plain
//!   function of it: a `fn`, which a closure that captures anything is
//!   not. The key is `from`'s own ([`Source::key`]), and a tuple's key is
//!   its parts' keys, so an input added to a maker is an
//!   input added to the key, or the call does not compile.
//! - **No code decides when a kept thing is dropped.** A slot has no
//!   `clear`: what it holds is replaced when another key asks, and never
//!   otherwise.
//! - **No kept thing holds a word of time.** The time of an ask is no
//!   [`Source`], so no maker can be handed it. A kept thing holds facts
//!   at a basis (an epoch, a count), and the document says their ages at
//!   its own time.
//!
//! The one place a partial key can still be written is an impl of
//! [`Source`]: each is a line, and they stand together below.

use std::sync::Arc;

use acquisition_search::corpus::{Basis, Corpus};

/// What a kept thing may be made from: a value that says what it is
/// equal to. Two sources with equal keys make equal things.
pub trait Source {
    type Key: PartialEq;

    fn key(&self) -> Self::Key;
}

/// A corpus is what its basis says it is (C98, one basis per answer).
impl Source for &Corpus {
    type Key = Basis;

    fn key(&self) -> Basis {
        self.basis.clone()
    }
}

impl Source for &Arc<Corpus> {
    type Key = Basis;

    fn key(&self) -> Basis {
        self.basis.clone()
    }
}

/// A text is its characters.
impl Source for &str {
    type Key = String;

    fn key(&self) -> String {
        (*self).to_string()
    }
}

impl<A: Source, B: Source> Source for (A, B) {
    type Key = (A::Key, B::Key);

    fn key(&self) -> Self::Key {
        (self.0.key(), self.1.key())
    }
}

impl<A: Source, B: Source, C: Source> Source for (A, B, C) {
    type Key = (A::Key, B::Key, C::Key);

    fn key(&self) -> Self::Key {
        (self.0.key(), self.1.key(), self.2.key())
    }
}

impl<A: Source, B: Source, C: Source, D: Source> Source for (A, B, C, D) {
    type Key = (A::Key, B::Key, C::Key, D::Key);

    fn key(&self) -> Self::Key {
        (self.0.key(), self.1.key(), self.2.key(), self.3.key())
    }
}

/// One kept thing, with the key it was made from.
#[derive(Debug)]
pub struct Kept<K, V> {
    slot: Option<(K, V)>,
}

impl<K, V> Default for Kept<K, V> {
    fn default() -> Self {
        Kept { slot: None }
    }
}

impl<K: PartialEq, V> Kept<K, V> {
    /// The thing made from `from`: the one kept where it was made from
    /// an equal `from`, else made now by `make` and kept in its place.
    /// The thing kept before is let go before the new one is made, so
    /// the slot never holds two; a maker that fails keeps nothing.
    pub fn of<S, E>(&mut self, from: S, make: fn(S) -> Result<V, E>) -> Result<&V, E>
    where
        S: Source<Key = K>,
    {
        let key = from.key();
        let kept = match self.slot.take() {
            Some((held, thing)) if held == key => (held, thing),
            _ => (key, make(from)?),
        };
        Ok(&self.slot.insert(kept).1)
    }
}

#[cfg(test)]
mod tests {
    use super::{Kept, Source};

    /// A source that counts how often it was made from.
    struct Counted<'a>(&'a str, &'a std::cell::Cell<usize>);

    impl Source for Counted<'_> {
        type Key = String;

        fn key(&self) -> String {
            self.0.to_string()
        }
    }

    fn length(from: Counted) -> Result<usize, String> {
        from.1.set(from.1.get() + 1);
        match from.0 {
            "refused" => Err("refused".to_string()),
            text => Ok(text.len()),
        }
    }

    #[test]
    fn c206_a_kept_thing_is_found_by_an_equal_key_and_made_again_by_any_other() {
        let made = std::cell::Cell::new(0);
        let mut kept: Kept<String, usize> = Kept::default();
        assert_eq!(kept.of(Counted("one", &made), length), Ok(&3));
        assert_eq!(kept.of(Counted("one", &made), length), Ok(&3));
        assert_eq!(made.get(), 1, "an equal key makes nothing");
        assert_eq!(kept.of(Counted("three", &made), length), Ok(&5));
        assert_eq!(made.get(), 2);
        // one slot: the first key's thing was let go
        assert_eq!(kept.of(Counted("one", &made), length), Ok(&3));
        assert_eq!(made.get(), 3);
    }

    #[test]
    fn c206_a_maker_that_fails_keeps_nothing() {
        let made = std::cell::Cell::new(0);
        let mut kept: Kept<String, usize> = Kept::default();
        assert_eq!(kept.of(Counted("one", &made), length), Ok(&3));
        assert_eq!(
            kept.of(Counted("refused", &made), length),
            Err("refused".to_string())
        );
        assert_eq!(kept.of(Counted("one", &made), length), Ok(&3));
        assert_eq!(made.get(), 3, "the thing kept before a failure is gone");
    }

    #[test]
    fn c206_a_pairs_key_is_both_its_parts_keys() {
        assert_eq!(("a", "b").key(), ("a".to_string(), "b".to_string()));
        assert_ne!(("a", "b").key(), ("a", "c").key());
        assert_ne!(("a", "b", "c").key(), ("a", "b", "d").key());
    }
}
