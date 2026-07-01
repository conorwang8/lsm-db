use anyhow::Result;
use std::io::{Read, Write};

//A single record written to log
//Format on disk:
//  [key_len: u32 LE][key: bytes][value_len: u32 LE][value: bytes]
//A tombstone (delete) uses value_len = u32::MAX
#[derive(Debug)]
pub struct Record{
    pub key: Vec<u8>,
    pub value: Option<Vec<u8>>, //none = tombstone (delete)
}

impl Record {
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<()> {
        //Write key len + key
        writer.write_all(&(self.key.len() as u32).to_le_bytes())?;
        writer.write_all(&self.key)?;

        match &self.value{
            Some(v) => {
                writer.write_all(&(v.len() as u32).to_le_bytes())?;
                writer.write_all(&v)?;
            }
            None => {
                writer.write_all(&u32::MAX.to_le_bytes())?;
            }
        }
        Ok(())
    }

    pub fn read_from<R: Read>(reader: &mut R) -> Result<Option<Self>> {
        let mut len_buf = [0u8; 4];

        //try to read key length, eof is fine
        if reader.read_exact(&mut len_buf).is_err(){
            return Ok(None);
        }
        let key_len = u32::from_le_bytes(len_buf) as usize;

        let mut key = vec![0u8; key_len];
        reader.read_exact(&mut key)?;
        reader.read_exact(&mut len_buf)?;
        let val_len = u32::from_le_bytes(len_buf);

        let value = if val_len == u32::MAX{None}
        else {
            let mut v = vec![0u8; val_len as usize];
            reader.read_exact(&mut v)?;
            Some(v)
        };

        Ok(Some(Record{key, value}))
    }
}