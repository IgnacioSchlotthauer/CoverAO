//! Equivalente de `clsByteQueue.cls`: cola de bytes con capacidad fija (10 240) y primitivas
//! little-endian. Los errores replican `NOT_ENOUGH_DATA` / `NOT_ENOUGH_SPACE`.

use vb6compat::encoding::{decode_cp1252, encode_cp1252};

/// `DATA_BUFFER` (clsByteQueue.cls:69).
pub const DATA_BUFFER: usize = 10240;

/// Errores de la cola.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum QueueError {
    /// `NOT_ENOUGH_DATA` (`vbObjectError + 9`).
    #[error("NOT_ENOUGH_DATA")]
    NotEnoughData,
    /// `NOT_ENOUGH_SPACE` (`vbObjectError + 10`).
    #[error("NOT_ENOUGH_SPACE")]
    NotEnoughSpace,
    /// Error 6 de VB6: `length + 2` desborda un Integer en `ReadASCIIString`.
    #[error("Overflow")]
    Overflow,
}

/// Resultado de las operaciones de la cola.
pub type QResult<T> = Result<T, QueueError>;

/// Cola de bytes.
#[derive(Debug, Clone)]
pub struct ByteQueue {
    data: Vec<u8>,
    capacity: usize,
}

impl Default for ByteQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl ByteQueue {
    /// Cola vacía con la capacidad por defecto.
    pub fn new() -> Self {
        Self::with_capacity(DATA_BUFFER)
    }

    /// Cola con capacidad dada (`Capacity = n`).
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity.min(1 << 16)),
            capacity,
        }
    }

    /// `length`.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// `length = 0`.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// `Capacity`.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Bytes pendientes (sin consumir).
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Vacía la cola.
    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// `WriteData`: falla sin escribir nada si no hay espacio.
    pub fn write_raw(&mut self, b: &[u8]) -> QResult<()> {
        if self.capacity < self.data.len() + b.len() {
            return Err(QueueError::NotEnoughSpace);
        }
        self.data.extend_from_slice(b);
        Ok(())
    }

    /// `RemoveData`: quita hasta `n` bytes del principio y devuelve cuántos quitó.
    pub fn remove(&mut self, n: usize) -> usize {
        let n = n.min(self.data.len());
        self.data.drain(..n);
        n
    }

    fn peek_raw<const N: usize>(&self) -> QResult<[u8; N]> {
        if self.data.len() < N {
            return Err(QueueError::NotEnoughData);
        }
        let mut b = [0u8; N];
        b.copy_from_slice(&self.data[..N]);
        Ok(b)
    }

    /// `WriteByte`.
    pub fn write_byte(&mut self, v: u8) -> QResult<()> {
        self.write_raw(&[v])
    }
    /// `WriteInteger`.
    pub fn write_integer(&mut self, v: i16) -> QResult<()> {
        self.write_raw(&v.to_le_bytes())
    }
    /// `WriteLong`.
    pub fn write_long(&mut self, v: i32) -> QResult<()> {
        self.write_raw(&v.to_le_bytes())
    }
    /// `WriteSingle`.
    pub fn write_single(&mut self, v: f32) -> QResult<()> {
        self.write_raw(&v.to_le_bytes())
    }
    /// `WriteDouble`.
    pub fn write_double(&mut self, v: f64) -> QResult<()> {
        self.write_raw(&v.to_le_bytes())
    }
    /// `WriteBoolean`: 1 o 0.
    pub fn write_boolean(&mut self, v: bool) -> QResult<()> {
        self.write_raw(&[v as u8])
    }
    /// `WriteASCIIString`: largo i16 + bytes Windows-1252.
    pub fn write_ascii_string(&mut self, s: &str) -> QResult<()> {
        let b = encode_cp1252(s);
        // CInt(Len(value)): con más de 32767 caracteres VB6 daría error 6.
        let l = i16::try_from(b.len()).map_err(|_| QueueError::Overflow)?;
        let mut buf = Vec::with_capacity(b.len() + 2);
        buf.extend_from_slice(&l.to_le_bytes());
        buf.extend_from_slice(&b);
        self.write_raw(&buf)
    }
    /// `WriteASCIIStringFixed`: bytes sin prefijo.
    pub fn write_ascii_string_fixed(&mut self, s: &str) -> QResult<()> {
        self.write_raw(&encode_cp1252(s))
    }
    /// `WriteBlock`.
    pub fn write_block(&mut self, b: &[u8]) -> QResult<()> {
        self.write_raw(b)
    }

    /// `PeekByte`.
    pub fn peek_byte(&self) -> QResult<u8> {
        Ok(self.peek_raw::<1>()?[0])
    }
    /// `PeekInteger`.
    pub fn peek_integer(&self) -> QResult<i16> {
        Ok(i16::from_le_bytes(self.peek_raw()?))
    }

    /// `ReadByte`.
    pub fn read_byte(&mut self) -> QResult<u8> {
        let v = self.peek_raw::<1>()?[0];
        self.remove(1);
        Ok(v)
    }
    /// `ReadInteger`.
    pub fn read_integer(&mut self) -> QResult<i16> {
        let v = i16::from_le_bytes(self.peek_raw()?);
        self.remove(2);
        Ok(v)
    }
    /// `ReadLong`.
    pub fn read_long(&mut self) -> QResult<i32> {
        let v = i32::from_le_bytes(self.peek_raw()?);
        self.remove(4);
        Ok(v)
    }
    /// `ReadSingle`.
    pub fn read_single(&mut self) -> QResult<f32> {
        let v = f32::from_le_bytes(self.peek_raw()?);
        self.remove(4);
        Ok(v)
    }
    /// `ReadDouble`.
    pub fn read_double(&mut self) -> QResult<f64> {
        let v = f64::from_le_bytes(self.peek_raw()?);
        self.remove(8);
        Ok(v)
    }
    /// `ReadBoolean`: `True` sólo si el byte es exactamente 1 (clsByteQueue.cls:648).
    pub fn read_boolean(&mut self) -> QResult<bool> {
        Ok(self.read_byte()? == 1)
    }
    /// `ReadASCIIString` (clsByteQueue.cls:736). Largo ≤ 0 ⇒ `""` consumiendo 2 bytes.
    pub fn read_ascii_string(&mut self) -> QResult<String> {
        if self.data.len() <= 1 {
            return Err(QueueError::NotEnoughData);
        }
        let l = i16::from_le_bytes([self.data[0], self.data[1]]);
        // `queueLength >= length + 2` se evalúa en Integer: 32766 y 32767 desbordan.
        let need = l.checked_add(2).ok_or(QueueError::Overflow)?;
        if (self.data.len() as i64) < need as i64 {
            return Err(QueueError::NotEnoughData);
        }
        self.remove(2);
        if l > 0 {
            let s = decode_cp1252(&self.data[..l as usize]);
            self.remove(l as usize);
            Ok(s)
        } else {
            Ok(String::new())
        }
    }
    /// `ReadASCIIStringFixed(n)`.
    pub fn read_ascii_string_fixed(&mut self, n: usize) -> QResult<String> {
        if self.data.len() < n {
            return Err(QueueError::NotEnoughData);
        }
        let s = decode_cp1252(&self.data[..n]);
        self.remove(n);
        Ok(s)
    }
    /// `ReadBlock(block, n)`.
    pub fn read_block(&mut self, n: usize) -> QResult<Vec<u8>> {
        if self.data.len() < n {
            return Err(QueueError::NotEnoughData);
        }
        let v = self.data[..n].to_vec();
        self.remove(n);
        Ok(v)
    }
}

/// Lector sobre una copia (patrón `buffer.CopyBuffer(.incomingData)` de los handlers): lee sin
/// consumir la cola original; si todo el paquete estaba, el llamador consume `consumed()`.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    /// Lector al principio de `b`.
    pub fn new(b: &'a [u8]) -> Self {
        Self { b, p: 0 }
    }
    /// Bytes leídos hasta ahora.
    pub fn consumed(&self) -> usize {
        self.p
    }
    /// Bytes restantes.
    pub fn remaining(&self) -> usize {
        self.b.len() - self.p
    }
    fn take<const N: usize>(&mut self) -> QResult<[u8; N]> {
        if self.remaining() < N {
            return Err(QueueError::NotEnoughData);
        }
        let mut out = [0u8; N];
        out.copy_from_slice(&self.b[self.p..self.p + N]);
        self.p += N;
        Ok(out)
    }
    /// `ReadByte`.
    pub fn byte(&mut self) -> QResult<u8> {
        Ok(self.take::<1>()?[0])
    }
    /// `ReadInteger`.
    pub fn integer(&mut self) -> QResult<i16> {
        Ok(i16::from_le_bytes(self.take()?))
    }
    /// `ReadLong`.
    pub fn long(&mut self) -> QResult<i32> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    /// `ReadSingle`.
    pub fn single(&mut self) -> QResult<f32> {
        Ok(f32::from_le_bytes(self.take()?))
    }
    /// `ReadBoolean`.
    pub fn boolean(&mut self) -> QResult<bool> {
        Ok(self.byte()? == 1)
    }
    /// `ReadASCIIString`.
    pub fn string(&mut self) -> QResult<String> {
        if self.remaining() <= 1 {
            return Err(QueueError::NotEnoughData);
        }
        let l = i16::from_le_bytes([self.b[self.p], self.b[self.p + 1]]);
        let need = l.checked_add(2).ok_or(QueueError::Overflow)?;
        if (self.remaining() as i64) < need as i64 {
            return Err(QueueError::NotEnoughData);
        }
        self.p += 2;
        if l > 0 {
            let s = decode_cp1252(&self.b[self.p..self.p + l as usize]);
            self.p += l as usize;
            Ok(s)
        } else {
            Ok(String::new())
        }
    }
    /// `ReadBlock`.
    pub fn block(&mut self, n: usize) -> QResult<Vec<u8>> {
        if self.remaining() < n {
            return Err(QueueError::NotEnoughData);
        }
        let v = self.b[self.p..self.p + n].to_vec();
        self.p += n;
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primitivas_le() {
        let mut q = ByteQueue::new();
        q.write_byte(7).unwrap();
        q.write_integer(-2).unwrap();
        q.write_long(0x01020304).unwrap();
        q.write_boolean(true).unwrap();
        q.write_ascii_string("Ñandú").unwrap();
        q.write_single(1.5).unwrap();
        assert_eq!(
            &q.as_slice()[..14],
            &[7, 0xFE, 0xFF, 4, 3, 2, 1, 1, 5, 0, 0xD1, b'a', b'n', b'd']
        );
        assert_eq!(q.read_byte().unwrap(), 7);
        assert_eq!(q.read_integer().unwrap(), -2);
        assert_eq!(q.read_long().unwrap(), 0x01020304);
        assert!(q.read_boolean().unwrap());
        assert_eq!(q.read_ascii_string().unwrap(), "Ñandú");
        assert_eq!(q.read_single().unwrap(), 1.5);
        assert!(q.is_empty());
    }

    #[test]
    fn string_negativa_y_faltante() {
        let mut q = ByteQueue::new();
        q.write_raw(&[0xFF, 0xFF, b'x']).unwrap(); // largo -1
        assert_eq!(q.read_ascii_string().unwrap(), "");
        assert_eq!(q.len(), 1);
        let mut q = ByteQueue::new();
        q.write_raw(&[3, 0, b'a']).unwrap();
        assert_eq!(q.read_ascii_string(), Err(QueueError::NotEnoughData));
        assert_eq!(q.len(), 3, "no consume nada");
        let mut q = ByteQueue::new();
        q.write_raw(&[0xFE, 0x7F]).unwrap(); // 32766 + 2 desborda
        assert_eq!(q.read_ascii_string(), Err(QueueError::Overflow));
        // Boolean: sólo 1 es True.
        let mut q = ByteQueue::new();
        q.write_raw(&[2]).unwrap();
        assert!(!q.read_boolean().unwrap());
    }

    #[test]
    fn capacidad() {
        let mut q = ByteQueue::with_capacity(4);
        q.write_long(1).unwrap();
        assert_eq!(q.write_byte(1), Err(QueueError::NotEnoughSpace));
        assert_eq!(q.len(), 4);
    }

    #[test]
    fn reader_no_consume() {
        let b = [5u8, 0, 2, 0, b'h', b'i'];
        let mut r = Reader::new(&b);
        assert_eq!(r.byte().unwrap(), 5);
        assert_eq!(r.byte().unwrap(), 0);
        assert_eq!(r.string().unwrap(), "hi");
        assert_eq!(r.consumed(), 6);
        assert_eq!(r.byte(), Err(QueueError::NotEnoughData));
    }
}
