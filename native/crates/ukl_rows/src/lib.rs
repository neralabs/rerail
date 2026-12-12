//! A UKL kernel's declared rows as static data (decision 0731): each `UKL_DEFINE_KERNEL`'s library, name and rows,
//! and each `UKL_REFLECT_STRUCT`'s fields, as a build step writes them into the program (`rerail_ukl::declared::rust`)
//! and every reader reads them in place: the grid runtime's templates (`rerail-device`) and UglyCL's checker. Here,
//! apart from `rerail-ukl`, so that the device crates below it can read them.

/// A structure's declaration as a build step writes it into the program (`rust`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredStruct {
    pub name: &'static str,
    pub fields: &'static [&'static str],
    /// Each field's type, as the structure's definition declares it (`uint32_t`), or empty where it is not a plain
    /// `type name;` declaration (an array, a bit field): what a word's fields are read as (UglyCL's conditions).
    pub types: &'static [&'static str],
}

impl DeclaredStruct {
    /// The byte offset and type of field `name`, where every field before it and it are of a plain type whose size
    /// is known (`size_of`), laid out as C lays them (each at its alignment, its size).
    pub fn field(&self, name: &str) -> Option<(u32, &'static str)> {
        let mut at = 0u32;
        for (f, t) in self.fields.iter().zip(self.types) {
            let size = size_of(t)?;
            at = at.div_ceil(size) * size;
            if *f == name {
                return Some((at, t));
            }
            at += size;
        }
        None
    }

    /// The structure's size in bytes, as `field` lays it out (padded to its largest field's alignment).
    pub fn size(&self) -> Option<u32> {
        let mut at = 0u32;
        let mut align = 1u32;
        for t in self.types {
            let size = size_of(t)?;
            at = at.div_ceil(size) * size + size;
            align = align.max(size);
        }
        (self.types.len() == self.fields.len()).then(|| at.div_ceil(align) * align)
    }
}

/// The size in bytes of a plain C type of UKL's: its integers and floats, where known.
pub fn size_of(ty: &str) -> Option<u32> {
    Some(match ty {
        "uint8_t" | "int8_t" | "char" | "unsigned char" | "bool" => 1,
        "uint16_t" | "int16_t" | "short" | "unsigned short" | "half" => 2,
        "uint32_t" | "int32_t" | "int" | "unsigned" | "unsigned int" | "float" => 4,
        "uint64_t" | "int64_t" | "double" | "long long" | "unsigned long long" => 8,
        _ => return None,
    })
}

/// A kernel's declaration as a build step writes it into the program (`rust`): static, read in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declared {
    pub library: &'static str,
    pub name: &'static str,
    pub rows: &'static [DeclaredRow],
}

/// A row of a `Declared` kernel, as `Row`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredRow {
    pub access: &'static str,
    pub ty: &'static str,
    pub name: &'static str,
    pub bounds: &'static str,
}

impl Declared {
    /// The row named `name`.
    pub fn row(&self, name: &str) -> Option<&'static DeclaredRow> {
        self.rows.iter().find(|r| r.name == name)
    }
}

