use std::ops::Range;

const PAGE: usize = 64;

pub(super) struct Heights {
    count: usize,
    base: f32,
    pages: Vec<Option<Box<Page>>>,
    sums: Vec<f64>,
}

struct Page {
    estimates: [f32; PAGE],
    measured: [Option<f32>; PAGE],
}

impl Page {
    fn height(&self, at: usize) -> f32 {
        self.measured[at].unwrap_or(self.estimates[at])
    }

    fn excess(&self, rows: Range<usize>, base: f32) -> f64 {
        rows.map(|at| f64::from(self.height(at)) - f64::from(base))
            .sum()
    }
}

impl Heights {
    pub(super) fn new(
        count: usize,
        base: f32,
        mut estimate: impl FnMut(usize) -> Option<f32>,
    ) -> Self {
        let mut heights = Self {
            count,
            base,
            pages: Vec::new(),
            sums: Vec::new(),
        };
        for index in 0..count {
            if let Some(height) = estimate(index).filter(|height| *height != base) {
                heights.page(index).estimates[index % PAGE] = height;
            }
        }
        heights.sum();
        heights
    }

    pub(super) fn count(&self) -> usize {
        self.count
    }

    pub(super) fn height(&self, index: usize) -> f32 {
        self.page_of(index)
            .map_or(self.base, |page| page.height(index % PAGE))
    }

    pub(super) fn measured(&self, index: usize) -> Option<f32> {
        self.page_of(index)?.measured[index % PAGE]
    }

    pub(super) fn set_estimate(&mut self, index: usize, height: f32) -> bool {
        self.write(index, |page, at| page.estimates[at] = height)
    }

    pub(super) fn measure(&mut self, index: usize, height: f32) -> bool {
        let added = self.measured(index).is_none();
        self.write(index, |page, at| page.measured[at] = Some(height)) || added
    }

    pub(super) fn clear_measurements(&mut self) -> bool {
        let pages = self.pages.iter_mut().flatten();
        let cleared = pages.map(|page| page.measured.iter_mut().filter_map(Option::take).count());
        let changed = cleared.sum::<usize>() > 0;
        if changed {
            self.sum();
        }
        changed
    }

    pub(super) fn top(&self, index: usize) -> f32 {
        let index = index.min(self.count);
        let mut top = f64::from(self.base) * index as f64;
        if !self.sums.is_empty() {
            let mut node = index / PAGE;
            while node > 0 {
                top += self.sums[node];
                node -= node.isolate_lowest_one();
            }
            if let Some(page) = self.page_of(index) {
                top += page.excess(0..index % PAGE, self.base);
            }
        }
        top as f32
    }

    pub(super) fn starting_before(&self, y: f32, inclusive: bool) -> usize {
        if y < 0.0 || (!inclusive && y == 0.0) {
            return 0;
        }
        let base = f64::from(self.base);
        let before = |row: usize, excess: f64| {
            let top = (base * row as f64 + excess) as f32;
            top < y || (inclusive && top == y)
        };
        let (mut row, mut excess) = if !self.sums.is_empty() {
            let (mut page, mut excess) = (0, 0.0);
            let mut step = self.pages.len().next_power_of_two();
            while step > 0 {
                let next = page + step;
                if next <= self.pages.len()
                    && before((next * PAGE).min(self.count), excess + self.sums[next])
                {
                    page = next;
                    excess += self.sums[next];
                }
                step /= 2;
            }
            ((page * PAGE).min(self.count), excess)
        } else if self.base > 0.0 {
            (
                ((f64::from(y) / base) as usize)
                    .saturating_sub(1)
                    .min(self.count),
                0.0,
            )
        } else {
            return self.count;
        };
        while row < self.count && before(row, excess) {
            excess += f64::from(self.height(row)) - base;
            row += 1;
        }
        row
    }

    pub(super) fn item_at(&self, y: f32) -> usize {
        self.starting_before(y, true).saturating_sub(1)
    }

    pub(super) fn next_visible(&self, index: usize) -> usize {
        if index >= self.count || self.height(index) > 0.0 {
            return index.min(self.count);
        }
        let next = self.item_at(self.top(index));
        if self.height(next) > 0.0 {
            next
        } else {
            self.count
        }
    }

    fn page_of(&self, index: usize) -> Option<&Page> {
        self.pages.get(index / PAGE)?.as_deref()
    }

    fn page(&mut self, index: usize) -> &mut Page {
        if self.pages.is_empty() {
            self.pages.resize_with(self.count.div_ceil(PAGE), || None);
            self.sums = vec![0.0; self.pages.len() + 1];
        }
        self.pages[index / PAGE].get_or_insert_with(|| {
            Box::new(Page {
                estimates: [self.base; PAGE],
                measured: [None; PAGE],
            })
        })
    }

    fn write(&mut self, index: usize, write: impl FnOnce(&mut Page, usize)) -> bool {
        if index >= self.count {
            return false;
        }
        let old = self.height(index);
        write(self.page(index), index % PAGE);
        let delta = f64::from(self.height(index)) - f64::from(old);
        let mut node = index / PAGE + 1;
        while delta != 0.0 && node < self.sums.len() {
            self.sums[node] += delta;
            node += node.isolate_lowest_one();
        }
        delta != 0.0
    }

    fn sum(&mut self) {
        self.sums.fill(0.0);
        for node in 1..self.sums.len() {
            if let Some(page) = &self.pages[node - 1] {
                self.sums[node] += page.excess(0..PAGE, self.base);
            }
            let parent = node + node.isolate_lowest_one();
            if parent < self.sums.len() {
                self.sums[parent] += self.sums[node];
            }
        }
    }
}
