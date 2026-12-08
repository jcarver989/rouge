use crate::prop::PropFrom;
use rouge_reactive::{KeyedList, Signal};
use std::hash::Hash;
use std::rc::Rc;

#[derive(Clone)]
pub enum RowHeight {
    Uniform(f32),
    Each(Rc<dyn Fn(usize) -> f32>),
}

impl PartialEq for RowHeight {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (RowHeight::Uniform(height), RowHeight::Uniform(other)) => height == other,
            (RowHeight::Each(height), RowHeight::Each(other)) => Rc::ptr_eq(height, other),
            _ => false,
        }
    }
}

impl PropFrom<f32> for RowHeight {
    fn prop_from(height: f32) -> Self {
        RowHeight::Uniform(height)
    }
}

impl<T: Fn(usize) -> f32 + 'static> PropFrom<T> for RowHeight {
    fn prop_from(height: T) -> Self {
        RowHeight::Each(Rc::new(height))
    }
}

pub trait VirtualSource: 'static {
    type Key: Clone + Eq + Hash + 'static;

    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn key(&self, index: usize) -> Option<Self::Key>;

    fn entry(&self, index: usize) -> Option<(Self::Key, u64)> {
        Some((self.key(index)?, 0))
    }

    fn index_of(&self, _key: &Self::Key) -> Option<usize> {
        None
    }

    fn keyed<T: Clone + Eq + Hash + 'static, U: Fn(usize) -> T + 'static>(
        self,
        key: U,
    ) -> Keyed<Self, U>
    where
        Self: Sized,
    {
        Keyed { source: self, key }
    }

    fn revised<T: Fn(usize) -> u64 + 'static>(self, revision: T) -> Revised<Self, T>
    where
        Self: Sized,
    {
        Revised {
            source: self,
            revision,
        }
    }
}

pub trait VirtualItems<T>: VirtualSource {
    fn with_item<U>(&self, index: usize, f: impl FnOnce(&T) -> U) -> Option<U>;
}

impl<T: Fn() -> usize + 'static> VirtualSource for T {
    type Key = usize;

    fn len(&self) -> usize {
        self()
    }

    fn key(&self, index: usize) -> Option<usize> {
        Some(index)
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        Some(*key)
    }
}

impl<T: Clone + Eq + Hash + 'static, U: 'static> VirtualSource for KeyedList<T, U> {
    type Key = T;

    fn len(&self) -> usize {
        KeyedList::len(self)
    }

    fn key(&self, index: usize) -> Option<T> {
        self.order().with(|order| order.get(index).cloned())
    }

    fn entry(&self, index: usize) -> Option<(T, u64)> {
        self.order().with(|order| order.entry(index).cloned())
    }

    fn index_of(&self, key: &T) -> Option<usize> {
        self.order().with(|order| order.index_of(key))
    }
}

impl<T: Clone + Eq + Hash + 'static, U: 'static> VirtualItems<U> for KeyedList<T, U> {
    fn with_item<V>(&self, index: usize, f: impl FnOnce(&U) -> V) -> Option<V> {
        let key = self
            .order()
            .with_untracked(|order| order.get(index).cloned())?;
        KeyedList::with(self, &key, f)
    }
}

macro_rules! indexed {
    ($source:ty, $len:expr $(, $param:ident)?) => {
        impl<T: 'static $(, $param: 'static)?> VirtualSource for $source {
            type Key = usize;

            fn len(&self) -> usize {
                $len(self)
            }

            fn key(&self, index: usize) -> Option<usize> {
                (index < self.len()).then_some(index)
            }

            fn index_of(&self, key: &usize) -> Option<usize> {
                Some(*key)
            }
        }
    };
}

indexed!(Signal<Vec<T>, U>, |rows: &Self| rows.with(Vec::len), U);
indexed!(VirtualFn<T>, |rows: &Self| (rows.count)());

impl<T: 'static, U: 'static> VirtualItems<T> for Signal<Vec<T>, U> {
    fn with_item<V>(&self, index: usize, f: impl FnOnce(&T) -> V) -> Option<V> {
        self.with(|items| items.get(index).map(f))
    }
}

pub struct VirtualFn<T> {
    count: Rc<dyn Fn() -> usize>,
    item: Rc<dyn Fn(usize) -> T>,
}

impl<T> Clone for VirtualFn<T> {
    fn clone(&self) -> Self {
        VirtualFn {
            count: self.count.clone(),
            item: self.item.clone(),
        }
    }
}

pub fn virtual_items<T>(
    count: impl Fn() -> usize + 'static,
    item: impl Fn(usize) -> T + 'static,
) -> VirtualFn<T> {
    VirtualFn {
        count: Rc::new(count),
        item: Rc::new(item),
    }
}

impl<T: 'static> VirtualItems<T> for VirtualFn<T> {
    fn with_item<U>(&self, index: usize, f: impl FnOnce(&T) -> U) -> Option<U> {
        (index < self.len()).then(|| f(&(self.item)(index)))
    }
}

pub struct Keyed<T, U> {
    source: T,
    key: U,
}

impl<T: VirtualSource, U: Fn(usize) -> V + 'static, V: Clone + Eq + Hash + 'static> VirtualSource
    for Keyed<T, U>
{
    type Key = V;

    fn len(&self) -> usize {
        self.source.len()
    }

    fn key(&self, index: usize) -> Option<V> {
        Some((self.key)(index))
    }
}

pub struct Revised<T, U> {
    source: T,
    revision: U,
}

impl<T: VirtualSource, U: Fn(usize) -> u64 + 'static> VirtualSource for Revised<T, U> {
    type Key = T::Key;

    fn len(&self) -> usize {
        self.source.len()
    }

    fn key(&self, index: usize) -> Option<T::Key> {
        self.source.key(index)
    }

    fn entry(&self, index: usize) -> Option<(T::Key, u64)> {
        Some((self.source.key(index)?, (self.revision)(index)))
    }

    fn index_of(&self, key: &T::Key) -> Option<usize> {
        self.source.index_of(key)
    }
}
