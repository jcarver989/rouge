use rouge_editor::Editor;
use rouge_reactive::{KeyedList, ReadSignal, Signal};
use std::hash::Hash;
use std::rc::Rc;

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

    fn estimate_height(&self, _index: usize) -> Option<f32> {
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

    fn estimated<T: Fn(usize) -> f32 + 'static>(self, height: T) -> Estimated<Self, T>
    where
        Self: Sized,
    {
        Estimated {
            source: self,
            height,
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

impl<T: 'static> VirtualSource for ReadSignal<Vec<T>> {
    type Key = usize;

    fn len(&self) -> usize {
        self.with(Vec::len)
    }

    fn key(&self, index: usize) -> Option<usize> {
        (index < VirtualSource::len(self)).then_some(index)
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        Some(*key)
    }
}

impl<T: 'static> VirtualItems<T> for ReadSignal<Vec<T>> {
    fn with_item<U>(&self, index: usize, f: impl FnOnce(&T) -> U) -> Option<U> {
        self.with(|items| items.get(index).map(f))
    }
}

impl<T: 'static> VirtualSource for Signal<Vec<T>> {
    type Key = usize;

    fn len(&self) -> usize {
        VirtualSource::len(&self.read_only())
    }

    fn key(&self, index: usize) -> Option<usize> {
        self.read_only().key(index)
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        Some(*key)
    }
}

impl<T: 'static> VirtualItems<T> for Signal<Vec<T>> {
    fn with_item<U>(&self, index: usize, f: impl FnOnce(&T) -> U) -> Option<U> {
        self.read_only().with_item(index, f)
    }
}

impl VirtualSource for Signal<Editor> {
    type Key = usize;

    fn len(&self) -> usize {
        self.with(|editor| editor.document().block_count())
    }

    fn key(&self, index: usize) -> Option<usize> {
        Some(index)
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        Some(*key)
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

impl<T: 'static> VirtualSource for VirtualFn<T> {
    type Key = usize;

    fn len(&self) -> usize {
        (self.count)()
    }

    fn key(&self, index: usize) -> Option<usize> {
        (index < self.len()).then_some(index)
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        Some(*key)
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

    fn estimate_height(&self, index: usize) -> Option<f32> {
        self.source.estimate_height(index)
    }
}

pub struct Estimated<T, U> {
    source: T,
    height: U,
}

impl<T: VirtualSource, U: Fn(usize) -> f32 + 'static> VirtualSource for Estimated<T, U> {
    type Key = T::Key;

    fn len(&self) -> usize {
        self.source.len()
    }

    fn key(&self, index: usize) -> Option<T::Key> {
        self.source.key(index)
    }

    fn entry(&self, index: usize) -> Option<(T::Key, u64)> {
        self.source.entry(index)
    }

    fn index_of(&self, key: &T::Key) -> Option<usize> {
        self.source.index_of(key)
    }

    fn estimate_height(&self, index: usize) -> Option<f32> {
        Some((self.height)(index))
    }
}
