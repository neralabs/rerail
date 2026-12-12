//! The run's binding of what a join reads (the Class Executor plan, S4d6a2): an input as a compile reads it, a
//! version of a native relation, each filed as its record. Moved from setfix's `input_of` and `view`, and made from
//! the records where setfix made its versions at its open, so a plan made before the executors are asked binds
//! what it reads with no executor's code.

use std::sync::{Arc, OnceLock};

use rerail_blocks::bistate::{Bistate, Cells, ColumnIndex, Read, RowId, Since};
use rerail_blocks::ids::WordIndex;
use rerail_blocks::order::{Laid, Order};
use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::facts::rows::Rows;
use rerail_logic_core::code_rule_dsl::facts::vtab;
use rerail_logic_core::code_rule_dsl::logic::sql_names;
use rusqlite::types::ValueRef;

use super::{Held, HeldRel, HeldView, stored};
use crate::spec::{InputKey, Source, Ver};

impl Held {
    /// Source `s`'s record, bound as a compile reads it: a native relation by its table, as filed; an input by its
    /// key (`bind_input`); a version by its table (`version`). `db`: the run's connection, which an input not yet
    /// filed is bound over (none: only what is filed). `atom`: a load's text as the run's atom.
    pub fn bind(&self, db: Option<vtab::Db<'_>>, s: &Source, atom: &mut dyn FnMut(&str) -> i64) -> Result<Arc<HeldRel>, String> {
        match s {
            Source::Native(t) => self.derived(t).ok_or_else(|| format!("no native relation {t}")),
            Source::Input(key) => match self.input(key) {
                Some(rec) if !rec.stale() => Ok(rec),
                _ => self.bind_input(db.ok_or_else(|| format!("{s:?}: an input not filed, and no connection to bind it over"))?, key, atom),
            },
            Source::Version(t, ver) => self.version(t, *ver),
            Source::Delta(_) | Source::Full(_) => Err(format!("{s:?}: a component relation, read by the component")),
        }
    }

    /// The path of the connection's main database (`""` in memory), found once while the connection is the run's
    /// thread's (off it, a strand's, decision 0113, `""` and not kept).
    pub fn path(&self, db: vtab::Db<'_>) -> Arc<str> {
        if let Some(p) = self.path.get() {
            return Arc::clone(p);
        }
        let Ok(sql) = db.sql() else { return Arc::from("") };
        Arc::clone(self.path.get_or_init(|| Arc::from(sql.path().unwrap_or_default())))
    }

    /// Input `key` bound over `db` and filed (setfix's `input_of`, moved): a base input of a bound source read in
    /// place (`view`); one bound whole whose source is a held relation's (an export the chunks handed on), as that
    /// relation's rows (`vtab::Source::held`), one record for one set of rows (decision 0611: an export read as the
    /// export of its source); else its rows loaded by SQL, written in order on every column where the table gave
    /// them in none (the loader's sort, counted by its table), its texts interned (`atom`).
    pub fn bind_input(&self, db: vtab::Db<'_>, key: &InputKey, atom: &mut dyn FnMut(&str) -> i64) -> Result<Arc<HeldRel>, String> {
        let (table, cols, types) = (&key.sql, &key.cols, key.types.as_bytes());
        let k = types.len();
        let rec = |name: Option<String>, rows: Rows, n: usize, lying: Vec<(u32, u32, Vec<usize>)>| HeldRel {
            name,
            k,
            base: key.base,
            types: types.to_vec(),
            rows,
            n,
            ndead: 0,
            dead: Vector::new(),
            lying,
            kept: Vec::new(),
            sketches: Vec::new(),
            view: None,
            keyed: None,
            from: None,
            start: None,
            shared_orders: Arc::default(),
        };
        // A stored table holds symbols as atoms (integers), so any column types read in place there.
        if key.base
            && (types.iter().all(|&t| t == b'i') || !table.starts_with("main."))
            && let Some(view) = view(db, &self.path(db), table, cols)
        {
            if view.whole() && view.eqs.is_empty() && view.cols.iter().enumerate().all(|(i, &c)| i == c)
                && let Some(held) = view.src.held().and_then(|h| h.downcast::<HeldRel>().ok()).filter(|h| h.view.is_none() && h.k == k)
            {
                let parts = |r: &HeldRel| r.rows.parts().map(|p| std::ptr::from_ref(p.rel()) as usize).collect::<Vec<_>>();
                let mine = parts(&held);
                let same = self.inputs.lock().unwrap_or_else(|e| e.into_inner()).values().map(|(_, r)| r).find(|r| r.view.is_none() && r.base == key.base && r.types == types && r.n == held.n && r.dead == held.dead && parts(r) == mine).cloned();
                if let Some(same) = same {
                    return Ok(self.file_input(key, same));
                }
                let r = HeldRel { name: Some(table.clone()), lying: held.lying.clone(), from: Some(Arc::clone(&view.src)), shared_orders: Arc::clone(&held.shared_orders), ..rec(None, held.rows.clone(), held.n, Vec::new()) };
                let r = HeldRel { ndead: held.ndead, dead: held.dead.clone(), ..r };
                return Ok(self.file_input(key, Arc::new(r)));
            }
            let r = HeldRel { view: Some(Arc::new(view)), ..rec(Some(table.clone()), Rows::new(k), 0, Vec::new()) };
            return Ok(self.file_input(key, Arc::new(r)));
        }
        let sql = db.sql().map_err(|e| e.to_string())?;
        let mut st = sql.prepare(&format!("SELECT {cols} FROM {}", sql_names::table(table))).map_err(|e| e.to_string())?;
        let mut q = st.query([]).map_err(|e| e.to_string())?;
        let (mut rows, mut n) = (Vector::new(), 0usize);
        while let Some(r) = q.next().map_err(|e| e.to_string())? {
            for (i, &t) in types.iter().enumerate() {
                rows.push(read_value(r.get_ref(i).map_err(|e| e.to_string())?, t, atom).map_err(|e| format!("{table}: {e}"))?);
            }
            n += 1;
        }
        // Its rows in an order (the design "Planned Row Orders", step 4): as the table gave them where they lie in
        // order on every column, else written so, the loader's sort, counted by its table.
        if k > 0 && n > 1 && rows.chunks_exact(k).zip(rows.chunks_exact(k).skip(1)).any(|(a, b)| a > b) {
            let mut sorted: Vec<&[i64]> = rows.chunks_exact(k).collect();
            sorted.sort_unstable();
            rerail_prof::count("input load: rows written sorted (a table in no order)", n);
            rerail_prof::count_named_args(format_args!("input load: rows written sorted, of {table}"), n);
            rows = sorted.into_iter().flatten().copied().collect();
        }
        let lying = if k > 0 && n > 0 { vec![(0, n as u32, (0..k).collect())] } else { Vec::new() };
        // A relation the SQL derived is named, so its reads are recorded; a base input's load is not.
        let name = (!key.base).then(|| table.clone());
        Ok(self.file_input(key, Arc::new(rec(name, Rows::frozen(k, rows, n), n, lying))))
    }

    /// `rec` filed as input `key`'s, its own (no relation of the input map's yet): the map's relation for it files
    /// it again where it gives no record of its own (`sync_inputs`).
    fn file_input(&self, key: &InputKey, rec: Arc<HeldRel>) -> Arc<HeldRel> {
        self.inputs.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), (0, Arc::clone(&rec)));
        rec
    }

    /// The versions given for a batch's `table` (`give_versions`): each a view of every row of its source, its columns
    /// `cols` (`None`: every column in order), filed (old, minus, plus, now) and returned.
    #[allow(clippy::type_complexity)]
    pub fn give_versions(&self, table: &str, types: &[u8], given: [(Arc<dyn vtab::Source>, Option<Vector<usize>>); 4]) -> [Arc<HeldRel>; 4] {
        let k = types.len();
        let vers = ["old", "minus", "plus", "now"];
        let mut at = 0;
        let recs = given.map(|(src, cols)| {
            let view = HeldView::new(src, cols.unwrap_or_else(|| (0..k).collect()), None, Vec::new(), None);
            let name = format!("{table} ({})", vers[at]);
            at += 1;
            Arc::new(HeldRel {
                name: Some(name),
                k,
                base: false,
                types: types.to_vec(),
                rows: Rows::new(k),
                n: 0,
                ndead: 0,
                dead: Vector::new(),
                lying: Vec::new(),
                kept: Vec::new(),
                sketches: Vec::new(),
                view: Some(Arc::new(view)),
                keyed: None,
                from: None,
                start: None,
                shared_orders: Arc::default(),
            })
        });
        self.given.write().unwrap_or_else(|e| e.into_inner()).insert(table.to_owned(), recs.clone());
        recs
    }

    /// The versions given for `tables` dropped (`take_versions`); every table's, for `None`.
    pub fn take_versions(&self, tables: Option<&[String]>) {
        let mut given = self.given.write().unwrap_or_else(|e| e.into_inner());
        match tables {
            Some(ts) => ts.iter().for_each(|t| {
                given.remove(t.as_str());
            }),
            None => given.clear(),
        }
    }

    /// Native relation `table`'s version `ver`: a given one (`give_versions`); else made from its record's start
    /// (`HeldStart`), as `blocks::bistate` reads its change: `New` the relation; `Old` its first rows with the rows dead
    /// then; `Minus` and `Plus` a view of its rows (`HeldRows`) by the ids gone since and added since, live. Made once
    /// for the record it is made from.
    pub fn version(&self, table: &str, ver: Ver) -> Result<Arc<HeldRel>, String> {
        if let Some(given) = self.given.read().unwrap_or_else(|e| e.into_inner()).get(table) {
            return Ok(Arc::clone(&given[match ver { Ver::Old => 0, Ver::Minus => 1, Ver::Plus => 2, Ver::New => 3 }]));
        }
        let held = self.derived(table).ok_or_else(|| format!("no native relation {table}"))?;
        if ver == Ver::New {
            return Ok(held);
        }
        let at = Arc::as_ptr(&held) as usize;
        let key = (table.to_owned(), ver);
        if let Some((from, rec)) = self.versions.lock().unwrap_or_else(|e| e.into_inner()).get(&key)
            && *from == at
        {
            return Ok(Arc::clone(rec));
        }
        let rec = Arc::new(version_of(&held, ver).ok_or_else(|| format!("{table} has no version (it did not start from a kept relation)"))?);
        self.versions.lock().unwrap_or_else(|e| e.into_inner()).insert(key, (at, Arc::clone(&rec)));
        Ok(rec)
    }
}

/// `held`'s version `ver` (not `New`), from its start: `None` without one.
fn version_of(held: &HeldRel, ver: Ver) -> Option<HeldRel> {
    let start = held.start.as_ref()?;
    let k = held.k;
    let plain = |rows: Rows, n: usize, dead: Vector<u64>, lying: Vec<(u32, u32, Vec<usize>)>, view: Option<Arc<HeldView>>| HeldRel {
        name: None,
        k,
        base: false,
        types: held.types.clone(),
        rows,
        n,
        ndead: dead.iter().map(|w| w.count_ones() as usize).sum(),
        dead,
        lying,
        kept: Vec::new(),
        sketches: Vec::new(),
        view,
        keyed: None,
        from: None,
        start: None,
        shared_orders: Arc::clone(&held.shared_orders),
    };
    match ver {
        Ver::New => None,
        Ver::Old => {
            let rows = held.rows.shared(start.n);
            let lying = stated(&rows, k, start.n).runs().filter(|(_, _, o)| o.by_values()).map(|(a, b, o)| (a, b, o.value_cols().collect())).collect();
            Some(plain(rows, start.n, (*start.dead).clone(), lying, None))
        }
        Ver::Minus | Ver::Plus => {
            let end = |n: usize| RowId::new(u32::try_from(n).expect("a relation's rows fit a row id"));
            let before = HeldState { rel: held, end: end(start.n), dead: &start.dead, since: None };
            let after = HeldState { rel: held, end: end(held.n), dead: &held.dead, since: Some(Since { end: end(start.n), flips: &start.kills }) };
            let v = Bistate::new(before, after);
            let ids: Vector<u32> = if ver == Ver::Minus { v.gone().map(RowId::get).collect() } else { v.added().map(RowId::get).collect() };
            // Over its rows with no dead marks, so a view's ids are the relation's own.
            let every = Arc::new(HeldRows::new(held.rows.shared(held.n), held.n, k));
            let view = HeldView::new(every, (0..k).collect(), Some(OnceLock::from(ids)), Vec::new(), None);
            let n = view.len();
            Some(plain(Rows::new(k), n, Vector::new(), Vec::new(), Some(Arc::new(view))))
        }
    }
}

/// Rows `0..n` as their values state they lie: in order on every column, split where a row falls below the one before.
fn stated(rows: &Rows, k: usize, n: usize) -> Laid {
    if k == 0 || n == 0 {
        return Laid::no_rows();
    }
    Laid::stated(n as u32, Order::every(k), &|r, c| rows.row(r, k)[c])
}

/// A held relation at one state (as setfix's `InState`): its rows up to `end`, those not in `dead` live, and its
/// recorded change since its start.
#[derive(Clone, Copy)]
struct HeldState<'r> {
    rel: &'r HeldRel,
    end: RowId,
    dead: &'r [u64],
    since: Option<Since<'r>>,
}

impl Read for HeldState<'_> {
    type Column<'s>
        = Cells<'s, Self>
    where
        Self: 's;

    fn arity(&self) -> usize {
        self.rel.k
    }

    fn end(&self) -> RowId {
        self.end
    }

    #[inline]
    fn live_word(&self, w: WordIndex) -> u64 {
        rerail_blocks::bistate::below(self.end, w) & !self.dead.get(w.get()).copied().unwrap_or(0)
    }

    fn get(&self, id: RowId, c: ColumnIndex) -> i64 {
        self.rel.rows.row(id.get(), self.rel.k)[c.get()]
    }

    fn since(&self) -> Option<Since<'_>> {
        self.since
    }

    fn column(&self, c: ColumnIndex) -> Self::Column<'_> {
        Cells::new(self, c)
    }
}

/// A held relation's rows as a source, every one of them, none marked dead, in the order their values state
/// (`stated`, found once): what a version's view of some of its rows reads (`version`).
pub struct HeldRows {
    rows: Rows,
    n: usize,
    k: usize,
    laid: OnceLock<Laid>,
}

impl HeldRows {
    pub fn new(rows: Rows, n: usize, k: usize) -> HeldRows {
        HeldRows { rows, n, k, laid: OnceLock::new() }
    }
}

impl vtab::Source for HeldRows {
    fn columns(&self) -> Vec<String> {
        (0..self.k).map(|c| format!("c{c}")).collect()
    }
    fn len(&self) -> usize {
        self.n
    }
    fn estimated_matches(&self, _: usize, batch: bool) -> usize {
        if batch { self.n * 8 } else { self.n }
    }
    fn indexed(&self, _: usize) -> bool {
        false
    }
    fn lookup(&self, _: usize, _: &[i64]) -> Option<Vector<usize>> {
        None
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.rows.row(row as u32, self.k)[column]
    }
    fn laid(&self) -> Laid {
        self.laid.get_or_init(|| stated(&self.rows, self.k, self.n)).clone()
    }
}

/// A cell as SQL read it, a column of type `ty` (`i` an integer, `s` a symbol: a text interned, `atom`).
fn read_value(v: ValueRef<'_>, ty: u8, atom: &mut dyn FnMut(&str) -> i64) -> Result<i64, String> {
    match (v, ty) {
        (ValueRef::Integer(i), b'i' | b's') => Ok(i),
        (ValueRef::Text(t), b's') => Ok(atom(std::str::from_utf8(t).map_err(|e| e.to_string())?)),
        (other, _) => Err(format!("unexpected value {other:?} for a column of type {}", ty as char)),
    }
}

/// A base input over a bound source, read in place (setfix's `view`, moved): `main.<table>` with `<col> = <int>`
/// filters (joined by AND), its columns named, or an attached schema's stored table (`stored::stored_table`, `path`
/// its database's). `None` when the table is not a bound source or the select is another shape (it is loaded then).
pub fn view(db: vtab::Db<'_>, path: &str, table: &str, cols: &str) -> Option<HeldView> {
    let (schema, rest) = table.split_once('.')?;
    let (name, filters) = match rest.split_once(" WHERE ") {
        Some((n, f)) => (n, Some(f)),
        None => (rest, None),
    };
    // The name as the statement writes it: a relation named like a SQLite keyword is quoted (`main."plan"`,
    // `sql::ident`), and is bound by its own name (O-pse-alone-strict).
    let name = &*sql_names::unquote(name);
    let src = if schema == "main" {
        vtab::bound_source(db, name)?
    } else {
        // The columns read and those filtered.
        let filtered = filters.into_iter().flat_map(|f| f.split(" AND ")).filter_map(|f| f.split_once(" = ").map(|(c, _)| c));
        let need: Vec<&str> = cols.split(',').filter(|c| c.trim() != "1").chain(filtered).collect();
        stored::stored_table(db.sql().ok()?, path, schema, name, &need)?
    };
    let src = src.frozen().unwrap_or(src);
    // Its columns as its table names them (`vtab::named`): a relation handed on as `c0`, `c1` under a base one's name
    // (`value`) is read by the base names, as its statements write them.
    let names = if schema == "main" { vtab::named(name, src.as_ref()) } else { src.columns() };
    let column = |c: &str| names.iter().position(|n| n == c.trim());
    // `SELECT 1`: whether rows are there (a gate's `done_N(0)`), no columns read.
    let cols: Vector<usize> = if cols.trim() == "1" { Vector::new() } else { cols.split(',').map(column).collect::<Option<_>>()? };
    let mut eqs = Vec::new();
    for f in filters.map(|f| f.split(" AND ").collect::<Vec<_>>()).unwrap_or_default() {
        let (c, v) = f.split_once(" = ")?;
        eqs.push((column(c)?, v.trim().parse::<i64>().ok()?));
    }
    // A filtered view's rows are found on its first scan (`HeldView::ids`).
    let ids = (!eqs.is_empty()).then(OnceLock::new);
    Some(HeldView::new(src, cols, ids, eqs, Some(Arc::from(name))))
}
