//! Contains representation of a single line query and further the whole transaction representation.

#[repr(u8)]
#[derive(Debug)]
pub enum Type {
    Bool = 0x0,

    I8 = 0x1,
    I16 = 0x2,
    I32 = 0x3,
    I64 = 0x4,

    U8 = 0x5,
    U16 = 0x6,
    U32 = 0x7,
    U64 = 0x8,

    F32 = 0x9,
    F64 = 0xA,

    String = 0xB,

    Bytes = 0xC,
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub ty: Type 
}

#[derive(Debug)]
pub struct QueryIR {
    pub opcode: u16,
    pub name: String,
    pub params: Vec<Field>,
    pub results: Vec<Field>,
}

impl QueryIR {
    pub fn new(
        opcode: u16,
        name: String,
        params: Vec<Field>,
        results: Vec<Field>
    ) -> Self {
        Self {
            opcode,
            name,
            params,
            results
        }
    }
}
