
use crate::{
    cenum,
};

cenum!{
    pub enum QuoteFlags {
        DOUBLE_QUOTES = 0x001,
        HERE_DOCUMENT = 0x002,
        KEEP_BASHSLASH = 0x004,
        PATQUOTE = 0x008,
        QUOTED = 0x010,
        ADDED_QUOTES = 0x020,
        QUOTED_NULL = 0x040,
        DOLBRACE = 0x080,
        ARITH = 0x100,
        ARRAYSUB = 0x200,
    }
}

