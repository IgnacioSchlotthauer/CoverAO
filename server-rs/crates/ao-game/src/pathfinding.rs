//! Port de `PathFinding.bas` y `Queue.bas` (Gulfas Morgolock).
//!
//! Se respetan las rarezas del original (ver MIGRATION_LOG R-042):
//! * las coordenadas van invertidas (`tVertice.X` = fila = `Pos.Y` del mapa);
//! * la tabla intermedia `TmpArray` es global y persiste entre búsquedas: sólo se
//!   reinicializa la ventana de ±30 dentro de `InMapBounds`, así que los bordes del
//!   mapa conservan `DistV = 0` y fuera de la ventana quedan valores viejos;
//! * `steps` nunca se incrementa, de modo que el límite `MaxSteps` no corta nada;
//! * la cola tiene 1000 posiciones sin reciclar (`Push` falla en silencio al llenarse).

use crate::world::World;
use vb6compat::{VbError, VbResult};

const ROWS: i16 = 100;
const COLUMS: i16 = 100;
/// `MAXINT` (PathFinding.bas:89).
pub const MAXINT: i16 = 1000;
/// `MAXELEM` (Queue.bas).
const MAXELEM: i16 = 1000;

/// `tVertice` (Queue.bas): `x` = columna lógica, `y` = fila lógica.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Vertice {
    pub x: i16,
    pub y: i16,
}

/// `tIntermidiateWork`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PfCell {
    pub known: bool,
    pub dist_v: i16,
    pub prev_v: Vertice,
}

/// `TmpArray(1 To ROWS, 1 To COLUMS)` (persistente, módulo-global en el VB6).
#[derive(Debug, Clone)]
pub struct PfTable {
    cells: Vec<PfCell>,
}

impl Default for PfTable {
    fn default() -> Self {
        Self {
            cells: vec![PfCell::default(); (ROWS as usize) * (COLUMS as usize)],
        }
    }
}

impl PfTable {
    fn idx(a: i16, b: i16) -> VbResult<usize> {
        if (1..=ROWS).contains(&a) && (1..=COLUMS).contains(&b) {
            Ok((a as usize - 1) * COLUMS as usize + (b as usize - 1))
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }
    pub fn get(&self, a: i16, b: i16) -> VbResult<PfCell> {
        Ok(self.cells[Self::idx(a, b)?])
    }
    pub fn get_mut(&mut self, a: i16, b: i16) -> VbResult<&mut PfCell> {
        let i = Self::idx(a, b)?;
        Ok(&mut self.cells[i])
    }
}

/// `Queue.bas`.
struct Queue {
    arr: Vec<Vertice>,
    last: i16,
    first: i16,
    size: i16,
}

impl Queue {
    /// `InitQueue`: `ReDim m_array(MAXELEM)` (0..=1000).
    fn new() -> Self {
        Self {
            arr: vec![Vertice::default(); MAXELEM as usize + 1],
            last: 0,
            first: 0,
            size: 0,
        }
    }
    fn is_empty(&self) -> bool {
        self.size == 0
    }
    fn push(&mut self, v: Vertice) -> bool {
        if self.last == MAXELEM {
            return false;
        }
        if self.is_empty() {
            self.first = 1;
        }
        self.last += 1;
        self.size += 1;
        self.arr[self.last as usize] = v;
        true
    }
    fn pop(&mut self) -> Vertice {
        if self.is_empty() {
            return Vertice::default();
        }
        let v = self.arr[self.first as usize];
        self.first += 1;
        self.size -= 1;
        if self.first > self.last && self.size == 0 {
            self.last = 0;
            self.first = 0;
            self.size = 0;
        }
        v
    }
}

/// `Limites` (PathFinding.bas:96).
fn limites(vfila: i16, vcolu: i16) -> bool {
    (1..=COLUMS).contains(&vcolu) && (1..=ROWS).contains(&vfila)
}

impl World {
    /// `IsWalkable` (PathFinding.bas:100): `MapData(map, row, col)`.
    fn is_walkable(&self, map: i16, row: i16, col: i16, ni: i16) -> VbResult<bool> {
        let t = self.tile(map, row, col)?;
        let mut w = t.blocked == 0 && t.npc_index == 0;
        if t.user_index != 0 && t.user_index != self.npcs[ni as usize].pfinfo.target_user {
            w = false;
        }
        Ok(w)
    }

    /// Paso común de `ProcessAdjacents`: intenta avanzar `v` en (dx, dy).
    #[allow(clippy::too_many_arguments)]
    fn pf_try_step(
        &mut self,
        map: i16,
        v: &mut Vertice,
        dx: i16,
        dy: i16,
        ni: i16,
        q: &mut Queue,
        check_limites: bool,
    ) -> VbResult<bool> {
        let (nx, ny) = (v.x + dx, v.y + dy);
        if check_limites && !limites(nx, ny) {
            return Ok(false);
        }
        if !self.is_walkable(map, ny, nx, ni)? {
            return Ok(false);
        }
        if self.pf_table.get(ny, nx)?.dist_v != MAXINT {
            return Ok(false);
        }
        let d = self.pf_table.get(v.y, v.x)?.dist_v + 1;
        let prev = *v;
        {
            let c = self.pf_table.get_mut(ny, nx)?;
            c.dist_v = d;
            c.prev_v = prev;
        }
        v.x = nx;
        v.y = ny;
        q.push(*v);
        Ok(true)
    }

    /// `ProcessAdjacents` (PathFinding.bas:108).
    fn process_adjacents(
        &mut self,
        map: i16,
        v: &mut Vertice,
        ni: i16,
        tar: Vertice,
        q: &mut Queue,
    ) -> VbResult<()> {
        let mut flag = [false; 4];
        loop {
            let mut otra = false;
            if v.x > tar.x && !flag[0] && self.pf_try_step(map, v, -1, 0, ni, q, true)? {
                flag[0] = true;
                otra = true;
            }
            if v.x < tar.x && !flag[1] && self.pf_try_step(map, v, 1, 0, ni, q, true)? {
                flag[1] = true;
                otra = true;
            }
            if v.y > tar.y && !flag[2] && self.pf_try_step(map, v, 0, -1, ni, q, true)? {
                flag[2] = true;
                otra = true;
            }
            if v.y < tar.y && !flag[3] && self.pf_try_step(map, v, 0, 1, ni, q, true)? {
                flag[3] = true;
                otra = true;
            }
            if v.y == tar.y || v.x == tar.x {
                // `If Limites(abajo) Then ... ElseIf Limites(arriba) Then ...`
                if limites(v.x, v.y + 1) {
                    if self.pf_try_step(map, v, 0, 1, ni, q, false)? {
                        otra = true;
                    }
                } else if limites(v.x, v.y - 1) && self.pf_try_step(map, v, 0, -1, ni, q, false)? {
                    otra = true;
                }
                if limites(v.x - 1, v.y) {
                    if self.pf_try_step(map, v, -1, 0, ni, q, false)? {
                        otra = true;
                    }
                } else if limites(v.x + 1, v.y) && self.pf_try_step(map, v, 1, 0, ni, q, false)? {
                    otra = true;
                }
            }
            if !otra {
                break;
            }
        }
        Ok(())
    }

    /// `InitializeTable` (PathFinding.bas:377).
    fn pf_initialize_table(&mut self, s: Vertice, max_steps: i16) -> VbResult<()> {
        const ANYMAP: i16 = 1;
        for j in (s.y - max_steps)..=(s.y + max_steps) {
            for k in (s.x - max_steps)..=(s.x + max_steps) {
                if self.in_map_bounds(ANYMAP, j, k) {
                    let c = self.pf_table.get_mut(j, k)?;
                    c.known = false;
                    c.dist_v = MAXINT;
                    c.prev_v = Vertice::default();
                }
            }
        }
        let c = self.pf_table.get_mut(s.y, s.x)?;
        c.known = false;
        c.dist_v = 0;
        Ok(())
    }

    /// `SeekPath` (PathFinding.bas:300) con `MaxSteps = 30`.
    pub fn seek_path(&mut self, ni: i16) -> VbResult<()> {
        let max_steps: i16 = 30;
        let (map, pos, target) = {
            let n = self.npc(ni as i32)?;
            (n.pos.map, n.pos, n.pfinfo.target)
        };
        let steps: i16 = 0;
        let cur = Vertice { x: pos.y, y: pos.x };
        let tar = Vertice {
            x: target.0,
            y: target.1,
        };
        self.pf_initialize_table(cur, max_steps)?;
        let mut q = Queue::new();
        q.push(cur);
        while !q.is_empty() {
            if steps > max_steps {
                break;
            }
            let mut v = q.pop();
            if v == tar {
                break;
            }
            self.process_adjacents(map, &mut v, ni, tar, &mut q)?;
        }
        self.make_path(ni)
    }

    /// `MakePath` (PathFinding.bas:342).
    fn make_path(&mut self, ni: i16) -> VbResult<()> {
        let target = self.npcs[ni as usize].pfinfo.target;
        let pasos = self.pf_table.get(target.1, target.0)?.dist_v;
        self.npcs[ni as usize].pfinfo.path_lenght = pasos;
        if pasos == MAXINT {
            let pf = &mut self.npcs[ni as usize].pfinfo;
            pf.no_path = true;
            pf.path_lenght = 0;
            return Ok(());
        }
        if pasos < 0 {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.npcs[ni as usize].pfinfo.path = vec![(0, 0); pasos as usize + 1];
        let mut mi_v = Vertice {
            x: target.0,
            y: target.1,
        };
        let mut i = pasos;
        while i >= 1 {
            self.npcs[ni as usize].pfinfo.path[i as usize] = (mi_v.x, mi_v.y);
            mi_v = self.pf_table.get(mi_v.y, mi_v.x)?.prev_v;
            i -= 1;
        }
        let pf = &mut self.npcs[ni as usize].pfinfo;
        pf.cur_pos = 1;
        pf.no_path = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cola() {
        // Queue.bas: sin reciclar posiciones, a los 1000 Push queda llena aunque se haga Pop.
        let mut q = Queue::new();
        for i in 0..1000 {
            assert!(q.push(Vertice { x: i, y: 0 }));
        }
        assert!(!q.push(Vertice::default()));
        assert_eq!(q.pop(), Vertice { x: 0, y: 0 });
        assert!(!q.push(Vertice::default()));
        // Pop sobre cola vacía devuelve el vértice en cero.
        let mut q = Queue::new();
        assert_eq!(q.pop(), Vertice::default());
    }

    #[test]
    fn limites_tabla() {
        assert!(limites(1, 100));
        assert!(!limites(0, 5));
        assert!(PfTable::default().get(101, 1).is_err());
    }
}
