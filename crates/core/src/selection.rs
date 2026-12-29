//! The items ticked in the gallery, by id, so it survives re-sorting.

use std::collections::HashSet;

#[derive(Debug, Default, Clone)]
pub struct Selection {
    ids: HashSet<i64>,
    /// Where a Shift range starts: the item last clicked without Shift.
    anchor: Option<i64>,
}

impl Selection {
    pub fn ids(&self) -> &HashSet<i64> {
        &self.ids
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn contains(&self, id: i64) -> bool {
        self.ids.contains(&id)
    }

    pub fn anchor(&self) -> Option<i64> {
        self.anchor
    }

    /// Tick or untick one item.
    pub fn toggle(&mut self, id: i64) {
        if !self.ids.remove(&id) {
            self.ids.insert(id);
        }
        self.anchor = Some(id);
    }

    /// Shift + click: tick everything from the anchor to `to`, in the order
    /// shown. `fallback` is the start when there is no anchor in `order`.
    pub fn extend(&mut self, order: &[i64], to: i64, fallback: Option<i64>) {
        let position = |id: i64| order.iter().position(|&o| o == id);
        let Some(end) = position(to) else { return };
        let from = self.anchor.and_then(position).or_else(|| fallback.and_then(position)).unwrap_or(end);
        self.ids.extend(&order[from.min(end)..=from.max(end)]);
        self.anchor = Some(order[from]);
    }

    pub fn select_all(&mut self, order: &[i64]) {
        self.ids.extend(order);
    }

    /// Forget items that are no longer shown, so nothing hidden gets deleted.
    pub fn retain_shown(&mut self, order: &[i64]) {
        if self.ids.is_empty() && self.anchor.is_none() {
            return;
        }
        let shown: HashSet<i64> = order.iter().copied().collect();
        self.ids.retain(|id| shown.contains(id));
        self.anchor = self.anchor.filter(|id| shown.contains(id));
    }

    pub fn clear(&mut self) {
        self.ids.clear();
        self.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDER: [i64; 6] = [10, 20, 30, 40, 50, 60];

    fn picked(s: &Selection) -> Vec<i64> {
        ORDER.iter().copied().filter(|&id| s.contains(id)).collect()
    }

    #[test]
    fn toggle_and_shift_range_both_directions() {
        let mut s = Selection::default();
        s.toggle(20);
        s.extend(&ORDER, 40, None);
        assert_eq!(picked(&s), [20, 30, 40]);
        // The anchor stays put, so a second Shift click goes the other way.
        s.extend(&ORDER, 10, None);
        assert_eq!(picked(&s), [10, 20, 30, 40]);
        s.toggle(30);
        assert_eq!(picked(&s), [10, 20, 40]);
    }

    #[test]
    fn shift_without_an_anchor() {
        let mut s = Selection::default();
        s.extend(&ORDER, 40, Some(30));
        assert_eq!(picked(&s), [30, 40]);
        s.clear();
        s.extend(&ORDER, 50, None);
        assert_eq!(picked(&s), [50]);
        s.extend(&ORDER, 999, None);
        assert_eq!(picked(&s), [50]);
    }

    #[test]
    fn hidden_items_are_dropped() {
        let mut s = Selection::default();
        s.select_all(&ORDER);
        s.toggle(60);
        s.retain_shown(&[20, 30]);
        assert_eq!(picked(&s), [20, 30]);
        assert_eq!(s.len(), 2);
        assert_eq!(s.anchor(), None);
    }
}
