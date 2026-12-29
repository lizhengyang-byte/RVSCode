//! `Location`：uri + range；构造接受 Range 或 Position（Position 时退化为单点区间）。

use crate::uri::Uri;
use rvscode_text::{Position, Range};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub uri: Uri,
    pub range: Range,
}

impl Location {
    pub fn new(uri: Uri, range: Range) -> Self {
        Location { uri, range }
    }

    pub fn at_position(uri: Uri, position: Position) -> Self {
        Location { uri, range: Range::new(position, position) }
    }
}
