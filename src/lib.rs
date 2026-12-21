use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

pub trait WorldAccess {
    fn get_block_id(&self, pos: BlockPos) -> Option<&str>;
    fn break_block_drop(&mut self, pos: BlockPos) -> bool;
}

pub fn is_log_block(block_id: &str) -> bool {
    block_id.ends_with("_log")
        || block_id.ends_with("_wood")
        || block_id.contains("stem")
        || block_id.contains("hyphae")
}

pub fn is_axe_tool(tool_id: Option<&str>) -> bool {
    match tool_id {
        Some(id) => id.ends_with("_axe"),
        None => false,
    }
}

pub fn collect_connected_logs<W: WorldAccess>(
    world: &W,
    origin: BlockPos,
    max_blocks: usize,
) -> Vec<BlockPos> {
    let Some(origin_id) = world.get_block_id(origin) else {
        return Vec::new();
    };
    if !is_log_block(origin_id) {
        return Vec::new();
    }

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut result = Vec::new();

    visited.insert(origin);
    queue.push_back(origin);

    let offsets: [(i32, i32, i32); 26] = [
        (-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1),
        (-1, 1, 0), (1, 1, 0), (0, 1, -1), (0, 1, 1), (-1, 1, -1), (1, 1, 1),
        (-1, 0, -1), (1, 0, 1), (-1, 0, 1), (1, 0, -1), (-1, -1, 0), (1, -1, 0),
        (0, -1, -1), (0, -1, 1), (-1, -1, -1), (1, -1, 1), (-1, -1, 1), (1, -1, -1),
        (-1, 1, 1), (1, -1, -1),
    ];

    while let Some(pos) = queue.pop_front() {
        if result.len() >= max_blocks {
            break;
        }
        result.push(pos);

        for (dx, dy, dz) in offsets {
            let next = BlockPos {
                x: pos.x + dx,
                y: pos.y + dy,
                z: pos.z + dz,
            };
            if visited.contains(&next) {
                continue;
            }
            if let Some(id) = world.get_block_id(next) {
                if id == origin_id {
                    visited.insert(next);
                    queue.push_back(next);
                }
            }
        }
    }

    result
}

pub fn on_block_broken<W: WorldAccess>(
    world: &mut W,
    origin: BlockPos,
    tool_id: Option<&str>,
    require_axe: bool,
    max_logs: usize,
) -> usize {
    if require_axe && !is_axe_tool(tool_id) {
        return 0;
    }

    let targets = collect_connected_logs(world, origin, max_logs);
    let mut broken = 0;

    for pos in targets {
        if pos == origin {
            broken += 1;
            continue;
        }
        if world.break_block_drop(pos) {
            broken += 1;
        }
    }

    broken
}
