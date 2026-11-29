//! A UKL kernel's declared rows as static data (decision 0731): each `UKL_DEFINE_KERNEL`'s library, name and rows,
//! and each `UKL_REFLECT_STRUCT`'s fields, as a build step writes them into the program (`rerail_ukl::declared::rust`)
//! and every reader reads them in place: the grid runtime's templates (`rerail-device`) and UglyCL's checker. Here,
//! apart from `rerail-ukl`, so that the device crates below it can read them.

/// A structure's declaration as a build step writes it into the program (`rust`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredStruct {
    pub name: &'static str,
    pub fields: &'static [&'static str],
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

