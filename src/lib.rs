mod record;

use anyhow::Result;
use record::Record;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

pub struct Db{
    //append only log file
    writer: BufWriter<File>,
    //reader handle for old entries
    reader: File,
    //in memory indexing
    index: HashMap<Vec<u8>, u64>,
    //cur write pos
    write_pos: u64,
}

impl Db{
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&path)?;
        let reader = File::open(&path)?;
        let write_pos = file.metadata()?.len();
        let mut db = Db{
            writer: BufWriter::new(file),
            reader,
            index: HashMap::new(),
            write_pos: 0,
        };

        //rebuild index from log
        db.replay()?;
        db.write_pos = write_pos;

        Ok(db)
    }

    //scan log on startup to rebuild in-memory index
    fn replay(&mut self) -> Result<()> {
        self.reader.seek(SeekFrom::Start(0))?;
        let mut reader = BufReader::new(&self.reader);
        let mut offset: u64 = 0;

        while let Some(record) = Record::read_from(&mut reader)? {
            let entry_size = Self::record_size(&record);
            match record.value{
                Some(_) => { self.index.insert(record.key, offset); }
                None => { self.index.remove(&record.key); }
            }
            offset += entry_size;
        }
        Ok(())
    }

    fn record_size(r: &Record) -> u64{
        let val_size = match &r.value{
            Some(v) => v.len() as u64,
            None => 0,
        };
        4 + r.key.len() as u64 + 4 + val_size
    }

    pub fn put(&mut self, key: Vec<u8>, value: Vec<u8>) -> Result<()> {
        let record = Record { key: key.clone(), value: Some(value) };
        let size = Self::record_size(&record);
        record.write_to(&mut self.writer)?;
        self.writer.flush()?;//fix later
        self.index.insert(key, self.write_pos);
        self.write_pos += size;
        Ok(())
    }

    pub fn get(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let Some(&offset) = self.index.get(key) else{
            return Ok(None);
        };
        self.reader.seek(SeekFrom::Start(offset))?;
        let mut reader = BufReader::new(&self.reader);
        let record = Record::read_from(&mut reader)?
            .ok_or_else(|| anyhow::anyhow!("corrupted log: missing record"))?;
        Ok(record.value)
    }

    pub fn delete(&mut self, key: Vec<u8>) -> Result<()> {
        let record = Record { key: key.clone(), value: None };
        let size = Self::record_size(&record);
        record.write_to(&mut self.writer)?;
        self.writer.flush()?;
        self.index.remove(&key);
        self.write_pos += size;
        Ok(())
    }
}