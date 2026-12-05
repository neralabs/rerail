//! A reader's and a producer's side of the order planner's choices (the design "The Order Planner"): the planner
//! is below setfix (`rerail_exec::orders`: the run's record of its reads, each read's form, the orders a producer
//! writes for its later readers, the reads built at freeze). Setfix hands it a relation's facts and makes what it
//! planned: a reader's open the form its caller hands `InRel::made_index` (`InRel::planned_form`), a producer's open
//! the orders `written` names, a freeze the reads `build_at_freeze` names. It counts what each read was served by
//! (`served`).
use super::{InRel, Rel};
use crate::code_rule_dsl::logic::access::Form;
pub(super) use rerail_exec::orders::{note, orders_arm, planner_on, waves_unshared, why_unbuilt};
/// The join search's price of a keyed read, by the form its open would make (P5, `orders::read_price`), and whether a
/// relation has the shape it is priced by.
pub use rerail_exec::orders::{has_shape, read_price};

/// Records `name`'s shape as a freeze would (`orders::shape`): `rows` rows lying in order on `lead`, a producer's or not.
#[cfg(any(test, feature = "test-hooks"))]
pub fn shape_for_tests(name: &str, k: usize, rows: u64, lead: &[usize], produced: bool) {
    rerail_exec::orders::shape(name, k, rows, lead, produced);
}

/// Counts a read's form as served, by name (the run's profile).
fn count(what: &str) {
    rerail_exec::orders::count(what);
}

/// Whether a reader's open passes over the order its relation's producer wrote it for this chunk
/// (`RERAIL_FORMS=waves-unread`, `orders::unread`).
pub(super) fn unread(rel: &InRel, cols: &[usize]) -> bool {
    rel.name.get().is_some_and(|name| rerail_exec::orders::unread(name, rel.k, cols))
}

/// The orders each of `rels` writes with its rows for its later readers, as the order planner plans them
/// (`orders::writes`): each written from now (`Rel::want_order`), an order past its first. The planned writes.
pub(super) fn written(rels: &mut [Rel]) -> Vec<rerail_exec::ProducerWrite> {
    let writes = {
        let facts: Vec<rerail_exec::orders::Produced<'_>> = rels.iter().map(|r| rerail_exec::orders::Produced {
            name: r.table.as_str(),
            k: r.k,
            distinct: (0..r.k).map(|c| r.sketches.get(c).map(|s| s.ndv() as u64)).collect(),
            first: r.idx.first().map_or(&[][..], |ix| ix.key_cols()),
            hash: r.idx.first().map_or(&[][..], |ix| ix.hash_key()),
        }).collect();
        rerail_exec::orders::writes(&facts)
    };
    for w in &writes {
        rels[w.rel].want_order(&w.cols, w.form == Form::WaveHashOrder);
    }
    writes
}

/// The design "The Order Planner", P4: freeze builds the planned forms. Each of `rels`, frozen at its producer's close
/// (`close`) before any reader opens it, has each read every earlier chunk recorded of it opened as its reader's open
/// would (`InRel::index`, the planner's form handed it: `InRel::planned_form`) and kept, and what that open left to the walk
/// made (an order's runs); every reader's open then finds it made. In parallel, a read a job. A read some chunks made
/// and others not keeps its planned form, made at its first probe: built at freeze it was made in every chunk and read
/// in some (844 forms of 3.5 M rows on the all corpus); made at its probe it costs the same where it is read and
/// nothing where it is not. A read whose form is free (its rows in place, a kept order) costs its job nothing. The
/// number of forms made.
pub(super) fn build_at_freeze(rels: &[std::sync::Arc<InRel>]) -> usize {
    if !planner_on() || !super::access::on() {
        return 0;
    }
    let frozen: Vec<&std::sync::Arc<InRel>> = rels.iter().filter(|r| r.view.is_none() && !r.base && r.k > 0 && r.name.get().is_some()).collect();
    if frozen.is_empty() {
        return 0;
    }
    // What the next chunks' join search prices each one's reads by (`orders::read_price`, P5).
    for r in &frozen {
        rerail_exec::orders::shape(r.name.get().expect("named"), r.k, r.len() as u64, &r.lying_lead(), !r.base);
    }
    // The reads the order planner builds at this freeze (`orders::freeze_builds`).
    let names: Vec<(&str, usize)> = frozen.iter().map(|r| (r.name.get().expect("named").as_str(), r.k)).collect();
    let jobs: Vec<(&std::sync::Arc<InRel>, Vec<usize>)> = rerail_exec::orders::freeze_builds(&names).into_iter().map(|(i, cols)| (frozen[i], cols)).collect();
    static SPIKE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
    if *SPIKE {
        for rel in rels {
            let cols: Vec<&Vec<usize>> = jobs.iter().filter(|(r, _)| std::sync::Arc::ptr_eq(r, rel)).map(|(_, c)| c).collect();
            eprintln!("O125 freeze {} k {} at {:p}: builds {cols:?}", rel.name.get().map_or("?", String::as_str), rel.k, std::sync::Arc::as_ptr(rel));
        }
    }
    if jobs.is_empty() {
        return 0;
    }
    let _span = crate::code_rule_dsl::logic::profile::span(|| "freeze: the reads' planned forms built (P4)".into());
    use rayon::prelude::*;
    use rerail_context::CarriedExt;
    let made: Vec<std::sync::Arc<super::Csr>> = rerail_context::on_cores(|| jobs.par_iter().carried().filter_map(|(rel, cols)| super::access::as_ahead(|| {
        let ix = rel.index(cols);
        if ix.ordered.is_some() {
            let _ = ix.runs(rel);
        }
        (ix.block.is_some() || ix.ordered.is_some() || !ix.value_bits.is_empty()).then_some(ix)
    })).collect());
    for ix in &made {
        super::access::form_built_ahead(ix);
    }
    if *SPIKE {
        for ix in &made {
            let rel = jobs.iter().find(|(r, c)| r.idx.lock().unwrap().get(&c.iter().fold(0u64, |m, &x| m | 1 << x)).and_then(|k| k.get()).is_some_and(|k| std::sync::Arc::ptr_eq(k, ix))).map(|(r, _)| r);
            eprintln!("O125 form built {} rows {} by {:?} block {} order {} at {:p}", rel.and_then(|r| r.name.get()).map_or("?", String::as_str), rel.map_or(0, |r| r.len()), ix.cols, ix.block.is_some(), ix.ordered.is_some(), std::sync::Arc::as_ptr(ix));
        }
    }
    made.len()
}

/// Counts the form a reader's open served a read by (`made_index`), against the form planned for it (`InRel::planned_form`: none
/// where it was not asked, or had no record). A producer's order read where it was written was planned at its open.
pub(super) fn served(form: Option<Form>, planned: Option<Form>) {
    match (form, planned) {
        (Some(f), _) if f.written_by_producer() => count(&format!("{f:?}, its producer's, as planned")),
        (Some(Form::InPlace), _) => count("InPlace, its rows lying in the key's order"),
        (Some(f), Some(p)) if f == p => count(&format!("{f:?}, as planned")),
        (Some(f), Some(p)) if p.written_by_producer() => count(&format!("{f:?}, today's shape: {p:?} planned, its producer wrote none")),
        (Some(f), Some(p)) => count(&format!("{f:?}, today's shape: {p:?} planned")),
        (Some(f), None) => count(&format!("{f:?}, today's shape (unplanned)")),
        (None, _) => count("none of the planner's forms"),
    }
}
