//! rvscode-api：`vscode.d.ts` 兼容层（M1 扩展）。
//!
//! 已实现并逐成员测试：`Disposable`、`EventEmitter`、`CancellationToken`/
//! `CancellationTokenSource`、`ThemeIcon`、`Uri`、`Location`。

pub mod cancellation;
pub mod data_classes;
pub mod disposable;
pub mod enums;
pub mod event;
pub mod hierarchy;
pub mod location;
pub mod theme_icon;
pub mod uri;
pub mod values;

pub use cancellation::{CancellationToken, CancellationTokenSource};
pub use data_classes::*;
pub use disposable::{Disposable, DisposableLike};
pub use enums::*;
pub use event::{Event, EventEmitter};
pub use hierarchy::*;
pub use location::Location;
pub use theme_icon::ThemeIcon;
pub use uri::{Uri, UriChange};
pub use values::*;
