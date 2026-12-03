//! Python's linking of a call graph's names: attributes, bases and the method resolution order
//!
//! A name is the graph's id (`LinkNames`): a marker of the summary's (`m.<type>.T.x`, `C.<self>.x`) is found by
//! walking the name's parents and comparing one segment each, and a derived name (`C.m`, `m.<imported>.x`) is made
//! as a child of an id, never by formatting and splitting whole texts (design "Reference Graph in One Sweep", 3b).

use super::*;

/// Python's linking of the call graph (`CallRules::link`).
pub(crate) trait PythonLinks {
    /// Links a Python callee name: what the name itself names (`member`), else the member of the
    /// longest prefix something names: an alias to follow, a class whose method resolution order
    /// gives the attribute, a function or value whose attribute is set at run time (unknown), or a
    /// module whose member this is. A late-bound name (`pkg.C.m^`, `pkg.C.^` for `cls()`) is the
    /// class's and every workspace subclass's.
    fn link_python(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Link;
    fn reference_field(
        &self,
        class: &LinkId,
        field: &str,
        member: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link;
    fn reference_type_members(
        &self,
        caller: &LinkId,
        aliases: &[(u32, LinkId)],
        member: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link;
    /// A late-bound name, `pkg.C.m^` (`self.m()`, `cls.m()`) or `pkg.C.^` (`cls()`): the class's
    /// method (instantiation) and every workspace subclass's. Unknown where a class whose base
    /// no name denotes, which may derive from `C`, defines the method.
    fn link_late_python(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Link;
    /// Attribute `attribute` of class `class`, as its method resolution order gives it; unknown
    /// where no workspace class of it defines the attribute (an instance's attribute, one set at
    /// run time, another module's class's).
    fn class_member(
        &self,
        class: &LinkId,
        attribute: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link;
    fn reference_bases(&self, class: &LinkId, followed: &mut Vec<LinkId>) -> Vec<LinkId>;
    fn reference_order(&self, class: &LinkId, followed: &mut Vec<LinkId>) -> Vec<LinkId>;
    fn reference_method(
        &self,
        order: &[LinkId],
        attribute: &str,
        followed: &mut Vec<LinkId>,
    ) -> Option<Link>;
    fn reference_fq_class(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Option<LinkId>;
    /// The class `short` names in `module`: imported there, or defined there (`<class>`).
    fn reference_type(
        &self,
        module: LinkId,
        short: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Option<LinkId>;
}

/// The markers a reference's name may carry, in the order `link_python` reads them.
const MARKERS: [&str; 6] = ["<type>", "<field>", "<bare>", "<unqualified>", "<self>", "<super>"];
const TYPE: usize = 0;
const FIELD: usize = 1;
const BARE: usize = 2;
const UNQUALIFIED: usize = 3;
const SELF: usize = 4;
const SUPER: usize = 5;

/// Each marker's first occurrence in `name`'s text with a name before and after it, as `text.split_once(".<m>.")`
/// finds it: one walk up the name's parents.
fn marks(names: &LinkNames, name: LinkId) -> [Option<LinkId>; 6] {
    let mut found = [None; 6];
    for at in names.lineage(name).skip(1) {
        let segment = names.segment(at);
        if segment.starts_with('<')
            && names.parent(at).is_some()
            && let Some(marker) = MARKERS.iter().position(|marker| *marker == segment)
        {
            found[marker] = Some(at);
        }
    }
    found
}

/// The name before marker `at` of `name`, and the text after it.
fn split<'n>(names: &'n LinkNames, name: LinkId, at: Option<LinkId>) -> Option<(LinkId, &'n str)> {
    let at = at?;
    Some((names.parent(at)?, &names.text(name)[names.text(at).len() + 1..]))
}

/// `module.<kind>.short` (`kind` a marker segment, `short` one segment or more).
fn keyed(names: &LinkNames, module: LinkId, kind: &str, short: &str) -> LinkId {
    let family = names.family(module);
    names.under(names.child(family, Some(module), kind), short)
}

impl PythonLinks for Graph {
    /// Links a Python callee name: what the name itself names (`member`), else the member of the
    /// longest prefix something names: an alias to follow, a class whose method resolution order
    /// gives the attribute, a function or value whose attribute is set at run time (unknown), or a
    /// module whose member this is. A late-bound name (`pkg.C.m^`, `pkg.C.^` for `cls()`) is the
    /// class's and every workspace subclass's.
    fn link_python(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Link {
        let names = &*self.names;
        let family = names.family(*name);
        if self.references {
            let marks = marks(names, *name);
            if let Some((module, rest)) = split(names, *name, marks[TYPE])
                && let Some((short, attribute)) = rest.split_once('.')
            {
                return self
                    .reference_type(module, short, hops, followed)
                    .and_then(|class| {
                        self.reference_method(
                            &self.reference_order(&class, followed),
                            attribute,
                            followed,
                        )
                    })
                    .unwrap_or_default();
            }
            if let Some((class, rest)) = split(names, *name, marks[FIELD])
                && let Some((field, member)) = rest.split_once('.')
            {
                return self.reference_field(&class, field, member, hops + 1, followed);
            }
            if marks[UNQUALIFIED].is_none()
                && let Some((module, rest)) = split(names, *name, marks[BARE])
                && let Some((short, fallback)) = rest.split_once("=>")
            {
                let declared = keyed(names, module, "<declared>", short);
                followed.push(declared);
                if let Some(aliases) = self.aliases.get(&declared) {
                    return self.union(
                        aliases.iter().map(|(_, target)| *target).collect(),
                        hops + 1,
                        followed,
                    );
                }
                let imported = keyed(names, module, "<imported>", short);
                followed.push(imported);
                if let Some(aliases) = self.aliases.get(&imported) {
                    return self.union(
                        aliases.iter().map(|(_, target)| *target).collect(),
                        hops + 1,
                        followed,
                    );
                }
                return if fallback.is_empty() {
                    Link::default()
                } else {
                    let fallback = names.intern(family, fallback);
                    followed.push(fallback);
                    self.link_python(&fallback, hops + 1, followed)
                };
            }
            if let Some((class, rest)) = split(names, *name, marks[UNQUALIFIED])
                && let Some((method, fallback)) = rest.split_once("=>")
            {
                let own = names.under(class, method);
                followed.push(own);
                if self.by_name.get(&own).is_some_and(|definitions| {
                    definitions.iter().any(|(_, (_, flags))| flags & CLASS == 0)
                }) {
                    return self.member(&own, hops + 1, followed).unwrap_or_default();
                }
                return if fallback.is_empty() {
                    Link::default()
                } else {
                    let fallback = names.intern(family, fallback);
                    followed.push(fallback);
                    self.link_python(&fallback, hops + 1, followed)
                };
            }
            if let Some((class, attribute)) = split(names, *name, marks[SELF]) {
                let order = self.reference_order(&class, followed);
                if let Some(found) = self.reference_method(&order, attribute, followed) {
                    return found;
                }
                // Composition can supply a method to a mixin through a sibling base.
                for child in self.subclasses.get(&class).into_iter().flatten() {
                    followed.push(*child);
                    for co_base in self.reference_bases(child, followed) {
                        if co_base != class {
                            let order = self.reference_order(&co_base, followed);
                            if let Some(found) = self.reference_method(&order, attribute, followed) {
                                return found;
                            }
                        }
                    }
                }
                return Link::default();
            }
            if let Some((class, attribute)) = split(names, *name, marks[SUPER]) {
                let order = self.reference_order(&class, followed);
                return self
                    .reference_method(&order[1..], attribute, followed)
                    .unwrap_or_default();
            }
        }
        let text = names.text(*name);
        if text.ends_with('^') {
            if self.references {
                let declared = text.trim_end_matches('^').trim_end_matches('.');
                return self.link_python(&names.intern(family, declared), hops + 1, followed);
            }
            return self.link_late_python(name, hops, followed);
        }
        if self.references {
            if let Some(entries) = self.by_name.get(name) {
                return Link {
                    defs: entries
                        .iter()
                        .map(|(file, (local, _))| DefRef {
                            file: *file,
                            local: *local,
                        })
                        .collect(),
                    open: false,
                };
            }
            if let Some(module) = names.parent(*name) {
                let imported = keyed(names, module, "<imported>", names.segment(*name));
                followed.push(imported);
                if let Some(aliases) = self.aliases.get(&imported) {
                    return self.union(
                        aliases.iter().map(|(_, target)| *target).collect(),
                        hops + 1,
                        followed,
                    );
                }
            }
        }
        if let Some(link) = self.member(name, hops, followed) {
            return link;
        }
        for prefix in names.lineage(*name).skip(1) {
            rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::LinkPrefix, 4, 0);
            // The text after the prefix and its dot.
            let rest = &text[names.text(prefix).len() + 1..];
            if let Some(entries) = self.aliases.get(&prefix) {
                let targets = entries
                    .iter()
                    .filter(|(_, target)| *target != prefix)
                    // Declared reexports resolve symbols, not module-valued
                    // attributes. Direct module imports already name their
                    // target before linking; following this prefix would add
                    // a runtime alias relation absent from the reference graph.
                    .filter(|(_, target)| {
                        !self.references
                            || !self.modules.contains_key(target)
                            || self.by_name.contains_key(target)
                    })
                    .map(|(_, target)| names.under(*target, rest))
                    .collect::<Vec<_>>();
                if !targets.is_empty() {
                    return self.union(targets, hops, followed);
                }
            }
            if let Some(entries) = self.by_name.get(&prefix) {
                let attribute = rest;
                if self.references
                    && entries.iter().all(|(_, (_, flags))| flags & CLASS != 0)
                    && let Some((field, member)) = attribute.split_once('.')
                {
                    return self.reference_field(&prefix, field, member, hops + 1, followed);
                }
                if !attribute.contains('.')
                    && entries.iter().all(|(_, (_, flags))| flags & CLASS != 0)
                {
                    return self.class_member(&prefix, attribute, hops, followed);
                }
                return OPEN_LINK;
            }
            if self.opaque.contains_key(&prefix) {
                return OPEN_LINK;
            }
            if let Some(entries) = self.modules.get(&prefix) {
                // A member of a workspace module that neither a definition, an alias nor another
                // binding gives: a submodule's. Only a star import can bind it to a definition,
                // and only an open summary can hide one.
                let stars = entries
                    .iter()
                    .flat_map(|(_, (stars, _))| stars.iter())
                    .map(|star| names.under(*star, rest))
                    .collect::<Vec<_>>();
                let starred = !stars.is_empty();
                let mut link = self.union(stars, hops, followed);
                let open = entries.iter().any(|(_, (_, open))| *open);
                link.open |= open || (starred && link.defs.is_empty());
                return link;
            }
        }
        // Outside the workspace: the standard library, installed packages, builtins.
        Link::default()
    }

    fn reference_field(
        &self,
        class: &LinkId,
        field: &str,
        member: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link {
        let names = &*self.names;
        let order = self.reference_order(class, followed);
        let parameters = crate::code_rule_dsl::calls::contracts::get(self.reference_contracts).constructor_names(field);
        for base in order {
            if let Some(parameters) = &parameters {
                for parameter in parameters {
                    // `contracts::parameter_key`: `C.<init-parameter>.p`.
                    let key = keyed(names, base, "<init-parameter>", parameter);
                    followed.push(key);
                    if let Some(aliases) = self.aliases.get(&key) {
                        if aliases
                            .iter()
                            .all(|(_, target)| names.text(*target) == crate::code_rule_dsl::calls::contracts::UNANNOTATED)
                        {
                            break;
                        }
                        return self.reference_type_members(class, aliases, member, hops, followed);
                    }
                }
            }
            let key = names.under(base, field);
            followed.push(key);
            if let Some(aliases) = self.aliases.get(&key) {
                return self.reference_type_members(class, aliases, member, hops, followed);
            }
        }
        Link::default()
    }

    fn reference_type_members(
        &self,
        caller: &LinkId,
        aliases: &[(u32, LinkId)],
        member: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link {
        let names = &*self.names;
        let mut targets = Vec::new();
        for (_, target) in aliases {
            let class = if let Some(annotation) = names.text(*target).strip_prefix("<annotation>.") {
                names
                    .parent(*caller)
                    .and_then(|module| self.reference_type(module, annotation, hops, followed))
            } else {
                match self.class_of(target, hops + 1, followed) {
                    Some(Mro::Workspace(class)) => Some(class),
                    _ => None,
                }
            };
            if let Some(class) = class {
                targets.push(names.under(class, member));
            }
        }
        self.union(targets, hops + 1, followed)
    }

    /// A late-bound name, `pkg.C.m^` (`self.m()`, `cls.m()`) or `pkg.C.^` (`cls()`): the class's
    /// method (instantiation) and every workspace subclass's. Unknown where a class whose base
    /// no name denotes, which may derive from `C`, defines the method.
    fn link_late_python(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Link {
        let names = &*self.names;
        let Some(class) = names.parent(*name) else {
            return OPEN_LINK;
        };
        let segment = names.segment(*name);
        let attribute = &segment[..segment.len() - 1];
        let lookup = |class: &LinkId, followed: &mut Vec<LinkId>| {
            if attribute.is_empty() {
                self.instantiate(class, hops + 1, followed)
            } else {
                self.class_member(class, attribute, hops + 1, followed)
            }
        };
        let mut link = lookup(&class, followed);
        let mut seen = HashSet::from([class]);
        let mut pending = vec![class];
        while let Some(next) = pending.pop() {
            for child in self.subclasses.get(&next).into_iter().flatten() {
                if seen.insert(*child) {
                    link.extend(lookup(child, followed));
                    pending.push(*child);
                }
            }
        }
        let methods: &[&str] = if attribute.is_empty() {
            &["__new__", "__init__"]
        } else {
            &[attribute]
        };
        for orphan in &self.orphans {
            followed.push(*orphan);
            link.open |= methods.iter().any(|method| {
                names.find_under(*orphan, method).is_some_and(|member| {
                    self.by_name.contains_key(&member)
                        || self.aliases.contains_key(&member)
                        || self.opaque.contains_key(&member)
                })
            });
        }
        link.defs.sort_unstable_by_key(|def| self.path_order(*def));
        link.defs.dedup();
        link
    }

    /// Attribute `attribute` of class `class`, as its method resolution order gives it; unknown
    /// where no workspace class of it defines the attribute (an instance's attribute, one set at
    /// run time, another module's class's).
    fn class_member(
        &self,
        class: &LinkId,
        attribute: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Link {
        if self.references {
            let order = self.reference_order(class, followed);
            return self
                .reference_method(&order, attribute, followed)
                .unwrap_or_default();
        }
        self.mro(class, hops, followed)
            .and_then(|order| self.lookup(&order, attribute, hops, followed))
            .unwrap_or(OPEN_LINK)
    }

    // Declared references use a visited breadth-first hierarchy walk. Alias limits
    // constrain a single name resolution, independently of inheritance depth.
    fn reference_bases(&self, class: &LinkId, followed: &mut Vec<LinkId>) -> Vec<LinkId> {
        followed.push(*class);
        self.supers
            .get(class)
            .into_iter()
            .flatten()
            .filter(|(_, (_, kind))| *kind == BASE)
            .filter_map(
                |(_, (target, _))| match self.class_of(target, 0, followed) {
                    Some(Mro::Workspace(base)) => Some(base),
                    _ => None,
                },
            )
            .collect()
    }

    fn reference_order(&self, class: &LinkId, followed: &mut Vec<LinkId>) -> Vec<LinkId> {
        let mut order = Vec::new();
        let mut seen = HashSet::new();
        let mut pending = VecDeque::from([*class]);
        while let Some(class) = pending.pop_front() {
            if !seen.insert(class) {
                continue;
            }
            let bases = self.reference_bases(&class, followed);
            order.push(class);
            pending.extend(bases);
        }
        order
    }

    fn reference_method(
        &self,
        order: &[LinkId],
        attribute: &str,
        followed: &mut Vec<LinkId>,
    ) -> Option<Link> {
        for class in order {
            let member = self.names.under(*class, attribute);
            followed.push(member);
            if let Some(defs) = self.by_name.get(&member) {
                let defs: Vec<_> = defs
                    .iter()
                    .filter(|(_, (_, flags))| flags & CLASS == 0)
                    .map(|(file, (local, _))| DefRef {
                        file: *file,
                        local: *local,
                    })
                    .collect();
                if !defs.is_empty() {
                    return Some(Link { defs, open: false });
                }
            }
        }
        None
    }

    fn reference_fq_class(&self, name: &LinkId, hops: u32, followed: &mut Vec<LinkId>) -> Option<LinkId> {
        if hops > MAX_HOPS {
            return None;
        }
        followed.push(*name);
        if let Some(entries) = self.by_name.get(name) {
            return entries
                .iter()
                .all(|(_, (_, flags))| flags & CLASS != 0)
                .then_some(*name);
        }
        let names = &*self.names;
        let module = names.parent(*name)?;
        let key = keyed(names, module, "<imported>", names.segment(*name));
        followed.push(key);
        self.aliases
            .get(&key)?
            .iter()
            .find_map(|(_, target)| self.reference_fq_class(target, hops + 1, followed))
    }

    fn reference_type(
        &self,
        module: LinkId,
        short: &str,
        hops: u32,
        followed: &mut Vec<LinkId>,
    ) -> Option<LinkId> {
        for kind in ["<imported>", "<class>"] {
            let key = keyed(&self.names, module, kind, short);
            followed.push(key);
            if let Some(aliases) = self.aliases.get(&key)
                && let Some(class) = aliases
                    .iter()
                    .find_map(|(_, target)| self.reference_fq_class(target, hops + 1, followed))
            {
                return Some(class);
            }
        }
        None
    }
}
