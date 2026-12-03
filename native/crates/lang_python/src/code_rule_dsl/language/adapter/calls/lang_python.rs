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
