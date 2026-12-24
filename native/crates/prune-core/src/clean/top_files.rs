//! The largest few files a rule would take, kept while walking (3.x
//! `lib/topFiles.js`).
//!
//! Preview shows a per-file list, and a rule can match millions of files (a
//! shader cache, a profile-wide search), so the list is built as the walk goes
//! and never holds more than `limit` entries: a min-heap by size, where a file
//! smaller than the smallest kept is rejected with one comparison. The rule's
//! true count and total come from the walk itself, not from this.
use serde::Serialize;

/// How many files a rule's preview lists.
pub const FILE_LIST_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TopFile {
    pub path: String,
    #[serde(rename = "sizeBytes")]
    pub size_bytes: u64,
}

/// A min-heap by size: `heap[0]` is the smallest kept.
#[derive(Debug, Clone)]
pub struct TopFiles {
    limit: usize,
    heap: Vec<TopFile>,
}

impl Default for TopFiles {
    fn default() -> Self {
        TopFiles::new(FILE_LIST_LIMIT)
    }
}

impl TopFiles {
    pub fn new(limit: usize) -> Self {
        TopFiles { limit, heap: Vec::new() }
    }

    fn up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) >> 1;
            if self.heap[parent].size_bytes <= self.heap[i].size_bytes {
                break;
            }
            self.heap.swap(parent, i);
            i = parent;
        }
    }

    fn down(&mut self, mut i: usize) {
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut smallest = i;
            if l < self.heap.len() && self.heap[l].size_bytes < self.heap[smallest].size_bytes {
                smallest = l;
            }
            if r < self.heap.len() && self.heap[r].size_bytes < self.heap[smallest].size_bytes {
                smallest = r;
            }
            if smallest == i {
                break;
            }
            self.heap.swap(i, smallest);
            i = smallest;
        }
    }

    /// Offers a file. One no bigger than the smallest kept is rejected when the
    /// list is full (`>`, not `>=`, as 3.x has it).
    pub fn add(&mut self, path: &str, size_bytes: u64) {
        if self.limit == 0 {
            return;
        }
        if self.heap.len() < self.limit {
            self.heap.push(TopFile { path: path.to_owned(), size_bytes });
            let last = self.heap.len() - 1;
            self.up(last);
        } else if size_bytes > self.heap[0].size_bytes {
            self.heap[0] = TopFile { path: path.to_owned(), size_bytes };
            self.down(0);
        }
    }

    /// Biggest first.
    pub fn to_vec(&self) -> Vec<TopFile> {
        let mut all = self.heap.clone();
        // Stable, so equal sizes keep their heap order as 3.x's sort does.
        all.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
        all
    }
}

/// The union of several actions' lists, capped and biggest first. A missing
/// list is skipped.
pub fn merge_top_files(lists: &[Option<&[TopFile]>], limit: usize) -> Vec<TopFile> {
    let mut top = TopFiles::new(limit);
    for list in lists.iter().flatten() {
        for file in *list {
            top.add(&file.path, file.size_bytes);
        }
    }
    top.to_vec()
}
