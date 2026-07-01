use lsm_db::Db;
use anyhow::Result;

fn main() -> Result<()> {
    let mut db = Db::open("test.db")?;

    db.put(b"alice".to_vec(), b"engineer".to_vec())?;
    db.put(b"bob".to_vec(), b"designer".to_vec())?;

    println!("alice = {:?}", db.get(b"alice")?.map(|v| String::from_utf8(v).unwrap()));
    println!("bob   = {:?}", db.get(b"bob")?.map(|v| String::from_utf8(v).unwrap()));

    db.delete(b"alice".to_vec())?;
    println!("alice after delete = {:?}", db.get(b"alice")?);

    Ok(())
}