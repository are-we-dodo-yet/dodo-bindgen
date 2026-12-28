use alloc::string::String;
use alloc::vec::Vec;

use crate::{Abi, Type};

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Fn(ItemFn),
    Method(ItemMethod),
    Class(ItemClass),
    Ts(ItemTs),
    Helper(ItemHelper),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemFn {
    pub name: String,
    pub symbol: String,
    pub link_name: String,
    pub doc: String,
    pub non_blocking: bool,
    pub inputs: Vec<Arg>,
    pub output: Type,
    pub output_abi: Abi,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: String,
    pub ty: Type,
    pub abi: Abi,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemMethod {
    pub class: String,
    pub receiver: Receiver,
    pub func: ItemFn,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Receiver {
    Static,
    Ref,
    RefMut,
    Owned,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemClass {
    pub module_path: String,
    pub name: String,
    pub drop_symbol: String,
    pub drop_link_name: String,
    pub doc: String,
    pub ty: Type,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemTs {
    pub class: String,
    pub code: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemHelper {
    pub id: String,
    pub runtime: bool,
    pub code: String,
    pub symbols: Vec<HelperSymbol>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HelperSymbol {
    pub name: String,
    pub link_name: String,
    pub inputs: Vec<Abi>,
    pub output: Abi,
}
