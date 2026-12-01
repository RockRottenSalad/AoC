
use std::cmp::Ordering;

pub struct TileWithPriority { pub pos: (i32,i32,i32), pub prio: i32 }
impl Eq for TileWithPriority {}
impl PartialEq for TileWithPriority {
    fn eq(&self, other: &Self) -> bool {self.prio == other.prio}
}
impl Ord for TileWithPriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.prio.cmp(&other.prio);
    }
}

impl PartialOrd for TileWithPriority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(other));
    }
}
