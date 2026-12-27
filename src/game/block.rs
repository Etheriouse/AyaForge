use std::matches;

#[derive(Clone, Copy, PartialEq, Eq)]

pub enum TypeBlock {
    Air,
    Grass,
    Dirt,
    Sand,
    Stone,
    Gravel,
    Log,
    Leave,
    Water,
}

#[derive(Clone, Copy)]
pub struct Block {
    pub(crate) type_block: TypeBlock,
}

impl Block {
    pub fn new(t: TypeBlock) -> Self {
        Self { type_block: t }
    }
}

impl Block {
    pub fn _is_solid(&self) -> bool {
        !matches!(self.type_block, TypeBlock::Water | TypeBlock::Air)
    }

    pub fn is_opaque(&self) -> bool {
       !matches!(self.type_block, TypeBlock::Water | TypeBlock::Leave | TypeBlock::Air)
    }

    pub fn is_air(&self) -> bool {
        matches!(self.type_block, TypeBlock::Air)
    }
}
