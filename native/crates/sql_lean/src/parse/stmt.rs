//! The program and its statements: queries (`_dml_read`), writes (`_dml_write`), and the
//! definitions the parser reads (`create table`, `create index`, `create view`, `drop`, `alter
//! table`'s common forms, `set`, `reset`, `comment on`). Any other statement is refused.

use super::expr::AFTER_TERM;
use super::*;

/// The keywords a relation's alias may not be: what may follow a relation.
const AFTER_RELATION: &[K] = AFTER_TERM;

/// The type keywords `_param_name` takes as an identifier (`@identifier{keyword_text}`, …).
const PARAM_NAMES: &[K] = &[
    K::KeywordImage,
    K::KeywordSmallserial,
    K::KeywordSerial,
    K::KeywordBigserial,
    K::KeywordMoney,
    K::KeywordSmallmoney,
    K::KeywordString,
    K::KeywordText,
    K::KeywordUuid,
    K::KeywordJsonb,
    K::KeywordXml,
    K::KeywordBytea,
    K::KeywordInet,
    K::KeywordDate,
    K::KeywordDatetime,
    K::KeywordDatetime2,
    K::KeywordSmalldatetime,
    K::KeywordTimestamptz,
    K::KeywordGeometry,
    K::KeywordGeography,
    K::KeywordBox2d,
    K::KeywordBox3d,
    K::KeywordOid,
    K::KeywordName,
    K::KeywordRegclass,
    K::KeywordRegnamespace,
    K::KeywordRegproc,
    K::KeywordRegtype,
];

impl P<'_, '_> {
    /// `program`: statements, each but the last ended by `;`.
    pub(super) fn program(&mut self) -> R<()> {
        let root = self.open_program();
        loop {
            let t = self.peek()?;
            if t.t == T::Eof {
                break;
            }
            if self.send()? {
                continue;
            }
            self.statement()?;
            if self.punct(b";", K::TSemi)?.is_none() && !self.send()? {
                if self.peek()?.t != T::Eof {
                    return self.refuse();
                }
                break;
            }
        }
        self.close_program(root);
        Ok(())
    }

    /// A psql command that sends the query buffer (`\\gset`), where one is next: `program`'s
    /// `meta_command`, in a statement's `;` place.
    fn send(&mut self) -> R<bool> {
        let t = self.peek()?;
        if t.t != T::Punct || self.byte(t.s) != b'\\' {
            return Ok(false);
        }
        let e = self.send_end(t.s);
        self.take(Tok { e, ..t });
        self.leaf(K::MetaCommand, 0, t.s, e);
        Ok(true)
    }

    /// `statement`.
    fn statement(&mut self) -> R<()> {
        self.depth = 0;
        let t = self.peek()?;
        if t.t != T::Word {
            return self.refuse();
        }
        let mut ws = self.words()?;
        if ws.len() == 1 && ws[0].1 == K::KeywordBegin {
            // A transaction (`begin; …; commit`), which tree-sitter prefers where it holds
            // (`prec_dynamic(1)`): not a statement. Else `begin` alone, a statement.
            let pos = t.s;
            if !self.no_tx.contains(&pos) {
                let saved = self.save();
                if self.transaction().is_ok() {
                    return Ok(());
                }
                self.restore(saved);
                self.no_tx.insert(pos);
            }
            // A `block` (`begin; …; end`), pushed in the statement's place.
            if !self.no_block.contains(&pos) {
                let saved = self.save();
                if self.block().is_ok() {
                    return Ok(());
                }
                self.restore(saved);
                self.no_block.insert(pos);
            }
        }
        let m = self.open(K::Statement, 0)?;
        let explained = ws.first().is_some_and(|&(_, k)| k == K::KeywordExplain) && ws.len() == 1;
        if explained {
            // `explain [analyze] [verbose]`: the statement's own keywords, before it.
            self.expect(K::KeywordExplain)?;
            self.kw(K::KeywordAnalyze)?;
            self.kw(K::KeywordVerbose)?;
            if self.at_punct(b"(")? {
                return self.refuse();
            }
            ws = self.words()?;
        }
        let Some(&(_, k)) = ws.first() else { return self.refuse() };
        if ws.len() > 1 {
            return self.refuse();
        }
        match k {
            K::KeywordSelect | K::KeywordValues => self.dml_read()?,
            K::KeywordWith => {
                self.cte_list()?;
                if self.is(K::KeywordInsert)? || self.is(K::KeywordUpdate)? || self.is(K::KeywordDelete)? {
                    self.dml_write()?;
                } else {
                    self.query()?;
                }
            }
            K::KeywordInsert | K::KeywordUpdate | K::KeywordDelete => self.dml_write()?,
            K::KeywordCreate => self.create()?,
            K::KeywordDrop => self.drop()?,
            K::KeywordAlter => self.alter()?,
            K::KeywordSet => self.set_statement()?,
            K::KeywordReset => self.reset_statement()?,
            K::KeywordRefresh => self.refresh()?,
            K::KeywordTruncate => self.truncate()?,
            K::KeywordComment => self.comment_statement()?,
            K::KeywordGrant | K::KeywordRevoke => self.grant_or_revoke(k)?,
            // `explain begin`: not read (a transaction is no statement to explain).
            K::KeywordBegin if explained => return self.refuse(),
            K::KeywordBegin => self.transaction_statement()?,
            K::KeywordLock => self.lock_table()?,
            K::KeywordCommit | K::KeywordRollback | K::KeywordEnd | K::KeywordAbort | K::KeywordSavepoint | K::KeywordRelease | K::KeywordStart => self.transaction_statement()?,
            K::KeywordCall => {
                let c = self.open(K::CallStatement, 0)?;
                self.expect(K::KeywordCall)?;
                let e = self.expr(0, 0)?;
                if self.kind_at(e) != K::Invocation {
                    return self.refuse();
                }
                self.close(c);
            }
            K::KeywordDo => {
                let c = self.open(K::DoStatement, 0)?;
                self.expect(K::KeywordDo)?;
                if self.is(K::KeywordLanguage)? {
                    self.function_option()?;
                    self.function_string()?;
                } else {
                    self.function_string()?;
                    if self.is(K::KeywordLanguage)? {
                        self.function_option()?;
                    }
                }
                self.close(c);
            }
            _ => return self.refuse(),
        }
        self.close(m);
        Ok(())
    }

    /// `_dml_read`: a query, its common table expressions first.
    pub(super) fn dml_read(&mut self) -> R<()> {
        if self.is(K::KeywordWith)? {
            self.cte_list()?;
        }
        self.query()
    }

    /// `_cte`: `with [recursive] a as (…), …`.
    fn cte_list(&mut self) -> R<()> {
        self.expect(K::KeywordWith)?;
        if self.is(K::KeywordRecursive)? {
            self.expect(K::KeywordRecursive)?;
        }
        loop {
            let m = self.open(K::Cte, 0)?;
            self.expect_ident(NONE, 0)?;
            if self.at_punct(b"(")? {
                self.expect_punct(b"(", K::TLParen)?;
                loop {
                    self.expect_ident(NONE, f::ARGUMENT)?;
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                }
                self.expect_punct(b")", K::TRParen)?;
            }
            self.expect(K::KeywordAs)?;
            if self.is(K::KeywordNot)? || self.is(K::KeywordMaterialized)? {
                return self.refuse();
            }
            self.expect_punct(b"(", K::TLParen)?;
            let s = self.open(K::Statement, 0)?;
            if self.is(K::KeywordInsert)? || self.is(K::KeywordUpdate)? || self.is(K::KeywordDelete)? {
                self.dml_write()?;
            } else {
                self.dml_read()?;
            }
            self.close(s);
            self.expect_punct(b")", K::TRParen)?;
            if self.is(K::KeywordSearch)? || self.is(K::KeywordCycle)? {
                return self.refuse();
            }
            self.close(m);
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        Ok(())
    }

    /// A query: a select statement, or a set operation of them.
    fn query(&mut self) -> R<()> {
        let m = self.mark()?;
        self.select_statement()?;
        if self.is(K::KeywordUnion)? || self.is(K::KeywordExcept)? || self.is(K::KeywordIntersect)? {
            loop {
                if self.kw_field(K::KeywordUnion, f::OPERATION)?.is_some() {
                    if self.kw_field(K::KeywordAll, f::OPERATION)?.is_none() {
                        self.kw_field(K::KeywordDistinct, f::OPERATION)?;
                    }
                } else if self.kw_field(K::KeywordExcept, f::OPERATION)?.is_some() || self.kw_field(K::KeywordIntersect, f::OPERATION)?.is_some() {
                    self.kw_field(K::KeywordDistinct, f::OPERATION)?;
                } else {
                    break;
                }
                self.select_statement()?;
            }
            self.tail()?;
            self.node(K::SetOperation, m);
        }
        Ok(())
    }

    /// `_select_statement`: `select …` (with its `from`), `values …`, or one in parentheses.
    fn select_statement(&mut self) -> R<()> {
        self.deeper()?;
        if self.punct(b"(", K::TLParen)?.is_some() {
            if !self.is(K::KeywordSelect)? && !self.is(K::KeywordValues)? {
                return self.refuse();
            }
            self.select_statement()?;
            self.expect_punct(b")", K::TRParen)?;
        } else if self.is(K::KeywordValues)? {
            self.values()?;
            self.tail()?;
        } else {
            self.select()?;
            if self.is(K::KeywordInto)? {
                return self.refuse();
            }
            if self.is(K::KeywordFrom)? {
                self.from()?;
            } else {
                if self.is(K::KeywordWhere)? {
                    self.where_()?;
                }
                self.group_or_having()?;
                if self.is(K::KeywordWindow)? {
                    self.window_clause()?;
                }
                self.tail()?;
            }
        }
        self.depth -= 1;
        Ok(())
    }

    /// `values (…), (…)`.
    fn values(&mut self) -> R<()> {
        let m = self.open(K::Values, 0)?;
        self.expect(K::KeywordValues)?;
        loop {
            if !self.at_punct(b"(")? {
                return self.refuse();
            }
            let id = self.paren()?;
            match self.kind_at(id) {
                K::List => {}
                K::ParenthesizedExpression => self.retype(id, K::List),
                _ => return self.refuse(),
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.close(m);
        Ok(())
    }

    /// `select [all | distinct [on (…)]] terms`.
    fn select(&mut self) -> R<()> {
        let m = self.open(K::Select, 0)?;
        self.expect(K::KeywordSelect)?;
        if self.kw(K::KeywordAll)?.is_none() && self.kw(K::KeywordDistinct)?.is_some() && self.kw(K::KeywordOn)?.is_some() {
            self.expect_punct(b"(", K::TLParen)?;
            loop {
                self.expr(0, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.expect_punct(b")", K::TRParen)?;
        }
        if !self.ends_select()? {
            self.select_expression()?;
        }
        self.close(m);
        Ok(())
    }

    /// Whether the select list is empty: the next token ends the select.
    fn ends_select(&mut self) -> R<bool> {
        let t = self.peek()?;
        Ok(match t.t {
            T::Eof => true,
            T::Punct => matches!(self.byte(t.s), b';' | b')'),
            T::Word => {
                let ws = self.words()?;
                ws.iter().any(|&(_, k)| matches!(k, K::KeywordFrom | K::KeywordWhere | K::KeywordUnion | K::KeywordExcept | K::KeywordIntersect | K::KeywordOrder | K::KeywordLimit | K::KeywordGroup | K::KeywordInto | K::KeywordFor | K::KeywordCreate | K::KeywordOn))
            }
            _ => false,
        })
    }

    /// `select_expression`: terms, `,` between them.
    pub(super) fn select_expression(&mut self) -> R<u32> {
        let m = self.open(K::SelectExpression, 0)?;
        loop {
            self.term()?;
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        Ok(self.close(m))
    }

    /// `from`: relations and joins, then the clauses after them.
    fn from(&mut self) -> R<()> {
        let m = self.open(K::From, 0)?;
        self.expect(K::KeywordFrom)?;
        self.relation()?;
        loop {
            if self.punct(b",", K::TComma)?.is_some() {
                self.relation()?;
            } else if !self.join()? {
                break;
            }
        }
        if self.is(K::KeywordWhere)? {
            self.where_()?;
        }
        self.group_or_having()?;
        if self.is(K::KeywordWindow)? {
            self.window_clause()?;
        }
        self.tail()?;
        self.close(m);
        Ok(())
    }

    /// `where predicate`.
    pub(super) fn where_(&mut self) -> R<()> {
        let m = self.open(K::Where, 0)?;
        self.expect(K::KeywordWhere)?;
        self.expr(0, f::PREDICATE)?;
        self.close(m);
        Ok(())
    }

    /// `_group_by_item`s, by commas: expressions, `rollup (…)` and `cube (…)`
    /// (`cube_rollup_clause`), `grouping sets (…)` (`grouping_sets_clause`).
    fn group_by_items(&mut self) -> R<()> {
        loop {
            let m = self.mark()?;
            if (self.is(K::KeywordRollup)? || self.is(K::KeywordCube)?) && self.next_is_paren()? {
                if self.kw(K::KeywordRollup)?.is_none() {
                    self.expect(K::KeywordCube)?;
                }
                self.expect_punct(b"(", K::TLParen)?;
                loop {
                    self.expr(0, 0)?;
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                }
                self.expect_punct(b")", K::TRParen)?;
                self.node(K::CubeRollupClause, m);
            } else if self.is(K::KeywordGrouping)? && !self.next_is(K::KeywordSets)? {
                // `grouping` lexes as the keyword here: no field.
                return self.refuse();
            } else if self.is(K::KeywordGrouping)? {
                self.expect(K::KeywordGrouping)?;
                self.expect(K::KeywordSets)?;
                self.expect_punct(b"(", K::TLParen)?;
                self.group_by_items()?;
                self.expect_punct(b")", K::TRParen)?;
                self.node(K::GroupingSetsClause, m);
            } else {
                self.expr(0, 0)?;
            }
            if self.punct(b",", K::TComma)?.is_none() {
                return Ok(());
            }
        }
    }

    /// `group by …` (with its `having`), or a `having` alone.
    fn group_or_having(&mut self) -> R<()> {
        if self.is(K::KeywordGroup)? {
            let m = self.open(K::GroupBy, 0)?;
            self.expect(K::KeywordGroup)?;
            self.expect(K::KeywordBy)?;
            if self.is(K::KeywordAll)? || self.is(K::KeywordDistinct)? {
                return self.refuse();
            }
            self.group_by_items()?;
            if self.kw(K::KeywordHaving)?.is_some() {
                self.expr(0, 0)?;
            }
            self.close(m);
        } else if self.kw(K::KeywordHaving)?.is_some() {
            self.expr(0, 0)?;
        }
        Ok(())
    }

    /// The clauses that end a query: `order by`, `limit`, `offset`; a `fetch` or `for` is refused.
    fn tail(&mut self) -> R<()> {
        if self.is(K::KeywordOrder)? {
            self.order_by()?;
        }
        self.limit_offset()
    }

    /// `window w as (…), …`.
    fn window_clause(&mut self) -> R<()> {
        let m = self.open(K::WindowClause, 0)?;
        self.expect(K::KeywordWindow)?;
        loop {
            self.expect_ident(NONE, 0)?;
            self.expect(K::KeywordAs)?;
            self.window_specification()?;
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.close(m);
        Ok(())
    }

    /// `(w partition by … order by … frame)`, each part optional.
    pub(super) fn window_specification(&mut self) -> R<()> {
        let m = self.open(K::WindowSpecification, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        let t = self.peek()?;
        if matches!(t.t, T::Word | T::Quoted) && !self.is(K::KeywordPartition)? && !self.is(K::KeywordOrder)? && !self.is(K::KeywordRows)? && !self.is(K::KeywordRange)? && !self.is(K::KeywordGroups)? {
            self.expect_ident(Ctx::Unsure(&[]), 0)?;
        }
        if self.is(K::KeywordPartition)? {
            let p = self.open(K::PartitionBy, 0)?;
            self.expect(K::KeywordPartition)?;
            self.expect(K::KeywordBy)?;
            loop {
                self.expr(0, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.close(p);
        }
        if self.is(K::KeywordOrder)? {
            self.order_by()?;
        }
        if self.is(K::KeywordRows)? || self.is(K::KeywordRange)? || self.is(K::KeywordGroups)? {
            self.window_frame()?;
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(m);
        Ok(())
    }

    /// `rows | range | groups [between] frame [and frame]`; `exclude` is refused.
    fn window_frame(&mut self) -> R<()> {
        let m = self.open(K::WindowFrame, 0)?;
        let k = self.words()?.first().map(|&(_, k)| k).unwrap_or(K::KeywordRows);
        self.expect(k)?;
        if self.kw(K::KeywordBetween)?.is_some() {
            self.frame_definition()?;
            if self.kw(K::KeywordAnd)?.is_some() {
                self.frame_definition()?;
            }
        } else {
            self.frame_definition()?;
        }
        if self.is(K::KeywordExclude)? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `unbounded preceding | following`, `current row`, `n preceding | following` (a number or a
    /// name; other expressions are refused).
    fn frame_definition(&mut self) -> R<()> {
        let m = self.open(K::FrameDefinition, 0)?;
        if self.kw(K::KeywordUnbounded)?.is_some() {
            if self.kw(K::KeywordPreceding)?.is_none() {
                self.expect(K::KeywordFollowing)?;
            }
        } else if self.kw(K::KeywordCurrent)?.is_some() {
            self.expect(K::KeywordRow)?;
        } else {
            let t = self.peek()?;
            if t.t != T::Num || !self.src[t.s..t.e].iter().all(u8::is_ascii_digit) {
                return self.refuse();
            }
            self.take(t);
            let field = if self.is(K::KeywordPreceding)? { f::START } else { f::END };
            self.leaf(K::Literal, field, t.s, t.e);
            if self.kw(K::KeywordPreceding)?.is_none() {
                self.expect(K::KeywordFollowing)?;
            }
        }
        self.close(m);
        Ok(())
    }

    /// `direction`: `asc` or `desc`, next.
    fn direction(&mut self) -> R<()> {
        let d = self.open(K::Direction, 0)?;
        if self.kw(K::KeywordAsc)?.is_none() {
            self.expect(K::KeywordDesc)?;
        }
        self.close(d);
        Ok(())
    }

    /// `order by target, …`.
    pub(super) fn order_by(&mut self) -> R<()> {
        {
            let m = self.open(K::OrderBy, 0)?;
            self.expect(K::KeywordOrder)?;
            self.expect(K::KeywordBy)?;
            loop {
                let t = self.open(K::OrderTarget, 0)?;
                self.expr(0, 0)?;
                if self.is(K::KeywordAsc)? || self.is(K::KeywordDesc)? {
                    self.direction()?;
                } else if self.is(K::KeywordUsing)? {
                    return self.refuse();
                }
                if self.kw(K::KeywordNulls)?.is_some() && self.kw(K::KeywordFirst)?.is_none() {
                    self.expect(K::KeywordLast)?;
                }
                self.close(t);
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.close(m);
        }
        Ok(())
    }

    /// `limit`, `offset` (and `fetch`, `for`, refused).
    fn limit_offset(&mut self) -> R<()> {
        if self.is(K::KeywordLimit)? {
            let m = self.open(K::Limit, 0)?;
            self.expect(K::KeywordLimit)?;
            if self.kw(K::KeywordAll)?.is_none() {
                self.expr(0, 0)?;
            }
            if self.is(K::KeywordOffset)? {
                self.offset()?;
            }
            self.close(m);
        } else if self.is(K::KeywordOffset)? {
            self.offset()?;
            if self.is(K::KeywordLimit)? {
                return self.refuse();
            }
        }
        if self.is(K::KeywordFetch)? {
            // `fetch_clause`: `fetch first|next [n] row|rows only|with ties`.
            let m = self.open(K::FetchClause, 0)?;
            self.expect(K::KeywordFetch)?;
            if self.kw(K::KeywordFirst)?.is_none() {
                self.expect(K::KeywordNext)?;
            }
            if !self.is(K::KeywordRow)? && !self.is(K::KeywordRows)? {
                self.expr(0, 0)?;
            }
            if self.kw(K::KeywordRow)?.is_none() {
                self.expect(K::KeywordRows)?;
            }
            if self.kw(K::KeywordOnly)?.is_none() {
                self.expect(K::KeywordWith)?;
                self.expect(K::KeywordTies)?;
            }
            self.close(m);
        }
        // `for_clause`s: `for update | no key update | share | key share [of t, …] [nowait | skip
        // locked]`. A `limit` after them is refused.
        while self.is(K::KeywordFor)? {
            let m = self.open(K::ForClause, 0)?;
            self.expect(K::KeywordFor)?;
            if self.kw(K::KeywordUpdate)?.is_none() && self.kw(K::KeywordShare)?.is_none() {
                if self.kw(K::KeywordNo)?.is_some() {
                    self.expect(K::KeywordKey)?;
                    self.expect(K::KeywordUpdate)?;
                } else {
                    self.expect(K::KeywordKey)?;
                    self.expect(K::KeywordShare)?;
                }
            }
            if self.kw(K::KeywordOf)?.is_some() {
                loop {
                    if self.object_reference(Ctx::Sure(&[&[K::KeywordNowait, K::KeywordSkip, K::KeywordFor, K::KeywordLimit, K::KeywordOffset, K::KeywordFetch]]), 0)?.is_none() {
                        return self.refuse();
                    }
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                }
            }
            if self.kw(K::KeywordNowait)?.is_none() && self.kw(K::KeywordSkip)?.is_some() {
                self.expect(K::KeywordLocked)?;
            }
            self.close(m);
            if self.is(K::KeywordLimit)? || self.is(K::KeywordOffset)? || self.is(K::KeywordFetch)? {
                return self.refuse();
            }
        }
        Ok(())
    }

    /// `lock [table] [only] t [*], … [in mode mode] [nowait]`.
    fn lock_table(&mut self) -> R<()> {
        let m = self.open(K::LockTableStatement, 0)?;
        self.expect(K::KeywordLock)?;
        self.kw(K::KeywordTable)?;
        loop {
            if self.is(K::KeywordOnly)? || self.is(K::KeywordTable)? {
                return self.refuse();
            }
            if self.object_reference(Ctx::Sure(&[&[K::KeywordIn, K::KeywordNowait, K::KeywordOnly]]), 0)?.is_none() {
                return self.refuse();
            }
            if self.at_punct(b"*")? {
                return self.refuse();
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        if self.kw(K::KeywordIn)?.is_some() {
            // `_lock_mode`.
            if self.kw(K::KeywordAccess)?.is_some() || self.kw(K::KeywordRow)?.is_some() {
                if self.kw(K::KeywordShare)?.is_none() {
                    self.expect(K::KeywordExclusive)?;
                }
            } else if self.kw(K::KeywordShare)?.is_some() {
                if self.kw(K::KeywordUpdate)?.is_some() || self.kw(K::KeywordRow)?.is_some() {
                    self.expect(K::KeywordExclusive)?;
                }
            } else {
                self.expect(K::KeywordExclusive)?;
            }
            self.expect(K::KeywordMode)?;
        }
        self.kw(K::KeywordNowait)?;
        self.close(m);
        Ok(())
    }

    fn offset(&mut self) -> R<()> {
        let m = self.open(K::Offset, 0)?;
        self.expect(K::KeywordOffset)?;
        self.expr(0, 0)?;
        if self.kw(K::KeywordRow)?.is_none() {
            self.kw(K::KeywordRows)?;
        }
        self.close(m);
        Ok(())
    }

    /// `relation`: a table (with its alias), a subquery, or a function.
    fn relation(&mut self) -> R<()> {
        let m = self.mark()?;
        if self.at_punct(b"(")? {
            let save = (self.at, self.last_end, self.look);
            let t = self.peek()?;
            self.take(Tok { e: t.s + 1, ..t });
            let values = self.is(K::KeywordValues)?;
            (self.at, self.last_end, self.look) = save;
            if values {
                // `(values …)`: the relation's own parentheses.
                self.expect_punct(b"(", K::TLParen)?;
                self.values()?;
                self.expect_punct(b")", K::TRParen)?;
            } else {
                let id = self.paren()?;
                if self.kind_at(id) != K::Subquery {
                    return self.refuse();
                }
            }
            self.relation_alias()?;
        } else {
            if self.is(K::KeywordLateral)? {
                // `lateral (subquery) [alias]`, `lateral f(…) [alias]`; `lateral` may be a table's
                // name where neither follows.
                if !self.next_is_paren()? && !self.next_is_call()? {
                    return self.refuse();
                }
                self.expect(K::KeywordLateral)?;
                self.lateral_item(false)?;
                self.node(K::Relation, m);
                return Ok(());
            }
            if self.is(K::KeywordOnly)? || self.is(K::KeywordRows)? {
                return self.refuse();
            }
            // A function in `from` (`_func_table`: an invocation), or a table.
            if self.is_call()? {
                self.func_table()?;
                self.node(K::Relation, m);
                return Ok(());
            }
            if self.object_reference(Ctx::Sure(&[&[K::KeywordOnly, K::KeywordLateral, K::KeywordRows]]), 0)?.is_none() {
                return self.refuse();
            }
            if self.at_punct(b"*")? || self.is(K::KeywordTablesample)? {
                return self.refuse();
            }
            self.relation_alias()?;
        }
        self.node(K::Relation, m);
        Ok(())
    }

    /// Whether the next tokens are a function's name and `(`: `f(`, `s.f(`.
    fn is_call(&mut self) -> R<bool> {
        let save = (self.at, self.last_end, self.look);
        let first = self.peek()?;
        if first.t != T::Word && first.t != T::Quoted {
            return Ok(false);
        }
        self.take(first);
        let mut call = self.at_punct(b"(")?;
        while !call && self.at_punct(b".")? {
            let d = self.peek()?;
            self.take(Tok { e: d.s + 1, ..d });
            let n = self.peek()?;
            if n.t != T::Word && n.t != T::Quoted {
                break;
            }
            self.take(n);
            call = self.at_punct(b"(")?;
        }
        (self.at, self.last_end, self.look) = save;
        Ok(call)
    }

    /// Whether the token after the next starts a call (`lateral f(…)`).
    fn next_is_call(&mut self) -> R<bool> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let call = self.is_call()?;
        (self.at, self.last_end, self.look) = save;
        Ok(call)
    }

    /// `_func_table` and its `_func_alias`: an invocation, then an alias and its columns.
    fn func_table(&mut self) -> R<()> {
        let e = self.expr(prec::TYPECAST + 1, 0)?;
        if self.kind_at(e) != K::Invocation {
            return self.refuse();
        }
        if self.is(K::KeywordWith)? {
            return self.refuse();
        }
        let aliased = if self.kw(K::KeywordAs)?.is_some() {
            if self.at_punct(b"(")? {
                return self.refuse();
            }
            self.expect_ident(NONE, f::ALIAS)?;
            true
        } else {
            self.ident(Ctx::Unsure(&[AFTER_RELATION]), f::ALIAS)?.is_some()
        };
        if aliased && self.at_punct(b"(")? {
            self.column_list()?;
        }
        Ok(())
    }

    /// `_lateral_item`: a function table, or a subquery with its alias. In a `lateral_join`
    /// (`on_next`), a bare alias is followed by `on`, so any other keyword is a name.
    fn lateral_item(&mut self, on_next: bool) -> R<()> {
        if self.at_punct(b"(")? {
            let id = self.paren()?;
            if self.kind_at(id) != K::Subquery {
                return self.refuse();
            }
            if on_next && !self.is(K::KeywordAs)? && !self.is(K::KeywordOn)? {
                self.ident(Ctx::Sure(&[&[K::KeywordOn]]), f::ALIAS)?;
                if self.at_punct(b"(")? {
                    self.column_list()?;
                }
                return Ok(());
            }
            self.relation_alias()
        } else if self.is_call()? {
            self.func_table()
        } else {
            self.refuse()
        }
    }

    /// `_relation_alias`: an alias and its column list.
    fn relation_alias(&mut self) -> R<()> {
        let aliased = if self.kw(K::KeywordAs)?.is_some() {
            let t = self.peek()?;
            if t.t == T::Str && self.byte(t.s) == b'\'' {
                return self.refuse();
            }
            self.expect_ident(NONE, f::ALIAS)?;
            true
        } else {
            self.ident(Ctx::Unsure(&[AFTER_RELATION]), f::ALIAS)?.is_some()
        };
        if aliased && self.at_punct(b"(")? {
            self.column_list()?;
        }
        Ok(())
    }

    /// `_column_list` as a `list`: `(a, b)`, each a `column`.
    fn column_list(&mut self) -> R<u32> {
        let m = self.open(K::List, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        loop {
            let c = self.open(K::Column, 0)?;
            let t = self.peek()?;
            if t.t == T::Str {
                return self.refuse();
            }
            self.expect_column(NONE, 0)?;
            self.close(c);
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        Ok(self.close(m))
    }

    /// A join, where one is next: `[natural] [left|right|full [outer]|inner] join relation [on …|using (…)]`.
    fn join(&mut self) -> R<bool> {
        let ws = self.words()?;
        let joins = [K::KeywordNatural, K::KeywordLeft, K::KeywordRight, K::KeywordFull, K::KeywordInner, K::KeywordJoin, K::KeywordCross];
        if !ws.iter().any(|&(_, k)| joins.contains(&k)) {
            return Ok(false);
        }
        let m = self.mark()?;
        if self.is(K::KeywordCross)? {
            self.expect(K::KeywordCross)?;
            self.expect(K::KeywordJoin)?;
            if self.is(K::KeywordLateral)? && (self.next_is_paren()? || self.next_is_call()?) {
                self.expect(K::KeywordLateral)?;
                self.lateral_item(false)?;
                self.node(K::LateralCrossJoin, m);
                return Ok(true);
            }
            if self.is(K::KeywordLateral)? {
                return self.refuse();
            }
            self.relation()?;
            self.node(K::CrossJoin, m);
            return Ok(true);
        }
        // `lateral_join` takes `[left [outer] | inner] join lateral`; a natural, right or full join
        // before `lateral` is refused.
        let mut lateral_ok = self.kw(K::KeywordNatural)?.is_none();
        if self.kw(K::KeywordLeft)?.is_some() {
            self.kw(K::KeywordOuter)?;
        } else if self.kw(K::KeywordRight)?.is_some() || self.kw(K::KeywordFull)?.is_some() {
            self.kw(K::KeywordOuter)?;
            lateral_ok = false;
        } else {
            self.kw(K::KeywordInner)?;
        }
        self.expect(K::KeywordJoin)?;
        if self.is(K::KeywordLateral)? && lateral_ok && (self.next_is_paren()? || self.next_is_call()?) {
            self.expect(K::KeywordLateral)?;
            self.lateral_item(true)?;
            self.expect(K::KeywordOn)?;
            self.expr(0, 0)?;
            self.node(K::LateralJoin, m);
            return Ok(true);
        }
        if self.is(K::KeywordLateral)? {
            return self.refuse();
        }
        self.relation()?;
        if self.kw(K::KeywordOn)?.is_some() {
            self.expr(0, f::PREDICATE)?;
        } else if self.kw(K::KeywordUsing)?.is_some() {
            self.column_list()?;
            if self.is(K::KeywordAs)? {
                return self.refuse();
            }
        } else {
            // A join with no condition: a join after it would be the grammar's nested `join?`,
            // which tree-sitter's GLR decides.
            let ws = self.words()?;
            if ws.iter().any(|&(_, k)| joins.contains(&k)) {
                return self.refuse();
            }
        }
        self.node(K::Join, m);
        Ok(true)
    }

    // ---- Writes.

    /// `_dml_write`: `insert`, `update`, `delete`.
    fn dml_write(&mut self) -> R<()> {
        if self.is(K::KeywordInsert)? {
            self.insert()?;
        } else if self.is(K::KeywordUpdate)? {
            self.update()?;
        } else {
            self.delete()?;
        }
        if self.is(K::KeywordReturning)? {
            let m = self.open(K::Returning, 0)?;
            self.expect(K::KeywordReturning)?;
            self.select_expression()?;
            self.close(m);
        }
        Ok(())
    }

    /// Whether `all` is followed by `tables`, `sequences`, `functions`, `procedures` or `routines`.
    fn next_is_all_target(&mut self) -> R<bool> {
        Ok(self.next_is(K::KeywordTables)? || self.next_is(K::KeywordSequences)? || self.next_is(K::KeywordFunctions)? || self.next_is(K::KeywordProcedures)? || self.next_is(K::KeywordRoutines)?)
    }

    /// `insert into t [(columns)] values … | query`.
    fn insert(&mut self) -> R<()> {
        let m = self.mark()?;
        self.expect(K::KeywordInsert)?;
        self.expect(K::KeywordInto)?;
        self.object_reference(NONE, 0)?.map_or_else(|| self.refuse(), |_| Ok(()))?;
        if self.is(K::KeywordAs)? || self.is(K::KeywordPartition)? || self.is(K::KeywordSet)? {
            return self.refuse();
        }
        if self.kw(K::KeywordDefault)?.is_some() {
            // `default values`.
            self.expect(K::KeywordValues)?;
            if self.is(K::KeywordOn)? {
                return self.refuse();
            }
            self.node(K::Insert, m);
            return Ok(());
        }
        if self.at_punct(b"(")? {
            // A column list, or a query in parentheses.
            let save = (self.at, self.last_end, self.look);
            let t = self.peek()?;
            self.take(Tok { e: t.s + 1, ..t });
            let query = self.is(K::KeywordSelect)? || self.is(K::KeywordWith)? || self.is(K::KeywordValues)?;
            (self.at, self.last_end, self.look) = save;
            if query {
                return self.refuse();
            }
            self.column_list()?;
        }
        if self.is(K::KeywordOverriding)? {
            return self.refuse();
        }
        if self.is(K::KeywordValues)? {
            self.expect(K::KeywordValues)?;
            loop {
                if !self.at_punct(b"(")? {
                    return self.refuse();
                }
                let id = self.paren()?;
                match self.kind_at(id) {
                    K::List => {}
                    K::ParenthesizedExpression => self.retype(id, K::List),
                    _ => return self.refuse(),
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        } else if self.is(K::KeywordSelect)? || self.is(K::KeywordWith)? {
            self.dml_read()?;
        } else {
            return self.refuse();
        }
        if self.is(K::KeywordOn)? {
            self.on_conflict()?;
        }
        self.node(K::Insert, m);
        Ok(())
    }

    /// `update t set a = …, … [from …] [where …]`.
    fn update(&mut self) -> R<()> {
        let m = self.open(K::Update, 0)?;
        self.expect(K::KeywordUpdate)?;
        if self.is(K::KeywordOnly)? {
            return self.refuse();
        }
        self.relation()?;
        if self.at_punct(b",")? {
            return self.refuse();
        }
        self.set_values()?;
        if self.is(K::KeywordFrom)? {
            self.from()?;
        } else if self.is(K::KeywordWhere)? {
            self.where_()?;
        }
        self.close(m);
        Ok(())
    }

    /// `_set_values`: `set a = x, …`.
    /// `_on_conflict`'s tokens in the insert: `on conflict [(targets) [where p] | on constraint c]
    /// do nothing | do update set … [where p]`. A target's operator class is refused.
    fn on_conflict(&mut self) -> R<()> {
        self.expect(K::KeywordOn)?;
        self.expect(K::KeywordConflict)?;
        if self.punct(b"(", K::TLParen)?.is_some() {
            loop {
                self.expr(0, 0)?;
                if matches!(self.peek()?.t, T::Word | T::Quoted) {
                    return self.refuse();
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.expect_punct(b")", K::TRParen)?;
            if self.is(K::KeywordWhere)? {
                self.where_()?;
            }
        } else if self.kw(K::KeywordOn)?.is_some() {
            self.expect(K::KeywordConstraint)?;
            self.expect_ident(NONE, 0)?;
        }
        self.expect(K::KeywordDo)?;
        if self.kw(K::KeywordNothing)?.is_none() {
            self.expect(K::KeywordUpdate)?;
            self.set_values()?;
            if self.is(K::KeywordWhere)? {
                self.where_()?;
            }
        }
        Ok(())
    }

    /// `_set_target`: a field (`a`, `t.a`, `s.t.a`). A subscript is refused.
    fn set_target(&mut self) -> R<u32> {
        let n = self.mark()?;
        let Some(d) = self.dotted(NONE, 4)? else { return self.refuse() };
        if self.at_punct(b".")? {
            return self.refuse();
        }
        match d.n {
            1 => {
                self.leaf(K::Identifier, f::NAME, d.parts[0].0, d.parts[0].1);
            }
            2 | 3 => {
                self.write_reference(&d, d.n - 1, 0);
                let dot = d.dots[d.n - 1];
                self.token(K::TDot, 0, dot, dot + 1);
                self.leaf(K::Identifier, f::NAME, d.parts[d.n - 1].0, d.parts[d.n - 1].1);
            }
            _ => return self.refuse(),
        }
        let id = self.node(K::Field, n);
        if self.at_punct(b"[")? {
            return self.refuse();
        }
        Ok(id)
    }

    fn set_values(&mut self) -> R<()> {
        self.expect(K::KeywordSet)?;
        loop {
            let m = self.open(K::Assignment, 0)?;
            if self.at_punct(b"(")? {
                // `(a, b) = e`: `_set_target_list`, aliased `list`.
                let l = self.open(K::List, 0)?;
                self.expect_punct(b"(", K::TLParen)?;
                loop {
                    self.set_target()?;
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                }
                self.expect_punct(b")", K::TRParen)?;
                let id = self.close(l);
                self.set_field(id, f::LEFT);
            } else {
                let id = self.set_target()?;
                self.set_field(id, f::LEFT);
            }
            self.expect_punct(b"=", K::TEq)?;
            self.expr(0, f::RIGHT)?;
            self.close(m);
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        Ok(())
    }

    /// `delete from t [where …]`: `delete`, then `_delete_from` as a `from`.
    fn delete(&mut self) -> R<()> {
        let m = self.mark()?;
        self.expect(K::KeywordDelete)?;
        self.node(K::Delete, m);
        let m = self.open(K::From, 0)?;
        self.expect(K::KeywordFrom)?;
        if self.is(K::KeywordOnly)? {
            return self.refuse();
        }
        self.object_reference(NONE, 0)?.map_or_else(|| self.refuse(), |_| Ok(()))?;
        if self.at_punct(b"*")? {
            return self.refuse();
        }
        self.alias_unsure()?;
        if self.kw(K::KeywordUsing)?.is_some() {
            // `using r, …` and its joins.
            loop {
                self.relation()?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            while self.join()? {}
        }
        if self.is(K::KeywordWhere)? {
            self.where_()?;
        }
        if self.is(K::KeywordOrder)? || self.is(K::KeywordLimit)? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// An `_alias` where what may follow is a clause.
    fn alias_unsure(&mut self) -> R<()> {
        if self.kw(K::KeywordAs)?.is_some() {
            self.expect_ident(NONE, f::ALIAS)?;
        } else {
            self.ident(Ctx::Unsure(&[AFTER_TERM]), f::ALIAS)?;
        }
        Ok(())
    }

    // ---- Definitions.

    fn create(&mut self) -> R<()> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let next = self.words()?;
        let mut kinds: Vec<K> = next.iter().map(|&(_, k)| k).collect();
        if kinds.contains(&K::KeywordOr) || kinds.contains(&K::KeywordTemp) || kinds.contains(&K::KeywordTemporary) || kinds.contains(&K::KeywordUnlogged) {
            // `create or replace view`, `create temporary table`: the word after decides.
            let t = self.peek()?;
            self.take(t);
            if kinds.contains(&K::KeywordOr) {
                let t = self.peek()?;
                self.take(t);
            }
            kinds = self.words()?.iter().map(|&(_, k)| k).collect();
        }
        (self.at, self.last_end, self.look) = save;
        if kinds.contains(&K::KeywordTable) {
            self.create_table()
        } else if kinds.contains(&K::KeywordIndex) || kinds.contains(&K::KeywordUnique) {
            self.create_index()
        } else if kinds.contains(&K::KeywordMaterialized) {
            self.create_materialized_view()
        } else if kinds.contains(&K::KeywordView) {
            self.create_view()
        } else if kinds.contains(&K::KeywordFunction) {
            self.create_function()
        } else if kinds.contains(&K::KeywordExtension) {
            self.create_extension()
        } else if kinds.contains(&K::KeywordSequence) {
            self.create_sequence()
        } else if kinds.contains(&K::KeywordTrigger) {
            self.create_trigger()
        } else if kinds.contains(&K::KeywordSchema) {
            self.create_schema()
        } else if kinds.contains(&K::KeywordDomain) {
            self.create_domain()
        } else if kinds.contains(&K::KeywordType) {
            self.create_type()
        } else if kinds.contains(&K::KeywordRole) || kinds.contains(&K::KeywordUser) || kinds.contains(&K::KeywordGroup) {
            self.create_role()
        } else {
            self.refuse()
        }
    }

    /// `create [temporary | unlogged] table [if not exists] t (columns and constraints) | as query`.
    fn create_table(&mut self) -> R<()> {
        let m = self.open(K::CreateTable, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordTemp)?.is_none() && self.kw(K::KeywordTemporary)?.is_none() {
            self.kw(K::KeywordUnlogged)?;
        }
        self.expect(K::KeywordTable)?;
        self.if_not_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.at_punct(b"(")? {
            self.table_elements()?;
            if self.kw(K::KeywordInherits)?.is_some() {
                self.expect_punct(b"(", K::TLParen)?;
                loop {
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                }
                self.expect_punct(b")", K::TRParen)?;
            }
            if self.is(K::KeywordPartition)? && self.next_is(K::KeywordBy)? {
                self.table_partition()?;
            }
            if self.is(K::KeywordWith)? {
                self.storage_parameters()?;
            }
            if self.is(K::KeywordAs)? {
                return self.refuse();
            }
        } else if self.is(K::KeywordAs)? {
            self.expect(K::KeywordAs)?;
            let q = self.open(K::CreateQuery, 0)?;
            if !self.is(K::KeywordSelect)? && !self.is(K::KeywordWith)? && !self.is(K::KeywordValues)? {
                return self.refuse();
            }
            self.dml_read()?;
            self.close(q);
            if self.is(K::KeywordWith)? {
                return self.refuse();
            }
        } else {
            return self.refuse();
        }
        let ws = self.words()?;
        if !ws.is_empty() {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `table_partition`: `partition by range | hash | list (key, …)`, a key a name, an invocation or
    /// `(e)`, with an operator class. `collate` is refused.
    fn table_partition(&mut self) -> R<()> {
        let m = self.mark()?;
        self.expect(K::KeywordPartition)?;
        self.expect(K::KeywordBy)?;
        if self.kw(K::KeywordRange)?.is_none() && self.kw(K::KeywordHash)?.is_none() {
            self.expect(K::KeywordList)?;
        }
        self.expect_punct(b"(", K::TLParen)?;
        loop {
            if self.at_punct(b"(")? {
                self.expect_punct(b"(", K::TLParen)?;
                self.expr(0, 0)?;
                self.expect_punct(b")", K::TRParen)?;
            } else if self.is_call()? {
                let m = self.mark()?;
                self.atom(false)?;
                if self.kind_at(self.mark_child(m)) != K::Invocation {
                    return self.refuse();
                }
            } else {
                self.expect_ident(NONE, 0)?;
            }
            if self.is(K::KeywordCollate)? {
                return self.refuse();
            }
            let t = self.peek()?;
            if t.t == T::Word || t.t == T::Quoted {
                self.expect_ident(NONE, f::OPCLASS)?;
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.node(K::TablePartition, m);
        Ok(())
    }

    /// `storage_parameters`: `with (name [= value], …)`.
    fn storage_parameters(&mut self) -> R<()> {
        let m = self.open(K::StorageParameters, 0)?;
        self.expect(K::KeywordWith)?;
        self.storage_parameter_list()?;
        self.close(m);
        Ok(())
    }

    /// `(name [= value], …)`, each a `_storage_parameter`: storage_parameters' list, and
    /// `alter table`'s `set (…)` and `reset (…)`.
    fn storage_parameter_list(&mut self) -> R<()> {
        self.expect_punct(b"(", K::TLParen)?;
        loop {
            self.expect_ident(NONE, 0)?;
            if self.punct(b".", K::TDot)?.is_some() {
                self.expect_ident(NONE, 0)?;
            }
            if self.punct(b"=", K::TEq)?.is_some() {
                let t = self.peek()?;
                match t.t {
                    T::Str | T::EStr | T::Num | T::Dollar => {
                        self.atom(false)?;
                    }
                    T::Word | T::Quoted => {
                        let ws = self.words()?;
                        if let Some(&(_, k)) = ws.iter().find(|&&(_, k)| matches!(k, K::KeywordOn | K::KeywordOff)) {
                            self.expect(k)?;
                        } else if ws.iter().any(|&(_, k)| matches!(k, K::KeywordTrue | K::KeywordFalse | K::KeywordNull)) {
                            self.atom(false)?;
                        } else if ws.iter().any(|&(_, k)| k == K::KeywordArray) {
                            return self.refuse();
                        } else {
                            self.expect_ident(NONE, 0)?;
                        }
                    }
                    _ => return self.refuse(),
                }
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        Ok(())
    }

    fn if_not_exists(&mut self) -> R<()> {
        if self.kw(K::KeywordIf)?.is_some() {
            self.expect(K::KeywordNot)?;
            self.expect(K::KeywordExists)?;
        }
        Ok(())
    }

    fn if_exists(&mut self) -> R<()> {
        if self.kw(K::KeywordIf)?.is_some() {
            self.expect(K::KeywordExists)?;
        }
        Ok(())
    }

    /// `_table_elements` as `column_definitions`: `(column definitions, constraints)`.
    fn table_elements(&mut self) -> R<()> {
        let m = self.open(K::ColumnDefinitions, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        if !self.at_punct(b")")? {
            loop {
                let ws = self.words()?;
                let starts: &[K] = &[K::KeywordConstraint, K::KeywordPrimary, K::KeywordUnique, K::KeywordCheck, K::KeywordForeign, K::KeywordExclude, K::KeywordLike];
                if ws.iter().any(|&(_, k)| k == K::KeywordLike) {
                    // `like t [including | excluding what]…`: `table_like_clause`.
                    let c = self.open(K::TableLikeClause, 0)?;
                    self.expect(K::KeywordLike)?;
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                    while self.kw(K::KeywordIncluding)?.is_some() || self.kw(K::KeywordExcluding)?.is_some() {
                        let ws = self.words()?;
                        let what = [K::KeywordComments, K::KeywordCompression, K::KeywordConstraints, K::KeywordDefaults, K::KeywordIdentity, K::KeywordGenerated, K::KeywordIndexes, K::KeywordStatistics, K::KeywordStorage, K::KeywordAll];
                        let Some(&(_, k)) = ws.iter().find(|&&(_, k)| what.contains(&k)) else { return self.refuse() };
                        self.expect(k)?;
                    }
                    self.close(c);
                } else if ws.iter().any(|&(_, k)| starts.contains(&k)) {
                    self.table_constraint()?;
                } else {
                    self.column_definition()?;
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(m);
        Ok(())
    }

    /// `column_definition`: a name, a type, its constraints.
    fn column_definition(&mut self) -> R<()> {
        let m = self.open(K::ColumnDefinition, 0)?;
        let t = self.peek()?;
        if t.t == T::Str {
            return self.refuse();
        }
        let ws = self.words()?;
        if ws.iter().any(|&(_, k)| matches!(k, K::KeywordKey | K::KeywordIndex)) {
            // `@identifier{keyword_key | keyword_index}`: an identifier.
            self.take(t);
            self.leaf(K::Identifier, f::NAME, t.s, t.e);
        } else {
            self.expect_column(Ctx::Sure(&[&[K::KeywordConstraint, K::KeywordPrimary, K::KeywordUnique, K::KeywordCheck, K::KeywordForeign, K::KeywordExclude, K::KeywordLike, K::KeywordNot]]), f::NAME)?;
        }
        self.type_(f::TYPE)?;
        loop {
            if !self.column_constraint()? {
                break;
            }
        }
        self.close(m);
        Ok(())
    }

    /// One of a column's constraints, where one is next.
    fn column_constraint(&mut self) -> R<bool> {
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return Ok(false) };
        match k {
            K::KeywordNull => {
                self.expect(k)?;
            }
            K::KeywordNot => {
                self.expect(K::KeywordNot)?;
                if self.is(K::KeywordDeferrable)? || self.is(K::KeywordEnforced)? {
                    return self.refuse();
                }
                self.expect(K::KeywordNull)?;
            }
            K::KeywordDefault => {
                self.expect(K::KeywordDefault)?;
                // `_default_expression` offers `keyword_current_timestamp` beside an expression, so
                // the word lexes as the keyword there, and an operator or `(` after it is an error.
                if self.kw(K::KeywordCurrentTimestamp)?.is_none() {
                    self.expr(prec::MINUS - 1, 0)?;
                }
            }
            K::KeywordPrimary => {
                self.expect(K::KeywordPrimary)?;
                self.expect(K::KeywordKey)?;
                if self.is(K::KeywordInclude)? || self.is(K::KeywordWith)? || self.is(K::KeywordUsing)? {
                    return self.refuse();
                }
            }
            K::KeywordUnique => {
                self.expect(K::KeywordUnique)?;
                if self.is(K::KeywordNulls)? || self.is(K::KeywordInclude)? || self.is(K::KeywordWith)? || self.is(K::KeywordUsing)? {
                    return self.refuse();
                }
            }
            K::KeywordCheck => {
                self.expect(K::KeywordCheck)?;
                self.expect_punct(b"(", K::TLParen)?;
                self.expr(0, 0)?;
                self.expect_punct(b")", K::TRParen)?;
                if self.is(K::KeywordNo)? {
                    return self.refuse();
                }
            }
            K::KeywordReferences => self.references()?,
            K::KeywordGenerated | K::KeywordAs => {
                // `generated always | by default as identity`; `[generated always] as e stored |
                // virtual`.
                let generated = self.kw(K::KeywordGenerated)?.is_some();
                let always = generated && self.kw(K::KeywordAlways)?.is_some();
                if generated && !always {
                    self.expect(K::KeywordBy)?;
                    self.expect(K::KeywordDefault)?;
                }
                self.expect(K::KeywordAs)?;
                if generated && self.is(K::KeywordIdentity)? {
                    self.expect(K::KeywordIdentity)?;
                    if self.at_punct(b"(")? {
                        return self.refuse();
                    }
                } else if !always && generated {
                    return self.refuse();
                } else {
                    self.expr(0, 0)?;
                }
            }
            K::KeywordStored | K::KeywordVirtual => {
                self.expect(k)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// `_references`: `references t [(columns)] [on delete|update action]…`.
    fn references(&mut self) -> R<()> {
        self.expect(K::KeywordReferences)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        if self.punct(b"(", K::TLParen)?.is_some() {
            loop {
                self.expect_ident(NONE, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.expect_punct(b")", K::TRParen)?;
        }
        if self.is(K::KeywordMatch)? {
            return self.refuse();
        }
        while self.kw(K::KeywordOn)?.is_some() {
            if self.kw(K::KeywordDelete)?.is_none() {
                self.expect(K::KeywordUpdate)?;
            }
            if self.kw(K::KeywordNo)?.is_some() {
                self.expect(K::KeywordAction)?;
            } else if self.kw(K::KeywordRestrict)?.is_none() && self.kw(K::KeywordCascade)?.is_none() {
                self.expect(K::KeywordSet)?;
                if self.kw(K::KeywordNull)?.is_none() {
                    self.expect(K::KeywordDefault)?;
                }
                if self.at_punct(b"(")? {
                    return self.refuse();
                }
            }
        }
        Ok(())
    }

    /// A table's `constraint`: `[constraint name] primary key (…) | unique (…) | foreign key (…) references … | check (…)`.
    fn table_constraint(&mut self) -> R<()> {
        let m = self.open(K::Constraint, 0)?;
        if self.kw(K::KeywordConstraint)?.is_some() {
            self.expect_ident(NONE, f::NAME)?;
        }
        self.constraint_body()?;
        self.constraint_attributes()?;
        self.close(m);
        Ok(())
    }

    /// `_constraint_attribute`s: `[not] deferrable`, `initially deferred | immediate`, `[not]
    /// enforced`, `not valid`, `no inherit`, as keywords of the node they follow.
    fn constraint_attributes(&mut self) -> R<()> {
        loop {
            if self.kw(K::KeywordDeferrable)?.is_some() || self.kw(K::KeywordEnforced)?.is_some() {
                continue;
            }
            if self.kw(K::KeywordInitially)?.is_some() {
                if self.kw(K::KeywordDeferred)?.is_none() {
                    self.expect(K::KeywordImmediate)?;
                }
                continue;
            }
            if self.is(K::KeywordNo)? && self.next_is(K::KeywordInherit)? {
                self.expect(K::KeywordNo)?;
                self.expect(K::KeywordInherit)?;
                continue;
            }
            if self.is(K::KeywordNot)? && (self.next_is(K::KeywordDeferrable)? || self.next_is(K::KeywordEnforced)? || self.next_is(K::KeywordValid)?) {
                self.expect(K::KeywordNot)?;
                if self.kw(K::KeywordDeferrable)?.is_none() && self.kw(K::KeywordEnforced)?.is_none() {
                    self.expect(K::KeywordValid)?;
                }
                continue;
            }
            return Ok(());
        }
    }

    /// `_constraint_body`: a primary key, unique, foreign key or check constraint, with none of
    /// `_constraint_attribute`'s words after it.
    fn constraint_body(&mut self) -> R<()> {
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return self.refuse() };
        match k {
            K::KeywordPrimary => {
                self.expect(K::KeywordPrimary)?;
                self.expect(K::KeywordKey)?;
                self.ordered_columns()?;
            }
            K::KeywordUnique => {
                self.expect(K::KeywordUnique)?;
                if !self.at_punct(b"(")? {
                    return self.refuse();
                }
                self.ordered_columns()?;
            }
            K::KeywordForeign => {
                self.expect(K::KeywordForeign)?;
                self.expect(K::KeywordKey)?;
                if !self.at_punct(b"(")? {
                    return self.refuse();
                }
                self.ordered_columns()?;
                if self.is(K::KeywordReferences)? {
                    self.references()?;
                }
            }
            K::KeywordCheck => {
                self.expect(K::KeywordCheck)?;
                self.expect_punct(b"(", K::TLParen)?;
                self.expr(0, 0)?;
                self.expect_punct(b")", K::TRParen)?;
            }
            _ => return self.refuse(),
        }
        if self.is(K::KeywordInclude)? || self.is(K::KeywordWith)? || self.is(K::KeywordUsing)? {
            return self.refuse();
        }
        Ok(())
    }

    /// `ordered_columns`: `(a, b)`, each an `ordered_column` aliased `column`.
    fn ordered_columns(&mut self) -> R<()> {
        let m = self.open(K::OrderedColumns, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        loop {
            let c = self.open(K::Column, 0)?;
            self.expect_column(NONE, f::NAME)?;
            if self.is(K::KeywordAsc)? || self.is(K::KeywordDesc)? || self.at_punct(b"(")? {
                return self.refuse();
            }
            self.close(c);
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(m);
        Ok(())
    }

    /// `create [unique] index [concurrently] [[if not exists] name] on t [using m] (fields)`.
    fn create_index(&mut self) -> R<()> {
        let m = self.mark()?;
        self.expect(K::KeywordCreate)?;
        self.kw(K::KeywordUnique)?;
        self.expect(K::KeywordIndex)?;
        self.kw(K::KeywordConcurrently)?;
        if !self.is(K::KeywordOn)? {
            self.if_not_exists()?;
            let t = self.peek()?;
            if t.t == T::Str {
                return self.refuse();
            }
            self.expect_column(Ctx::Sure(&[&[K::KeywordOn, K::KeywordIf]]), f::COLUMN)?;
        }
        self.expect(K::KeywordOn)?;
        if self.is(K::KeywordOnly)? {
            return self.refuse();
        }
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        if self.kw(K::KeywordUsing)?.is_some() {
            let ws = self.words()?;
            let methods = [K::KeywordBtree, K::KeywordHash, K::KeywordGist, K::KeywordSpgist, K::KeywordGin, K::KeywordBrin];
            if let Some(&(_, k)) = ws.iter().find(|&&(_, k)| methods.contains(&k)) {
                self.expect(k)?;
            } else {
                self.expect_ident(NONE, f::ACCESS_METHOD)?;
            }
        }
        // `index_fields`.
        let n = self.open(K::IndexFields, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        loop {
            let fm = self.open(K::Field, 0)?;
            if self.at_punct(b"(")? {
                return self.refuse();
            }
            let t = self.peek()?;
            if t.t == T::Str {
                return self.refuse();
            }
            // A column, or an invocation (`function:`).
            let save = (self.at, self.last_end, self.look);
            self.take(t);
            let call = self.at_punct(b"(")? || self.at_punct(b".")?;
            (self.at, self.last_end, self.look) = save;
            if call {
                // `function:invocation` (`lower(email)`).
                let m = self.mark()?;
                self.atom(false)?;
                let id = self.mark_child(m);
                if self.kind_at(id) != K::Invocation {
                    return self.refuse();
                }
                self.set_field(id, f::FUNCTION);
            } else {
                self.expect_column(NONE, f::COLUMN)?;
            }
            if self.is(K::KeywordCollate)? {
                return self.refuse();
            }
            // An operator class (`opclass:`, `jsonb_path_ops`): a name, where no keyword the field
            // takes after it is next.
            let t = self.peek()?;
            if (t.t == T::Word || t.t == T::Quoted) && !(self.is(K::KeywordAsc)? || self.is(K::KeywordDesc)? || self.is(K::KeywordNulls)?) {
                self.expect_ident(Ctx::Sure(&[&[K::KeywordAsc, K::KeywordDesc, K::KeywordNulls]]), f::OPCLASS)?;
                if self.at_punct(b"(")? {
                    return self.refuse();
                }
            }
            if self.is(K::KeywordAsc)? || self.is(K::KeywordDesc)? {
                self.direction()?;
            }
            if self.kw(K::KeywordNulls)?.is_some() && self.kw(K::KeywordFirst)?.is_none() {
                self.expect(K::KeywordLast)?;
            }
            self.close(fm);
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(n);
        if self.is(K::KeywordInclude)? || self.is(K::KeywordNulls)? || self.is(K::KeywordWith)? || self.is(K::KeywordTablespace)? {
            return self.refuse();
        }
        if self.is(K::KeywordWhere)? {
            self.where_()?;
        }
        self.node(K::CreateIndex, m);
        Ok(())
    }

    /// `create domain d [as] type`, then `domain_constraint`s (`[constraint c] not null | null |
    /// check (e) [no inherit] | default e`) and `collate c`.
    fn create_domain(&mut self) -> R<()> {
        let m = self.open(K::CreateDomain, 0)?;
        self.expect(K::KeywordCreate)?;
        self.expect(K::KeywordDomain)?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordAs]]), 0)?.is_none() {
            return self.refuse();
        }
        self.kw(K::KeywordAs)?;
        self.type_(0)?;
        loop {
            if self.kw(K::KeywordCollate)?.is_some() {
                if self.object_reference(NONE, 0)?.is_none() {
                    return self.refuse();
                }
                continue;
            }
            let c = self.mark()?;
            if self.kw(K::KeywordConstraint)?.is_some() {
                self.expect_ident(NONE, 0)?;
            }
            if self.is(K::KeywordNot)? {
                self.expect(K::KeywordNot)?;
                self.expect(K::KeywordNull)?;
            } else if self.kw(K::KeywordNull)?.is_some() {
            } else if self.kw(K::KeywordCheck)?.is_some() {
                self.expect_punct(b"(", K::TLParen)?;
                self.expr(0, 0)?;
                self.expect_punct(b")", K::TRParen)?;
                if self.kw(K::KeywordNo)?.is_some() {
                    self.expect(K::KeywordInherit)?;
                }
            } else if self.kw(K::KeywordDefault)?.is_some() {
                self.expr(0, 0)?;
            } else if self.read_since(c) {
                return self.refuse();
            } else {
                break;
            }
            self.node(K::DomainConstraint, c);
        }
        self.close(m);
        Ok(())
    }

    /// `create [or replace] function f(arguments) [returns type] options and body`.
    fn create_function(&mut self) -> R<()> {
        let m = self.open(K::CreateFunction, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordOr)?.is_some() {
            self.expect(K::KeywordReplace)?;
        }
        self.expect(K::KeywordFunction)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        self.function_arguments()?;
        if self.is(K::KeywordReturns)? {
            // `returns null on null input` is an option, not a return type.
            let save = (self.at, self.last_end, self.look);
            let t = self.peek()?;
            self.take(t);
            let strictness = self.is(K::KeywordNull)?;
            (self.at, self.last_end, self.look) = save;
            if !strictness {
                self.expect(K::KeywordReturns)?;
                if self.kw(K::KeywordSetof)?.is_some() {
                    self.type_(0)?;
                } else if self.kw(K::KeywordTable)?.is_some() {
                    self.table_elements()?;
                } else if self.kw(K::KeywordTrigger)?.is_none() {
                    self.type_(0)?;
                }
            }
        }
        let mut body = false;
        loop {
            if self.function_option()? {
                continue;
            }
            if !body && self.is(K::KeywordAs)? {
                let b = self.mark()?;
                self.expect(K::KeywordAs)?;
                self.function_string()?;
                if self.punct(b",", K::TComma)?.is_some() {
                    self.function_string()?;
                }
                self.node(K::FunctionBody, b);
                body = true;
                continue;
            }
            if !body && (self.is(K::KeywordReturn)? || self.is(K::KeywordBegin)?) {
                return self.refuse();
            }
            break;
        }
        if !body {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// A function body's string: `@literal{_literal_string}`.
    fn function_string(&mut self) -> R<()> {
        let t = self.peek()?;
        match t.t {
            T::Str => self.string_literal(0),
            T::EStr | T::Dollar => {
                self.atom(false)?;
                Ok(())
            }
            _ => self.refuse(),
        }
    }

    /// `function_arguments`: `(argument, …)`, each `[mode] [name] type [default x]`.
    fn function_arguments(&mut self) -> R<()> {
        let m = self.open(K::FunctionArguments, 0)?;
        self.expect_punct(b"(", K::TLParen)?;
        if !self.at_punct(b")")? {
            loop {
                let a = self.mark()?;
                // `_argmode`.
                if self.kw(K::KeywordIn)?.is_some() {
                    self.kw(K::KeywordOut)?;
                } else if self.kw(K::KeywordOut)?.is_none() && self.kw(K::KeywordInout)?.is_none() {
                    self.kw(K::KeywordVariadic)?;
                }
                // `_param_name`: a word a type follows (a keyword among the grammar's names read as
                // an identifier).
                let t = self.peek()?;
                if t.t == T::Word || t.t == T::Quoted {
                    let ws = self.words()?;
                    let type_kw = ws.iter().any(|&(_, k)| kinds::FIRST_TYPE.contains(&k));
                    let named_kw = ws.iter().any(|&(_, k)| PARAM_NAMES.contains(&k));
                    if !type_kw || named_kw {
                        let save = (self.at, self.last_end, self.look);
                        self.take(t);
                        let n = self.peek()?;
                        let follows = (n.t == T::Word && !self.is(K::KeywordDefault)?) || n.t == T::Quoted;
                        let mode = self.is(K::KeywordIn)? || self.is(K::KeywordOut)? || self.is(K::KeywordInout)? || self.is(K::KeywordVariadic)?;
                        (self.at, self.last_end, self.look) = save;
                        if mode {
                            return self.refuse();
                        }
                        if follows {
                            self.take(t);
                            self.leaf(K::Identifier, 0, t.s, t.e);
                        }
                    }
                }
                self.type_(0)?;
                if self.kw(K::KeywordDefault)?.is_some() || self.punct(b"=", K::TEq)?.is_some() {
                    self.expr(0, 0)?;
                }
                self.node(K::FunctionArgument, a);
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(m);
        Ok(())
    }

    /// One of a function's options, where one is next: its language, volatility, safety,
    /// strictness, cost, rows, security.
    fn function_option(&mut self) -> R<bool> {
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return Ok(false) };
        let m = self.mark()?;
        let node = match k {
            K::KeywordLanguage => {
                self.expect(k)?;
                let t = self.peek()?;
                if t.t == T::Str {
                    self.take(t);
                    self.leaf(K::Literal, 0, t.s, t.e);
                } else {
                    self.expect_ident(NONE, 0)?;
                }
                K::FunctionLanguage
            }
            K::KeywordImmutable | K::KeywordStable | K::KeywordVolatile => {
                self.expect(k)?;
                K::FunctionVolatility
            }
            K::KeywordParallel => {
                self.expect(k)?;
                if self.kw(K::KeywordSafe)?.is_none() && self.kw(K::KeywordUnsafe)?.is_none() {
                    self.expect(K::KeywordRestricted)?;
                }
                K::FunctionSafety
            }
            K::KeywordStrict => {
                self.expect(k)?;
                K::FunctionStrictness
            }
            K::KeywordCalled | K::KeywordReturns => {
                if k == K::KeywordCalled {
                    self.expect(k)?;
                } else {
                    self.expect(K::KeywordReturns)?;
                    self.expect(K::KeywordNull)?;
                }
                self.expect(K::KeywordOn)?;
                self.expect(K::KeywordNull)?;
                self.expect(K::KeywordInput)?;
                K::FunctionStrictness
            }
            K::KeywordLeakproof | K::KeywordNot => {
                self.kw(K::KeywordNot)?;
                self.expect(K::KeywordLeakproof)?;
                K::FunctionLeakproof
            }
            K::KeywordSecurity | K::KeywordExternal => {
                self.kw(K::KeywordExternal)?;
                self.expect(K::KeywordSecurity)?;
                if self.kw(K::KeywordInvoker)?.is_none() {
                    self.expect(K::KeywordDefiner)?;
                }
                K::FunctionSecurity
            }
            K::KeywordCost | K::KeywordRows => {
                self.expect(k)?;
                let t = self.peek()?;
                if t.t != T::Num || !self.src[t.s..t.e].iter().all(u8::is_ascii_digit) {
                    return self.refuse();
                }
                self.take(t);
                if k == K::KeywordCost { K::FunctionCost } else { K::FunctionRows }
            }
            K::KeywordWindow | K::KeywordSupport | K::KeywordSet | K::KeywordTransform => return self.refuse(),
            _ => return Ok(false),
        };
        self.node(node, m);
        Ok(true)
    }

    /// `create extension [if not exists] name [with] [schema s | version v | cascade]…`.
    fn create_extension(&mut self) -> R<()> {
        let m = self.open(K::CreateExtension, 0)?;
        self.expect(K::KeywordCreate)?;
        self.expect(K::KeywordExtension)?;
        self.if_not_exists()?;
        self.expect_ident(Ctx::Sure(&[&[K::KeywordIf]]), 0)?;
        self.kw(K::KeywordWith)?;
        loop {
            if self.kw(K::KeywordSchema)?.is_some() {
                self.expect_ident(NONE, 0)?;
            } else if self.kw(K::KeywordVersion)?.is_some() {
                let t = self.peek()?;
                if t.t == T::Str {
                    self.take(t);
                    self.leaf(K::Literal, 0, t.s, t.e);
                } else {
                    self.expect_ident(NONE, 0)?;
                }
            } else if self.kw(K::KeywordCascade)?.is_none() {
                break;
            }
        }
        self.close(m);
        Ok(())
    }

    /// `create schema [if not exists] name [authorization role]`.
    fn create_schema(&mut self) -> R<()> {
        let m = self.open(K::CreateSchema, 0)?;
        self.expect(K::KeywordCreate)?;
        self.expect(K::KeywordSchema)?;
        if self.kw(K::KeywordAuthorization)?.is_some() {
            self.expect_ident(NONE, 0)?;
        } else {
            self.if_not_exists()?;
            self.expect_ident(Ctx::Sure(&[&[K::KeywordIf, K::KeywordAuthorization]]), 0)?;
            if self.kw(K::KeywordAuthorization)?.is_some() {
                self.expect_ident(NONE, 0)?;
            }
        }
        if self.is(K::KeywordCreate)? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `create [or replace] [temporary] view v [(columns)] as query`.
    fn create_view(&mut self) -> R<()> {
        let m = self.open(K::CreateView, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordOr)?.is_some() {
            self.expect(K::KeywordReplace)?;
        }
        if self.kw(K::KeywordTemp)?.is_none() {
            self.kw(K::KeywordTemporary)?;
        }
        if self.is(K::KeywordRecursive)? {
            return self.refuse();
        }
        self.expect(K::KeywordView)?;
        self.if_not_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.punct(b"(", K::TLParen)?.is_some() {
            loop {
                self.expect_ident(NONE, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.expect_punct(b")", K::TRParen)?;
        }
        if self.is(K::KeywordWith)? {
            return self.refuse();
        }
        self.expect(K::KeywordAs)?;
        let q = self.open(K::CreateQuery, 0)?;
        self.dml_read()?;
        self.close(q);
        if self.is(K::KeywordWith)? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `create [or replace] [unlogged] materialized view [if not exists] v [(columns)] [using m]
    /// [with (…)] [tablespace t] as query [with [no] data]`.
    fn create_materialized_view(&mut self) -> R<()> {
        let m = self.open(K::CreateMaterializedView, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordOr)?.is_some() {
            self.expect(K::KeywordReplace)?;
        }
        self.kw(K::KeywordUnlogged)?;
        self.expect(K::KeywordMaterialized)?;
        self.expect(K::KeywordView)?;
        self.if_not_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.punct(b"(", K::TLParen)?.is_some() {
            loop {
                self.expect_ident(NONE, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
            self.expect_punct(b")", K::TRParen)?;
        }
        if self.kw(K::KeywordUsing)?.is_some() {
            self.expect_ident(NONE, f::ACCESS_METHOD)?;
        }
        if self.is(K::KeywordWith)? {
            self.storage_parameters()?;
        }
        if self.kw(K::KeywordTablespace)?.is_some() {
            self.expect_ident(NONE, f::TABLESPACE)?;
        }
        self.expect(K::KeywordAs)?;
        let q = self.open(K::CreateQuery, 0)?;
        self.dml_read()?;
        self.close(q);
        if self.kw(K::KeywordWith)?.is_some() {
            self.kw(K::KeywordNo)?;
            self.expect(K::KeywordData)?;
        }
        self.close(m);
        Ok(())
    }

    /// `create [or replace] trigger t before | after | instead of event [or event …] on table
    /// [for [each] row | statement] [when (e)] [from t] [deferrable …] execute function | procedure
    /// f(arguments)`. `referencing` and `follows`/`precedes` are refused.
    fn create_trigger(&mut self) -> R<()> {
        let m = self.open(K::CreateTrigger, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordOr)?.is_some() {
            self.expect(K::KeywordReplace)?;
        }
        self.expect(K::KeywordTrigger)?;
        self.if_not_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.kw(K::KeywordBefore)?.is_none() && self.kw(K::KeywordAfter)?.is_none() {
            self.expect(K::KeywordInstead)?;
            self.expect(K::KeywordOf)?;
        }
        loop {
            match self.words()?.first().map(|&(_, k)| k) {
                Some(k @ (K::KeywordInsert | K::KeywordDelete | K::KeywordTruncate)) => {
                    self.expect(k)?;
                }
                Some(K::KeywordUpdate) => {
                    self.expect(K::KeywordUpdate)?;
                    if self.kw(K::KeywordOf)?.is_some() {
                        loop {
                            self.expect_ident(NONE, 0)?;
                            if self.punct(b",", K::TComma)?.is_none() {
                                break;
                            }
                        }
                    }
                }
                _ => return self.refuse(),
            }
            if self.kw(K::KeywordOr)?.is_none() {
                break;
            }
        }
        self.expect(K::KeywordOn)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        loop {
            match self.words()?.first().map(|&(_, k)| k) {
                Some(K::KeywordFor) => {
                    self.expect(K::KeywordFor)?;
                    self.kw(K::KeywordEach)?;
                    if self.kw(K::KeywordRow)?.is_none() {
                        self.expect(K::KeywordStatement)?;
                    }
                    if self.is(K::KeywordFollows)? || self.is(K::KeywordPrecedes)? {
                        return self.refuse();
                    }
                }
                Some(K::KeywordWhen) => {
                    self.expect(K::KeywordWhen)?;
                    self.expect_punct(b"(", K::TLParen)?;
                    self.expr(0, 0)?;
                    self.expect_punct(b")", K::TRParen)?;
                }
                Some(K::KeywordFrom) => {
                    self.expect(K::KeywordFrom)?;
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                }
                Some(K::KeywordNot) => {
                    self.expect(K::KeywordNot)?;
                    self.expect(K::KeywordDeferrable)?;
                }
                Some(K::KeywordDeferrable) => {
                    self.expect(K::KeywordDeferrable)?;
                }
                Some(K::KeywordInitially) => {
                    self.expect(K::KeywordInitially)?;
                    if self.kw(K::KeywordImmediate)?.is_none() {
                        self.expect(K::KeywordDeferred)?;
                    }
                }
                Some(K::KeywordExecute) => break,
                _ => return self.refuse(),
            }
        }
        self.expect(K::KeywordExecute)?;
        if self.kw(K::KeywordFunction)?.is_none() {
            self.expect(K::KeywordProcedure)?;
        }
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        self.expect_punct(b"(", K::TLParen)?;
        if !self.at_punct(b")")? {
            loop {
                let id = self.term()?;
                self.set_field(id, f::PARAMETER);
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        self.expect_punct(b")", K::TRParen)?;
        self.close(m);
        Ok(())
    }

    /// `create [temporary | unlogged] sequence [if not exists] s options`.
    fn create_sequence(&mut self) -> R<()> {
        let m = self.open(K::CreateSequence, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordTemp)?.is_none() && self.kw(K::KeywordTemporary)?.is_none() {
            self.kw(K::KeywordUnlogged)?;
        }
        self.expect(K::KeywordSequence)?;
        self.if_not_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        self.sequence_options()?;
        self.close(m);
        Ok(())
    }

    /// `alter sequence [if exists] s options` (at least one).
    fn alter_sequence(&mut self) -> R<()> {
        let m = self.open(K::AlterSequence, 0)?;
        self.expect(K::KeywordAlter)?;
        self.expect(K::KeywordSequence)?;
        self.if_exists()?;
        if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.sequence_options()? == 0 {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `_sequence_option`s, as many as follow: `increment [by] n`, `[no] minvalue | maxvalue`,
    /// `start [with] n`, `restart [[with] n]`, `cache n`, `[no] cycle`, `owned by none | t.c`.
    /// The others (`as type`, `logged`, `sequence name`) are refused.
    fn sequence_options(&mut self) -> R<usize> {
        let mut n = 0;
        loop {
            let ws = self.words()?;
            let Some(&(_, k)) = ws.first() else { return Ok(n) };
            match k {
                K::KeywordIncrement => {
                    self.expect(k)?;
                    self.kw(K::KeywordBy)?;
                    self.numeric_only(f::INCREMENT)?;
                }
                K::KeywordMinvalue | K::KeywordMaxvalue => {
                    self.expect(k)?;
                    self.numeric_only(0)?;
                }
                K::KeywordNo => {
                    self.expect(k)?;
                    match self.words()?.first().map(|&(_, k)| k) {
                        Some(k @ (K::KeywordMinvalue | K::KeywordMaxvalue | K::KeywordCycle)) => {
                            self.expect(k)?;
                        }
                        _ => return self.refuse(),
                    }
                }
                K::KeywordStart => {
                    self.expect(k)?;
                    self.kw(K::KeywordWith)?;
                    self.numeric_only(f::START)?;
                }
                K::KeywordRestart => {
                    self.expect(k)?;
                    let with = self.kw(K::KeywordWith)?.is_some();
                    let t = self.peek()?;
                    if with || t.t == T::Num || t.t == T::Punct && matches!(self.byte(t.s), b'-' | b'+') {
                        self.numeric_only(f::RESTART)?;
                    }
                }
                K::KeywordCache => {
                    self.expect(k)?;
                    self.numeric_only(f::CACHE)?;
                }
                K::KeywordCycle => {
                    self.expect(k)?;
                }
                K::KeywordOwned => {
                    self.expect(k)?;
                    self.expect(K::KeywordBy)?;
                    if self.kw(K::KeywordNone)?.is_none() && self.object_reference(Ctx::Sure(&[&[K::KeywordNone]]), 0)?.is_none() {
                        return self.refuse();
                    }
                }
                K::KeywordAs | K::KeywordLogged | K::KeywordUnlogged | K::KeywordSequence => return self.refuse(),
                _ => return Ok(n),
            }
            n += 1;
        }
    }

    /// `_numeric_only`: a number, signed or not, as a `literal` given `field`.
    fn numeric_only(&mut self, field: u8) -> R<()> {
        let t = self.peek()?;
        if t.t == T::Num {
            self.take(t);
            self.leaf(K::Literal, field, t.s, t.e);
            return Ok(());
        }
        let c = self.byte(t.s);
        if t.t != T::Punct || !matches!(c, b'-' | b'+') || !self.op_len(t.s, 1) {
            return self.refuse();
        }
        let m = self.mark()?;
        self.take(Tok { e: t.s + 1, ..t });
        self.leaf(if c == b'-' { K::TMinus } else { K::TPlus }, 0, t.s, t.s + 1);
        let n = self.peek()?;
        if n.t != T::Num || self.has_extra_in(t.s + 1, n.s) {
            return self.refuse();
        }
        self.take(n);
        let id = self.node_span(K::Literal, m, t.s, n.e);
        self.set_field(id, field);
        Ok(())
    }

    /// `refresh materialized view [concurrently] v [with [no] data]`.
    fn refresh(&mut self) -> R<()> {
        let m = self.open(K::RefreshStatement, 0)?;
        self.expect(K::KeywordRefresh)?;
        self.expect(K::KeywordMaterialized)?;
        self.expect(K::KeywordView)?;
        self.kw(K::KeywordConcurrently)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        if self.kw(K::KeywordWith)?.is_some() {
            self.kw(K::KeywordNo)?;
            self.expect(K::KeywordData)?;
        }
        self.close(m);
        Ok(())
    }

    /// `truncate [table] t, … [restart | continue identity] [cascade | restrict]`: its tokens in the
    /// statement (`_truncate_statement` is hidden). `only` and `t *` are refused.
    fn truncate(&mut self) -> R<()> {
        self.expect(K::KeywordTruncate)?;
        self.kw(K::KeywordTable)?;
        loop {
            if self.is(K::KeywordOnly)? || self.object_reference(Ctx::Sure(&[&[K::KeywordOnly]]), 0)?.is_none() || self.at_punct(b"*")? {
                return self.refuse();
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        if self.kw(K::KeywordRestart)?.is_some() || self.kw(K::KeywordContinue)?.is_some() {
            self.expect(K::KeywordIdentity)?;
        }
        if self.kw(K::KeywordCascade)?.is_none() {
            self.kw(K::KeywordRestrict)?;
        }
        Ok(())
    }

    /// `drop table | view | index …`.
    fn drop(&mut self) -> R<()> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let next: Vec<K> = self.words()?.iter().map(|&(_, k)| k).collect();
        (self.at, self.last_end, self.look) = save;
        let (k, node) = if next.contains(&K::KeywordTable) {
            (K::KeywordTable, K::DropTable)
        } else if next.contains(&K::KeywordView) {
            (K::KeywordView, K::DropView)
        } else if next.contains(&K::KeywordIndex) {
            (K::KeywordIndex, K::DropIndex)
        } else if next.contains(&K::KeywordFunction) {
            (K::KeywordFunction, K::DropFunction)
        } else if next.contains(&K::KeywordMaterialized) {
            (K::KeywordMaterialized, K::DropMaterializedView)
        } else if next.contains(&K::KeywordSequence) {
            (K::KeywordSequence, K::DropSequence)
        } else if next.contains(&K::KeywordType) {
            (K::KeywordType, K::DropType)
        } else {
            return self.refuse();
        };
        let m = self.open(node, 0)?;
        self.expect(K::KeywordDrop)?;
        self.expect(k)?;
        if node == K::DropMaterializedView {
            self.expect(K::KeywordView)?;
        }
        if node == K::DropIndex {
            self.kw(K::KeywordConcurrently)?;
            self.if_exists()?;
            self.expect_ident(Ctx::Sure(&[&[K::KeywordIf]]), f::NAME)?;
            if self.at_punct(b".")? || self.at_punct(b",")? {
                return self.refuse();
            }
        } else {
            self.if_exists()?;
            loop {
                if self.object_reference(Ctx::Sure(&[&[K::KeywordIf]]), 0)?.is_none() {
                    return self.refuse();
                }
                if node == K::DropFunction && self.at_punct(b"(")? {
                    self.function_arguments()?;
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        if self.kw(K::KeywordCascade)?.is_none() {
            self.kw(K::KeywordRestrict)?;
        }
        if node == K::DropIndex && self.is(K::KeywordOn)? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `transaction`: `begin [work|transaction] [;] statement; … commit|rollback [work|transaction]`,
    /// pushed in the statement's place.
    fn transaction(&mut self) -> R<()> {
        let m = self.open(K::Transaction, 0)?;
        self.expect(K::KeywordBegin)?;
        if self.kw(K::KeywordWork)?.is_none() {
            self.kw(K::KeywordTransaction)?;
        }
        if self.is(K::KeywordIsolation)? || self.is(K::KeywordRead)? || self.is(K::KeywordDeferrable)? || self.is(K::KeywordNot)? {
            return self.refuse();
        }
        self.punct(b";", K::TSemi)?;
        loop {
            let ws = self.words()?;
            let end = ws.iter().any(|&(_, k)| matches!(k, K::KeywordCommit | K::KeywordRollback));
            if end {
                // `rollback to savepoint` is a statement inside the transaction.
                let save = (self.at, self.last_end, self.look);
                let t = self.peek()?;
                self.take(t);
                let to = self.is(K::KeywordTo)? || {
                    let (w, tr) = (self.is(K::KeywordWork)?, self.is(K::KeywordTransaction)?);
                    if w || tr {
                        let t = self.peek()?;
                        self.take(t);
                        self.is(K::KeywordTo)?
                    } else {
                        false
                    }
                };
                (self.at, self.last_end, self.look) = save;
                if !to {
                    let k = if self.is(K::KeywordCommit)? { K::KeywordCommit } else { K::KeywordRollback };
                    self.expect(k)?;
                    if self.kw(K::KeywordWork)?.is_none() {
                        self.kw(K::KeywordTransaction)?;
                    }
                    if self.is(K::KeywordAnd)? {
                        return self.refuse();
                    }
                    // `program` only allows `transaction` before `;` or a send meta-command (`\g`, ...).
                    let next = self.peek()?;
                    if !(next.t == T::Punct && matches!(self.byte(next.s), b';' | b'\\')) {
                        return self.refuse();
                    }
                    break;
                }
            }
            if self.is(K::KeywordBegin)? || self.peek()?.t == T::Eof {
                return self.refuse();
            }
            self.statement()?;
            self.expect_punct(b";", K::TSemi)?;
        }
        self.close(m);
        Ok(())
    }

    /// `block`: `begin [;] statement; … end`, ended by the first `end`.
    fn block(&mut self) -> R<()> {
        let m = self.open(K::Block, 0)?;
        self.expect(K::KeywordBegin)?;
        self.punct(b";", K::TSemi)?;
        while !self.is(K::KeywordEnd)? {
            if self.is(K::KeywordBegin)? || self.peek()?.t == T::Eof {
                return self.refuse();
            }
            self.statement()?;
            self.expect_punct(b";", K::TSemi)?;
        }
        self.expect(K::KeywordEnd)?;
        self.close(m);
        Ok(())
    }

    /// `transaction_statement`: `begin`, `commit`, `rollback [to savepoint] x`, `savepoint x`,
    /// `release [savepoint] x`, `start transaction`.
    fn transaction_statement(&mut self) -> R<()> {
        let m = self.open(K::TransactionStatement, 0)?;
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return self.refuse() };
        self.expect(k)?;
        let opt = |p: &mut Self| -> R<()> {
            if p.kw(K::KeywordWork)?.is_none() {
                p.kw(K::KeywordTransaction)?;
            }
            Ok(())
        };
        match k {
            K::KeywordBegin => {
                opt(self)?;
                if self.is(K::KeywordIsolation)? || self.is(K::KeywordRead)? || self.is(K::KeywordDeferrable)? || self.is(K::KeywordNot)? {
                    return self.refuse();
                }
            }
            K::KeywordStart => {
                self.expect(K::KeywordTransaction)?;
                if self.peek()?.t == T::Word {
                    return self.refuse();
                }
            }
            K::KeywordCommit | K::KeywordEnd | K::KeywordAbort => {
                if self.is(K::KeywordPrepared)? {
                    return self.refuse();
                }
                opt(self)?;
                if self.is(K::KeywordAnd)? {
                    return self.refuse();
                }
            }
            K::KeywordRollback => {
                if self.is(K::KeywordPrepared)? {
                    return self.refuse();
                }
                opt(self)?;
                if self.kw(K::KeywordTo)?.is_some() {
                    self.kw(K::KeywordSavepoint)?;
                    self.expect_ident(Ctx::Sure(&[&[K::KeywordSavepoint]]), 0)?;
                } else if self.is(K::KeywordAnd)? {
                    return self.refuse();
                }
            }
            K::KeywordSavepoint => {
                self.expect_ident(NONE, 0)?;
            }
            K::KeywordRelease => {
                self.kw(K::KeywordSavepoint)?;
                self.expect_ident(Ctx::Sure(&[&[K::KeywordSavepoint]]), 0)?;
            }
            _ => return self.refuse(),
        }
        self.close(m);
        Ok(())
    }

    /// `create type t [as (columns) | as enum (…)]`.
    fn create_type(&mut self) -> R<()> {
        let m = self.open(K::CreateType, 0)?;
        self.expect(K::KeywordCreate)?;
        self.expect(K::KeywordType)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        if self.kw(K::KeywordAs)?.is_some() {
            if self.kw(K::KeywordEnum)?.is_some() {
                let e = self.open(K::EnumElements, 0)?;
                self.expect_punct(b"(", K::TLParen)?;
                if !self.at_punct(b")")? {
                    loop {
                        let t = self.peek()?;
                        if t.t != T::Str {
                            return self.refuse();
                        }
                        self.string_literal(f::ENUM_ELEMENT)?;
                        if self.punct(b",", K::TComma)?.is_none() {
                            break;
                        }
                    }
                }
                self.expect_punct(b")", K::TRParen)?;
                self.close(e);
            } else if self.at_punct(b"(")? {
                self.table_elements()?;
                if self.is(K::KeywordCollate)? {
                    return self.refuse();
                }
            } else {
                return self.refuse();
            }
        } else if self.at_punct(b"(")? {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `create role | user | group name [with] options`: options that are identifiers.
    fn create_role(&mut self) -> R<()> {
        let m = self.open(K::CreateRole, 0)?;
        self.expect(K::KeywordCreate)?;
        if self.kw(K::KeywordRole)?.is_none() && self.kw(K::KeywordUser)?.is_none() {
            self.expect(K::KeywordGroup)?;
        }
        self.expect_ident(NONE, 0)?;
        self.kw(K::KeywordWith)?;
        let others: &[K] = &[K::KeywordValid, K::KeywordConnection, K::KeywordEncrypted, K::KeywordPassword, K::KeywordIn, K::KeywordRole, K::KeywordAdmin, K::KeywordUser, K::KeywordGroup, K::KeywordWith];
        loop {
            let t = self.peek()?;
            if t.t != T::Word && t.t != T::Quoted {
                break;
            }
            if self.words()?.iter().any(|&(_, k)| others.contains(&k)) {
                return self.refuse();
            }
            self.expect_ident(Ctx::Sure(&[others]), f::OPTION)?;
        }
        self.close(m);
        Ok(())
    }

    /// `grant | revoke privileges on target to | from grantees`.
    fn grant_or_revoke(&mut self, k: K) -> R<()> {
        let m = self.mark()?;
        self.expect(k)?;
        if self.is(K::KeywordGrant)? || self.is(K::KeywordAdmin)? || self.is(K::KeywordInherit)? {
            return self.refuse();
        }
        // `_privileges`.
        if self.kw(K::KeywordAll)?.is_some() {
            self.kw(K::KeywordPrivileges)?;
            if self.at_punct(b"(")? {
                return self.refuse();
            }
        } else {
            loop {
                let p = self.open(K::Privilege, 0)?;
                let ws = self.words()?;
                let named = [K::KeywordSelect, K::KeywordInsert, K::KeywordUpdate, K::KeywordDelete, K::KeywordTruncate, K::KeywordReferences, K::KeywordTrigger, K::KeywordCreate, K::KeywordTemporary, K::KeywordTemp, K::KeywordExecute, K::KeywordSet];
                if let Some(&(_, x)) = ws.iter().find(|&&(_, x)| named.contains(&x)) {
                    self.expect(x)?;
                } else if self.is(K::KeywordAlter)? || self.is(K::KeywordOn)? {
                    return self.refuse();
                } else {
                    self.expect_ident(Ctx::Sure(&[&[K::KeywordOn, K::KeywordAll, K::KeywordAlter]]), 0)?;
                }
                if self.at_punct(b"(")? {
                    return self.refuse();
                }
                self.close(p);
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        self.expect(K::KeywordOn)?;
        // `_privilege_target`.
        let ws = self.words()?;
        if ws.iter().any(|&(_, x)| matches!(x, K::KeywordFunction | K::KeywordProcedure | K::KeywordRoutine)) {
            let x = ws.iter().find(|&&(_, x)| matches!(x, K::KeywordFunction | K::KeywordProcedure | K::KeywordRoutine)).expect("one").1;
            self.expect(x)?;
            loop {
                if self.object_reference(NONE, 0)?.is_none() {
                    return self.refuse();
                }
                if self.at_punct(b"(")? {
                    self.function_arguments()?;
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        } else if ws.iter().any(|&(_, x)| matches!(x, K::KeywordDatabase | K::KeywordLanguage | K::KeywordSchema | K::KeywordTablespace)) {
            let x = ws.iter().find(|&&(_, x)| matches!(x, K::KeywordDatabase | K::KeywordLanguage | K::KeywordSchema | K::KeywordTablespace)).expect("one").1;
            self.expect(x)?;
            loop {
                self.expect_ident(NONE, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        } else if ws.iter().any(|&(_, x)| x == K::KeywordAll) && self.next_is_all_target()? {
            // `all tables | sequences | functions | procedures | routines in schema s, …`.
            self.expect(K::KeywordAll)?;
            let ws = self.words()?;
            let Some(&(_, x)) = ws.iter().find(|&&(_, x)| matches!(x, K::KeywordTables | K::KeywordSequences | K::KeywordFunctions | K::KeywordProcedures | K::KeywordRoutines)) else {
                return self.refuse();
            };
            self.expect(x)?;
            self.expect(K::KeywordIn)?;
            self.expect(K::KeywordSchema)?;
            loop {
                self.expect_ident(NONE, 0)?;
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        } else {
            if ws.iter().any(|&(_, x)| matches!(x, K::KeywordForeign | K::KeywordDomain | K::KeywordType | K::KeywordLarge | K::KeywordParameter | K::KeywordAll)) {
                return self.refuse();
            }
            if self.kw(K::KeywordTable)?.is_none() {
                self.kw(K::KeywordSequence)?;
            }
            loop {
                if self.object_reference(NONE, 0)?.is_none() {
                    return self.refuse();
                }
                if self.punct(b",", K::TComma)?.is_none() {
                    break;
                }
            }
        }
        self.expect(if k == K::KeywordGrant { K::KeywordTo } else { K::KeywordFrom })?;
        loop {
            self.kw(K::KeywordGroup)?;
            self.expect_ident(Ctx::Sure(&[&[K::KeywordGroup]]), 0)?;
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        if k == K::KeywordGrant && self.kw(K::KeywordWith)?.is_some() {
            self.expect(K::KeywordGrant)?;
            self.expect(K::KeywordOption)?;
        }
        if self.is(K::KeywordGranted)? {
            return self.refuse();
        }
        if k == K::KeywordRevoke && self.kw(K::KeywordCascade)?.is_none() {
            self.kw(K::KeywordRestrict)?;
        }
        self.node(if k == K::KeywordGrant { K::GrantStatement } else { K::RevokeStatement }, m);
        Ok(())
    }

    /// `alter function f(arguments) options`.
    fn alter_function(&mut self) -> R<()> {
        let m = self.open(K::AlterFunction, 0)?;
        self.expect(K::KeywordAlter)?;
        self.expect(K::KeywordFunction)?;
        if self.object_reference(NONE, 0)?.is_none() {
            return self.refuse();
        }
        if self.at_punct(b"(")? {
            self.function_arguments()?;
        }
        let mut any = false;
        loop {
            if self.is(K::KeywordLanguage)? || self.is(K::KeywordAs)? {
                return self.refuse();
            }
            if !self.function_option()? {
                break;
            }
            any = true;
        }
        if !any {
            return self.refuse();
        }
        self.kw(K::KeywordRestrict)?;
        self.close(m);
        Ok(())
    }

    /// `alter extension e update [to v] | add|drop function f(arguments) | table t …`.
    fn alter_extension(&mut self) -> R<()> {
        let m = self.open(K::AlterExtension, 0)?;
        self.expect(K::KeywordAlter)?;
        self.expect(K::KeywordExtension)?;
        self.expect_ident(NONE, 0)?;
        if self.kw(K::KeywordUpdate)?.is_some() {
            if self.kw(K::KeywordTo)?.is_some() {
                let t = self.peek()?;
                if t.t == T::Str {
                    self.take(t);
                    self.leaf(K::Literal, 0, t.s, t.e);
                } else {
                    self.expect_ident(NONE, 0)?;
                }
            }
        } else if self.kw(K::KeywordAdd)?.is_some() || self.kw(K::KeywordDrop)?.is_some() {
            let ws = self.words()?;
            let Some(&(_, x)) = ws.first() else { return self.refuse() };
            match x {
                K::KeywordFunction => {
                    self.expect(x)?;
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                    if self.at_punct(b"(")? {
                        self.function_arguments()?;
                    }
                }
                K::KeywordTable | K::KeywordSequence | K::KeywordView | K::KeywordIndex => {
                    self.expect(x)?;
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                }
                _ => return self.refuse(),
            }
        } else {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `alter table [if exists] t add [column] …, drop column …`: the common forms; others refused.
    fn alter(&mut self) -> R<()> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let function = self.is(K::KeywordFunction)?;
        let extension = self.is(K::KeywordExtension)?;
        let sequence = self.is(K::KeywordSequence)?;
        let type_ = self.is(K::KeywordType)?;
        (self.at, self.last_end, self.look) = save;
        if type_ {
            return self.alter_type();
        }
        if function {
            return self.alter_function();
        }
        if sequence {
            return self.alter_sequence();
        }
        if extension {
            return self.alter_extension();
        }
        let m = self.open(K::AlterTable, 0)?;
        self.expect(K::KeywordAlter)?;
        if !self.is(K::KeywordTable)? {
            return self.refuse();
        }
        self.expect(K::KeywordTable)?;
        self.if_exists()?;
        // `only t`: a keyword after `only` is refused (`only` may be the table's name).
        let only = self.kw(K::KeywordOnly)?.is_some();
        let named = if only { self.object_reference(Ctx::Unsure(&[]), 0)? } else { self.object_reference(Ctx::Sure(&[&[K::KeywordIf, K::KeywordOnly]]), 0)? };
        if named.is_none() {
            return self.refuse();
        }
        loop {
            let s = self.mark()?;
            if self.is(K::KeywordAdd)? {
                self.expect(K::KeywordAdd)?;
                let ws = self.words()?;
                if ws.iter().any(|&(_, k)| matches!(k, K::KeywordConstraint | K::KeywordPrimary | K::KeywordUnique | K::KeywordForeign | K::KeywordCheck | K::KeywordExclude)) {
                    // `add_constraint`: `add [constraint name] body`, the body a `constraint`.
                    if self.kw(K::KeywordConstraint)?.is_some() {
                        self.expect_ident(NONE, 0)?;
                    }
                    let c = self.open(K::Constraint, 0)?;
                    self.constraint_body()?;
                    self.close(c);
                    self.constraint_attributes()?;
                    self.node(K::AddConstraint, s);
                    if self.punct(b",", K::TComma)?.is_none() {
                        break;
                    }
                    continue;
                }
                self.kw(K::KeywordColumn)?;
                self.if_not_exists()?;
                self.column_definition()?;
                if self.is(K::KeywordFirst)? || self.is(K::KeywordAfter)? {
                    return self.refuse();
                }
                self.node(K::AddColumn, s);
            } else if self.is(K::KeywordRename)? {
                self.expect(K::KeywordRename)?;
                if self.kw(K::KeywordTo)?.is_some() {
                    // `rename to t`.
                    if self.object_reference(NONE, 0)?.is_none() {
                        return self.refuse();
                    }
                    self.node(K::RenameObject, s);
                } else {
                    // `rename [column] a to b`: `column` may be the old name (`rename column to b`).
                    if self.kw(K::KeywordColumn)?.is_some() && self.is(K::KeywordTo)? {
                        return self.refuse();
                    }
                    self.expect_ident(Ctx::Sure(&[&[K::KeywordColumn, K::KeywordTo]]), f::OLD_NAME)?;
                    self.expect(K::KeywordTo)?;
                    self.expect_ident(NONE, f::NEW_NAME)?;
                    self.node(K::RenameColumn, s);
                }
            } else if self.is(K::KeywordValidate)? {
                self.expect(K::KeywordValidate)?;
                self.expect(K::KeywordConstraint)?;
                self.expect_ident(NONE, 0)?;
                self.node(K::ValidateConstraint, s);
            } else if self.is(K::KeywordOwner)? {
                self.expect(K::KeywordOwner)?;
                self.expect(K::KeywordTo)?;
                self.expect_ident(NONE, 0)?;
                self.node(K::ChangeOwnership, s);
            } else if self.is(K::KeywordSet)? && self.next_is(K::KeywordSchema)? {
                self.expect(K::KeywordSet)?;
                self.expect(K::KeywordSchema)?;
                self.expect_ident(NONE, f::SCHEMA)?;
                self.node(K::SetSchema, s);
            } else if self.is(K::KeywordDrop)? && self.next_is(K::KeywordConstraint)? {
                self.expect(K::KeywordDrop)?;
                self.expect(K::KeywordConstraint)?;
                self.if_exists()?;
                self.expect_ident(Ctx::Sure(&[&[K::KeywordIf]]), 0)?;
                if self.kw(K::KeywordCascade)?.is_none() {
                    self.kw(K::KeywordRestrict)?;
                }
                self.node(K::DropConstraint, s);
            } else if self.is(K::KeywordDrop)? {
                self.expect(K::KeywordDrop)?;
                if !self.is(K::KeywordColumn)? {
                    return self.refuse();
                }
                self.expect(K::KeywordColumn)?;
                self.if_exists()?;
                self.expect_ident(Ctx::Sure(&[&[K::KeywordIf]]), f::NAME)?;
                if self.kw(K::KeywordCascade)?.is_none() {
                    self.kw(K::KeywordRestrict)?;
                }
                self.node(K::DropColumn, s);
            } else if self.is(K::KeywordAlter)? {
                self.alter_column()?;
                self.node(K::AlterColumn, s);
            } else if (self.is(K::KeywordSet)? || self.is(K::KeywordReset)?) && self.next_is_paren()? {
                // `set (…)`, `reset (…)`: storage parameters.
                let kind = if self.kw(K::KeywordSet)?.is_some() { K::SetStorageParameters } else { self.expect(K::KeywordReset)?; K::ResetStorageParameters };
                self.storage_parameter_list()?;
                self.node(kind, s);
            } else {
                return self.refuse();
            }
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
        }
        self.close(m);
        Ok(())
    }

    /// `alter type t` then `add value [if not exists] 's' [before | after 's']`, `rename value 's'
    /// to 's'`, `rename to t`, `owner to r`, `set schema s`. The name is an identifier, or
    /// `schema.name` as an `object_reference`. Attribute actions are refused.
    fn alter_type(&mut self) -> R<()> {
        let m = self.open(K::AlterType, 0)?;
        self.expect(K::KeywordAlter)?;
        self.expect(K::KeywordType)?;
        let n = self.mark()?;
        self.expect_ident(Ctx::Unsure(&[]), 0)?;
        if self.at_punct(b".")? {
            let t = self.peek()?;
            self.take(Tok { e: t.s + 1, ..t });
            self.token(K::TDot, 0, t.s, t.s + 1);
            self.expect_ident(NONE, 0)?;
            self.node(K::ObjectReference, n);
            if self.at_punct(b".")? {
                return self.refuse();
            }
        }
        let quoted = |p: &mut Self| -> R<()> {
            let t = p.peek()?;
            if t.t != T::Str || p.byte(t.s) != b'\'' {
                return p.refuse();
            }
            p.take(t);
            p.leaf(K::Literal, 0, t.s, t.e);
            Ok(())
        };
        let s = self.mark()?;
        if self.kw(K::KeywordAdd)?.is_some() {
            if self.kw(K::KeywordValue)?.is_none() {
                return self.refuse();
            }
            self.if_not_exists()?;
            quoted(self)?;
            if self.kw(K::KeywordBefore)?.is_some() || self.kw(K::KeywordAfter)?.is_some() {
                quoted(self)?;
            }
        } else if self.kw(K::KeywordRename)?.is_some() {
            if self.kw(K::KeywordValue)?.is_some() {
                quoted(self)?;
                self.expect(K::KeywordTo)?;
                quoted(self)?;
            } else if self.kw(K::KeywordTo)?.is_some() {
                if self.object_reference(NONE, 0)?.is_none() {
                    return self.refuse();
                }
                self.node(K::RenameObject, s);
            } else {
                return self.refuse();
            }
        } else if self.kw(K::KeywordOwner)?.is_some() {
            self.expect(K::KeywordTo)?;
            self.expect_ident(NONE, 0)?;
            self.node(K::ChangeOwnership, s);
        } else if self.kw(K::KeywordSet)?.is_some() {
            self.expect(K::KeywordSchema)?;
            self.expect_ident(NONE, f::SCHEMA)?;
            self.node(K::SetSchema, s);
        } else {
            return self.refuse();
        }
        self.close(m);
        Ok(())
    }

    /// `alter_column`'s children: `alter [column] c` then `set | drop not null`, `[set data] type t
    /// [using e]`, `set default e`, `drop default`. The other actions are refused.
    fn alter_column(&mut self) -> R<()> {
        self.expect(K::KeywordAlter)?;
        self.kw(K::KeywordColumn)?;
        self.expect_ident(Ctx::Unsure(&[]), f::NAME)?;
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return self.refuse() };
        match k {
            K::KeywordSet | K::KeywordDrop => {
                self.expect(k)?;
                let next = self.words()?.first().map(|&(_, k)| k);
                match next {
                    Some(K::KeywordNot) => {
                        self.expect(K::KeywordNot)?;
                        self.expect(K::KeywordNull)?;
                    }
                    Some(K::KeywordDefault) => {
                        self.expect(K::KeywordDefault)?;
                        if k == K::KeywordSet {
                            self.expr(0, 0)?;
                        }
                    }
                    Some(K::KeywordData) if k == K::KeywordSet => {
                        self.expect(K::KeywordData)?;
                        self.alter_column_type()?;
                    }
                    _ => return self.refuse(),
                }
            }
            K::KeywordType => self.alter_column_type()?,
            _ => return self.refuse(),
        }
        Ok(())
    }

    /// `type t [using e]` of `alter column`.
    fn alter_column_type(&mut self) -> R<()> {
        self.expect(K::KeywordType)?;
        self.type_(f::TYPE)?;
        if self.is(K::KeywordCollate)? {
            return self.refuse();
        }
        if self.kw(K::KeywordUsing)?.is_some() {
            self.expr(0, 0)?;
        }
        Ok(())
    }

    /// Whether the token after the next may be keyword `k`.
    pub(super) fn next_is(&mut self, k: K) -> R<bool> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let is = self.is(k)?;
        (self.at, self.last_end, self.look) = save;
        Ok(is)
    }

    /// Whether the token after the next is `(`.
    pub(super) fn next_is_paren(&mut self) -> R<bool> {
        let save = (self.at, self.last_end, self.look);
        let t = self.peek()?;
        self.take(t);
        let paren = self.at_punct(b"(")?;
        (self.at, self.last_end, self.look) = save;
        Ok(paren)
    }

    /// `set [session | local] name to | = value, …`, `set time zone …`.
    fn set_statement(&mut self) -> R<()> {
        let m = self.open(K::SetStatement, 0)?;
        self.expect(K::KeywordSet)?;
        if self.kw(K::KeywordSession)?.is_none() {
            self.kw(K::KeywordLocal)?;
        }
        let ws = self.words()?;
        if ws.iter().any(|&(_, k)| matches!(k, K::KeywordSchema | K::KeywordNames | K::KeywordTime | K::KeywordRole | K::KeywordTransaction | K::KeywordConstraints | K::KeywordAuthorization | K::KeywordCharacteristics)) {
            return self.refuse();
        }
        if self.object_reference(Ctx::Sure(&[&[K::KeywordSchema, K::KeywordNames, K::KeywordTime, K::KeywordRole, K::KeywordTransaction, K::KeywordSession, K::KeywordLocal, K::KeywordConstraints]]), 0)?.is_none() {
            return self.refuse();
        }
        if self.kw(K::KeywordTo)?.is_none() {
            if self.is(K::KeywordFrom)? {
                return self.refuse();
            }
            self.expect_punct(b"=", K::TEq)?;
        }
        loop {
            self.set_value()?;
            if self.punct(b",", K::TComma)?.is_none() {
                break;
            }
            // `,` then the next name and its `to`/`=`, or the next value.
            let save = (self.at, self.last_end, self.look);
            let t = self.peek()?;
            self.take(t);
            let assignment = self.is(K::KeywordTo)? || self.at_punct(b"=")? || self.at_punct(b".")?;
            (self.at, self.last_end, self.look) = save;
            if assignment {
                return self.refuse();
            }
        }
        self.close(m);
        Ok(())
    }

    /// `_set_value`: a literal, `default`, `on`, `off`, or an identifier.
    fn set_value(&mut self) -> R<()> {
        let t = self.peek()?;
        match t.t {
            T::Str | T::EStr | T::Num | T::Dollar => {
                self.atom(false)?;
            }
            T::Punct if matches!(self.byte(t.s), b'-' | b'+') => {
                self.atom(false)?;
            }
            T::Word | T::Quoted => {
                let ws = self.words()?;
                if let Some(&(_, k)) = ws.iter().find(|&&(_, k)| matches!(k, K::KeywordDefault | K::KeywordOn | K::KeywordOff)) {
                    self.expect(k)?;
                } else if ws.iter().any(|&(_, k)| matches!(k, K::KeywordTrue | K::KeywordFalse | K::KeywordNull)) {
                    self.atom(false)?;
                } else {
                    self.expect_ident(NONE, 0)?;
                }
            }
            _ => return self.refuse(),
        }
        Ok(())
    }

    /// `reset name | all`.
    fn reset_statement(&mut self) -> R<()> {
        let m = self.open(K::ResetStatement, 0)?;
        self.expect(K::KeywordReset)?;
        if self.kw(K::KeywordAll)?.is_none() {
            if self.is(K::KeywordSession)? || self.is(K::KeywordRole)? {
                return self.refuse();
            }
            if self.object_reference(Ctx::Sure(&[&[K::KeywordAll, K::KeywordSession, K::KeywordRole]]), 0)?.is_none() {
                return self.refuse();
            }
        }
        self.close(m);
        Ok(())
    }

    /// `comment on table | view | column | index | schema … is 'text' | null`.
    fn comment_statement(&mut self) -> R<()> {
        let m = self.open(K::CommentStatement, 0)?;
        self.expect(K::KeywordComment)?;
        self.expect(K::KeywordOn)?;
        let ws = self.words()?;
        let Some(&(_, k)) = ws.first() else { return self.refuse() };
        match k {
            K::KeywordTable | K::KeywordView | K::KeywordIndex | K::KeywordSequence | K::KeywordExtension => {
                self.expect(k)?;
                if self.object_reference(NONE, 0)?.is_none() {
                    return self.refuse();
                }
            }
            K::KeywordSchema | K::KeywordDatabase | K::KeywordRole | K::KeywordType | K::KeywordTablespace => {
                self.expect(k)?;
                self.expect_ident(NONE, 0)?;
            }
            K::KeywordColumn => {
                self.expect(K::KeywordColumn)?;
                // `@object_reference{_qualified_field}`.
                let n = self.mark()?;
                let Some(d) = self.dotted(NONE, 64)? else { return self.refuse() };
                if self.at_punct(b".")? {
                    return self.refuse();
                }
                match d.n {
                    2 | 3 => {
                        self.write_reference(&d, d.n - 1, 0);
                        let dot = d.dots[d.n - 1];
                        self.token(K::TDot, 0, dot, dot + 1);
                        self.leaf(K::Identifier, f::NAME, d.parts[d.n - 1].0, d.parts[d.n - 1].1);
                    }
                    _ => return self.refuse(),
                }
                self.node(K::ObjectReference, n);
            }
            _ => return self.refuse(),
        }
        self.expect(K::KeywordIs)?;
        let t = self.peek()?;
        if self.kw(K::KeywordNull)?.is_none() {
            if !matches!(t.t, T::Str | T::EStr | T::Dollar) {
                return self.refuse();
            }
            if t.t == T::Str {
                self.string_literal(0)?;
            } else {
                self.atom(false)?;
            }
        }
        self.close(m);
        Ok(())
    }
}
