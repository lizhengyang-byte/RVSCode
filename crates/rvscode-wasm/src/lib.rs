//! RVSCode Web（wasm32-unknown-unknown）导出层：手写 C ABI，无需 wasm-bindgen。
//! 内存约定：JS 侧调用 `rvscode_alloc` 拷贝 UTF-8 字节后调用导出函数，结果写入静态返回缓冲区，
//! 由 `rvscode_result_ptr/len` 取回；返回 0=成功、非 0=错误码。

use std::cell::RefCell;

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn rvscode_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[no_mangle]
pub unsafe extern "C" fn rvscode_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

fn read(ptr: *const u8, len: usize) -> Vec<u8> {
    if ptr.is_null() || len == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr, len).to_vec() }
}

fn set_out(s: &str) {
    OUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        b.extend_from_slice(s.as_bytes());
    });
}

#[no_mangle]
pub extern "C" fn rvscode_version() -> u32 {
    0x00_01_00
}

/// 绑定表：每行 `key=value`；值按 config 字面量解析（true/false/数字/字符串）。
#[no_mangle]
pub extern "C" fn rvscode_when(
    expr_ptr: *const u8,
    expr_len: usize,
    bind_ptr: *const u8,
    bind_len: usize,
) -> i32 {
    let expr = String::from_utf8_lossy(&read(expr_ptr, expr_len)).to_string();
    let bind = String::from_utf8_lossy(&read(bind_ptr, bind_len)).to_string();
    let parsed = match rvscode_config::parse(&expr) {
        Ok(e) => e,
        Err(e) => {
            set_out(&format!("parse error: {e}"));
            return 2;
        }
    };
    let mut ctx = rvscode_config::Context::default();
    for line in bind.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let val = v.trim();
            let value = if val == "true" {
                rvscode_config::Value::Bool(true)
            } else if val == "false" {
                rvscode_config::Value::Bool(false)
            } else if let Ok(n) = val.parse::<f64>() {
                rvscode_config::Value::Num(n)
            } else {
                rvscode_config::Value::Str(val.trim_matches('"').to_string())
            };
            ctx.insert(key, value);
        }
    }
    match rvscode_config::eval(&parsed, &ctx) {
        Ok(b) => {
            set_out(if b { "true" } else { "false" });
            if b { 1 } else { 0 }
        }
        Err(e) => {
            set_out(&format!("eval error: {e}"));
            -1
        }
    }
}

#[no_mangle]
pub extern "C" fn rvscode_regex_test(
    pat_ptr: *const u8,
    pat_len: usize,
    flags_ptr: *const u8,
    flags_len: usize,
    text_ptr: *const u8,
    text_len: usize,
) -> i32 {
    let pat = String::from_utf8_lossy(&read(pat_ptr, pat_len)).to_string();
    let flags = String::from_utf8_lossy(&read(flags_ptr, flags_len)).to_string();
    let text = String::from_utf8_lossy(&read(text_ptr, text_len)).to_string();
    let hit = rvscode_regex::test(&pat, &flags, &text);
    set_out(if hit { "true" } else { "false" });
    if hit { 1 } else { 0 }
}

/// UTF-16 偏移统计 + 行数：输出 `lines,utf16,chars`。
#[no_mangle]
pub extern "C" fn rvscode_text_stats(ptr: *const u8, len: usize) -> i32 {
    let s = String::from_utf8_lossy(&read(ptr, len)).to_string();
    let lines = s.lines().count().max(1);
    let utf16: usize = s.chars().map(|c| c.len_utf16()).sum();
    set_out(&format!("{lines},{} ,{}", utf16, s.chars().count()).replace(" ,", ","));
    0
}

#[no_mangle]
pub extern "C" fn rvscode_result_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn rvscode_result_len() -> usize {
    OUT.with(|o| o.borrow().len())
}
