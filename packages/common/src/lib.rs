#[allow(unused_imports)]
pub mod rust {
    mod attr;
    mod file;
    mod fn_;
    mod impl_;
    mod item;
    mod mod_;
    mod struct_;
    mod ty;
    mod util;
    pub use attr::{Attribute, Marker};
    pub use file::File;
    pub use fn_::{Association, ItemFn};
    pub use impl_::ItemImpl;
    pub use item::Item;
    pub use mod_::ItemMod;
    pub use struct_::ItemStruct;
    pub use ty::{Type, TypeNumeric};
}

pub use rust::{File, Marker};
