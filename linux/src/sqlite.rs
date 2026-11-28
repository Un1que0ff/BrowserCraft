// Stand-in for the Windows SQLite reader used by the shared history.rs: on
// Windows it copies the engine's (WebView2) own history once; WebKitGTK keeps
// none to copy, so this always says "not available".
use std::path::Path;

pub struct Sqlite;
pub struct Conn;
pub struct Stmt;

impl Sqlite {
    pub fn load() -> Result<&'static Sqlite, String> {
        Err("not used on Linux".into())
    }
    pub fn open(&self, _p: &Path) -> Result<Conn, String> {
        Err("not used on Linux".into())
    }
}

impl Conn {
    pub fn prepare(&self, _sql: &str) -> Result<Stmt, String> {
        Err("not used on Linux".into())
    }
}

impl Stmt {
    pub fn next(&mut self) -> Result<bool, String> {
        Ok(false)
    }
    pub fn col_text(&self, _i: i32) -> String {
        String::new()
    }
    pub fn col_int(&self, _i: i32) -> i64 {
        0
    }
}
