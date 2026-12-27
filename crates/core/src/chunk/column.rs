use super::section::Section;
use crate::content::BlockId;
use crate::coords::{BlockPos, ColumnPos, SECTION_SIZE, SECTIONS_PER_COLUMN};

/// A vertical stack of 32 sections (y 0 to 511) at one horizontal position.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Column {
    pub pos: ColumnPos,
    sections: Vec<Section>,
}

impl Column {
    pub fn empty(pos: ColumnPos) -> Self {
        Self {
            pos,
            sections: vec![Section::default(); SECTIONS_PER_COLUMN as usize],
        }
    }

    pub fn section(&self, index: usize) -> Option<&Section> {
        self.sections.get(index)
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// Just above the highest section with blocks.
    pub fn top(&self) -> i32 {
        let highest = self
            .sections
            .iter()
            .rposition(|section| !section.is_empty());
        highest.map_or(0, |index| (index as i32 + 1) * SECTION_SIZE)
    }

    /// Local x/z in `0..16`, y in `0..512`; anything outside reads air.
    pub fn get(&self, x: u32, y: i32, z: u32) -> BlockId {
        let Some((section, local_y)) = split_y(y).filter(|_| x < 16 && z < 16) else {
            return BlockId::AIR;
        };
        self.sections[section].get(x, local_y, z)
    }

    /// Ignored outside the column.
    pub fn set(&mut self, x: u32, y: i32, z: u32, block: BlockId) {
        if let Some((section, local_y)) = split_y(y).filter(|_| x < 16 && z < 16) {
            self.sections[section].set(x, local_y, z, block);
        }
    }

    /// The blocks `wanted`, with where they are in the world. Only sections whose palette
    /// holds one are read.
    pub fn find(&self, wanted: impl Fn(BlockId) -> bool) -> Vec<(BlockPos, BlockId)> {
        let (left, back) = (self.pos.x * SECTION_SIZE, self.pos.z * SECTION_SIZE);
        let mut found = Vec::new();
        for (index, section) in self.sections.iter().enumerate() {
            if !section.palette().iter().any(|&block| wanted(block)) {
                continue;
            }
            let base = index as i32 * SECTION_SIZE;
            for (x, y, z) in section_cells() {
                let block = section.get(x, y, z);
                if wanted(block) {
                    let pos = BlockPos::new(left + x as i32, base + y as i32, back + z as i32);
                    found.push((pos, block));
                }
            }
        }
        found
    }

    /// See `Section::remapped`; `None` for corrupt data.
    pub fn remapped(&self, map: impl Fn(BlockId) -> BlockId) -> Option<Self> {
        if self.sections.len() != SECTIONS_PER_COLUMN as usize {
            return None;
        }
        let sections = self
            .sections
            .iter()
            .map(|section| section.remapped(&map))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            pos: self.pos,
            sections,
        })
    }

    pub fn heap_bytes(&self) -> usize {
        self.sections.iter().map(Section::heap_bytes).sum()
    }
}

fn split_y(y: i32) -> Option<(usize, u32)> {
    let in_range = (0..SECTION_SIZE * SECTIONS_PER_COLUMN).contains(&y);
    in_range.then_some(((y / SECTION_SIZE) as usize, (y % SECTION_SIZE) as u32))
}

fn section_cells() -> impl Iterator<Item = (u32, u32, u32)> {
    let size = SECTION_SIZE as u32;
    (0..size).flat_map(move |y| (0..size).flat_map(move |z| (0..size).map(move |x| (x, y, z))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_map_to_sections() {
        let mut column = Column::empty(ColumnPos { x: 0, z: 0 });
        column.set(1, 0, 1, BlockId(1));
        column.set(1, 511, 1, BlockId(2));
        column.set(1, 512, 1, BlockId(3));
        assert_eq!(column.get(1, 0, 1), BlockId(1));
        assert_eq!(column.get(1, 511, 1), BlockId(2));
        assert_eq!(column.get(1, 512, 1), BlockId::AIR);
        assert!(!column.section(31).is_some_and(Section::is_empty));
    }
}
