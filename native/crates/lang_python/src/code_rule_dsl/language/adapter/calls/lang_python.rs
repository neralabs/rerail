//! Moved from `calls.rs` by the crate split (tools/cratify/moves.tsv).

use super::*;
use crate::code_rule_dsl::language::adapter::python::Python;
use crate::code_rule_dsl::calls::closure::lang_python::PythonLinks as _;

impl CallRules for Python {
    const SUPPORTED: bool = true;
    const NAMES: Option<Family> = Some(Family::Python);
    const CALL_KINDS: &'static [&'static str] = &["call"];
    const FUNCTION_KINDS: &'static [&'static str] = &["function_definition"];
    const SEED_LANGUAGE: Option<&'static str> = None;
    const SUBCLASSES: bool = true;

    fn feature(_: CallFeature) -> Result<(), Refusal> {
        Ok(())
    }

    fn summary<D: Doc>(
        root: &Node<'_, D>,
        _: &str,
        module: Option<&ModulePath>,
        table: Option<&ScopeTable>,
        has_errors: bool,
    ) -> Summary {
        // A tape's document is read directly (`tape::direct`), as the scope visit reads it.
        let doc: &dyn std::any::Any = root.get_doc();
        if let Some(tape) = doc.downcast_ref::<crate::code_rule_dsl::tape::TapeDoc>() {
            return tape.direct(DirectSummary { at: root.node_id() as u32, table, module, has_errors });
        }
        crate::code_rule_dsl::calls::summary::python::extract(root, table, module, has_errors)
    }

    /// A tape's table and summary from one sweep (`scope::python::visit_with`, the summary's `Recorder` beside the
    /// table's handlers).
    fn summarize<D: Doc>(
        root: &Node<'_, D>,
        language: GrammarDialect,
        _: &str,
        module: Option<&ModulePath>,
        has_errors: bool,
        cap: usize,
        deadline: &dyn Fn() -> bool,
        reading: crate::code_rule_dsl::scope::Reading,
    ) -> Option<(Summary, Option<ScopeTable>)> {
        let doc: &dyn std::any::Any = root.get_doc();
        let tape = doc.downcast_ref::<crate::code_rule_dsl::tape::TapeDoc>()?;
        Some(tape.direct(DirectBoth { root, language, module, has_errors, cap, deadline, reading }))
    }

    /// Python names the module, whose members may hide in it.
    fn unread(module: Option<&ModulePath>) -> Summary {
        crate::code_rule_dsl::calls::summary::python::extract(
            &GrammarDialect::Python.ast_grep("").root(),
            None,
            module,
            true,
        )
    }

    fn tables(
        table: impl FnOnce() -> Option<Arc<ScopeTable>>,
        module: impl FnOnce() -> Option<Arc<ModulePath>>,
        _: impl FnOnce() -> Option<crate::code_rule_dsl::scope::NameTable>,
    ) -> Option<FileTables> {
        Some(FileTables { table: table()?, module: module(), names: None })
    }

    fn callee_at<'t, D: Doc>(
        node: &Node<'t, D>,
        summary: &Summary,
        tables: impl FnOnce() -> Option<FileTables>,
    ) -> Option<Option<Callee>> {
        let FileTables { table, module, .. } = tables()?;
        Some(crate::code_rule_dsl::calls::summary::python::callee_at(
            &table,
            module.as_deref(),
            summary,
            node,
        ))
    }

    /// A definition a later binding replaces is no longer what its name denotes.
    fn definition_keys<I: Iterator<Item = LinkId>>(
        _: &LinkNames,
        name: LinkId,
        flags: u8,
        spellings: impl FnOnce(LinkId) -> I,
        key: impl FnMut(LinkId),
    ) {
        if flags & SHADOWED == 0 {
            spellings(name).for_each(key);
        }
    }

    fn label(name: &str) -> Cow<'_, str> {
        Cow::Borrowed(name)
    }

    fn link(graph: &Graph, name: LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Link {
        graph.link_python(&name, hops, followed)
    }
}

/// Python's scope table and summary of the subtree at `root`, over its tape read directly, by one sweep.
struct DirectBoth<'a, 'n, D: Doc> {
    root: &'a Node<'n, D>,
    language: GrammarDialect,
    module: Option<&'a ModulePath>,
    has_errors: bool,
    cap: usize,
    deadline: &'a dyn Fn() -> bool,
    reading: crate::code_rule_dsl::scope::Reading,
}

impl<D: Doc> rerail_lang::code_rule_dsl::tape::direct::OnDirect for DirectBoth<'_, '_, D> {
    type Out = (Summary, Option<ScopeTable>);
    fn on<T: rerail_lang::code_rule_dsl::tape::direct::Tape>(
        self,
        tape: rerail_lang::code_rule_dsl::tape::direct::TNode<'_, T>,
    ) -> Self::Out {
        use crate::code_rule_dsl::calls::summary::python::{Recorder, extract, extract_recorded};
        use crate::code_rule_dsl::scope::python::{check, visit_with};
        let root = tape.node(self.root.node_id() as u32);
        let mut recorder = Recorder::default();
        let mut swept = false;
        let table = ScopeTable::build_by(
            self.root.clone(),
            self.language,
            self.cap,
            self.deadline,
            self.reading,
            self.module,
            &mut |builder| {
                swept = true;
                visit_with(builder, &root, self.reading, &mut recorder)
            },
        )
        .ok();
        // A table not built (or a program's, read as its embedder says): the summary's handler swept alone.
        if table.is_none() || !swept {
            recorder = Recorder::default();
            let _ = crate::code_rule_dsl::scope::sweep::sweep(&root, &mut recorder);
        }
        let summary = extract_recorded(&root, recorder, table.as_ref(), self.module, self.has_errors);
        // The check (`RERAIL_SWEEP_CHECK`): the summary also by the walk.
        if let Some(mode) = check::mode()
            && extract(&root, table.as_ref(), self.module, self.has_errors) != summary
        {
            check::report(mode, &self.root.text(), "summary differs");
        }
        (summary, table)
    }
}

/// Python's summary of the subtree at `at`, over a tape read directly.
struct DirectSummary<'a> {
    at: u32,
    table: Option<&'a ScopeTable>,
    module: Option<&'a ModulePath>,
    has_errors: bool,
}

impl rerail_lang::code_rule_dsl::tape::direct::OnDirect for DirectSummary<'_> {
    type Out = Summary;
    fn on<T: rerail_lang::code_rule_dsl::tape::direct::Tape>(
        self,
        root: rerail_lang::code_rule_dsl::tape::direct::TNode<'_, T>,
    ) -> Summary {
        crate::code_rule_dsl::calls::summary::python::extract(&root.node(self.at), self.table, self.module, self.has_errors)
    }
}
