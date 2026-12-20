use glam::Vec2;

const NONE: usize = usize::MAX;
#[derive(Clone, Copy)]
struct Node {
    lo: Vec2,
    hi: Vec2,
    height: usize,
    children: [usize; 2],
    parent: usize,
    index: usize,
}
impl Node {
    fn span(&self) -> f32 {
        let d = self.hi - self.lo;
        d.x + d.y
    }
    fn cost(&self, item: &Self) -> f32 {
        // A leaf requires an entirely new branch. An internal node only grows.
        let spread = (self.lo - item.lo).max(Vec2::ZERO) + (item.hi - self.hi).max(Vec2::ZERO);
        spread.x + spread.y + if self.height == 0 { self.span() } else { 0. }
    }
}

/// Stable arena slots let a refreshed query remove a single proxy and repair
/// only its ancestors, even if the ECS moved every object to a new index.
pub(super) struct ProxyTree {
    nodes: Vec<Node>,
    free: Vec<usize>,
    root: usize,
}
impl Default for ProxyTree {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            free: Vec::new(),
            root: NONE,
        }
    }
}
impl ProxyTree {
    fn alloc(&mut self, node: Node) -> usize {
        if let Some(i) = self.free.pop() {
            self.nodes[i] = node;
            i
        } else {
            self.nodes.push(node);
            self.nodes.len() - 1
        }
    }
    fn branch(&mut self, slot: usize, a: usize, b: usize) {
        let l = self.nodes[a];
        let r = self.nodes[b];
        self.nodes[a].parent = slot;
        self.nodes[b].parent = slot;
        self.nodes[slot] = Node {
            lo: l.lo.min(r.lo),
            hi: l.hi.max(r.hi),
            height: 1 + l.height.max(r.height),
            children: [a, b],
            parent: self.nodes[slot].parent,
            index: NONE,
        };
    }
    fn balance(&mut self, slot: usize, a: usize, b: usize) -> usize {
        let ha = self.nodes[a].height;
        let hb = self.nodes[b].height;
        if ha.abs_diff(hb) < 2 {
            self.branch(slot, a, b);
            return slot;
        }
        let high = if ha > hb { a } else { b };
        let [mut small, mut large] = self.nodes[high].children;
        if self.nodes[small].height > self.nodes[large].height {
            std::mem::swap(&mut small, &mut large);
        }
        self.nodes[high].parent = self.nodes[slot].parent;
        if high == a {
            self.branch(slot, small, b);
        } else {
            self.branch(slot, a, small);
        }
        self.branch(high, slot, large);
        high
    }
    fn insert(&mut self, at: usize, leaf: usize) -> usize {
        let n = self.nodes[at];
        if n.height != 0 {
            let [a, b] = n.children;
            let ca = self.nodes[a].cost(&self.nodes[leaf]);
            let cb = self.nodes[b].cost(&self.nodes[leaf]);
            // Compare with a new parent here, cancelling the common cost
            // of growing the ancestors. On equality descend to the right.
            if ca.min(cb) <= 2. * n.span() {
                if ca < cb {
                    let child = self.insert(a, leaf);
                    return self.balance(at, child, b);
                }
                let child = self.insert(b, leaf);
                return self.balance(at, a, child);
            }
        }
        let parent = self.alloc(n);
        self.balance(parent, at, leaf)
    }
    pub(super) fn add(
        &mut self,
        index: usize,
        (lo, hi): (Vec2, Vec2),
        initial_static: bool,
    ) -> usize {
        let leaf = self.alloc(Node {
            lo,
            hi,
            height: 0,
            children: [NONE; 2],
            parent: NONE,
            index,
        });
        if self.root == NONE {
            self.root = leaf;
            return leaf;
        }
        // Creating a static/kinematic component installs and then synchronizes
        // its proxy. Re-enabling or moving an existing one inserts only once.
        if initial_static {
            self.root = self.insert(self.root, leaf);
            self.detach(leaf);
        }
        self.root = self.insert(self.root, leaf);
        leaf
    }
    fn detach(&mut self, leaf: usize) {
        let parent = self.nodes[leaf].parent;
        if parent == NONE {
            self.root = NONE;
            return;
        }
        let [a, b] = self.nodes[parent].children;
        let mut next = if a == leaf { b } else { a };
        let mut old = parent;
        self.free.push(parent);
        self.nodes[leaf].parent = NONE;
        let mut ancestor = self.nodes[old].parent;
        while ancestor != NONE {
            let p = ancestor;
            ancestor = self.nodes[p].parent;
            let [a, b] = self.nodes[p].children;
            next = if a == old {
                self.balance(p, next, b)
            } else {
                self.balance(p, a, next)
            };
            old = p;
        }
        self.nodes[next].parent = NONE;
        self.root = next;
    }
    pub(super) fn remove(&mut self, leaf: usize) {
        self.detach(leaf);
        self.free.push(leaf);
    }
    pub(super) fn remap(&mut self, leaf: usize, index: usize) {
        self.nodes[leaf].index = index;
    }
    fn visit(&self, at: usize, out: &mut Vec<usize>) {
        let n = &self.nodes[at];
        if n.height == 0 {
            out.push(n.index);
            return;
        }
        self.visit(n.children[1], out);
        self.visit(n.children[0], out);
    }
    pub(super) fn order(&self, out: &mut Vec<usize>) {
        out.clear();
        if self.root != NONE {
            self.visit(self.root, out);
        }
    }
    #[cfg(test)]
    fn traversal(
        bounds: impl Iterator<Item = (Vec2, Vec2)>,
        dynamic: impl Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut t = Self::default();
        for (i, b) in bounds.enumerate() {
            t.add(i, b, !dynamic(i));
        }
        let mut out = vec![];
        t.order(&mut out);
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_ray_proxy_order() {
        let mut matched = [0; 2];
        for line in include_str!("../testdata/unity_ray_order.txt").lines() {
            let v: Vec<usize> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let (suite, mode, n) = (v[0], v[1], v[2]);
            let has_source = !(suite == 49 && mode == 1);
            let source = has_source.then_some(Vec2::ZERO);
            let targets = (0..n).map(|i| {
                let y = if suite == 85 {
                    ((5 * i + i * i * (mode / 4) + mode) % (mode % 4 + 2)) as f32 * 0.125
                } else if mode == 3 {
                    (i % 3) as f32 * 0.1
                } else {
                    0.
                };
                Vec2::new(3., y)
            });
            let order = ProxyTree::traversal(
                source
                    .into_iter()
                    .chain(targets)
                    .map(|p| (p - Vec2::splat(0.5), p + Vec2::splat(0.5))),
                |_| false,
            );
            let actual: Vec<_> = order
                .iter()
                .filter_map(|i| i.checked_sub(has_source as usize))
                .collect();
            let mut sorted = actual.clone();
            sorted.sort_unstable();
            assert!(sorted.into_iter().eq(0..n));
            if actual == v[3..] {
                matched[(suite == 85) as usize] += 1;
            } else {
                println!("different {suite}/{mode}/{n}: {actual:?}");
            }
        }
        println!("ray ties {matched:?}");
        assert_eq!(matched[0], 44);
        assert_eq!(matched[1], 256);
    }
}
