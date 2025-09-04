use std::collections::{HashMap, HashSet};

use ecow::{EcoString, eco_format};
use itertools::Itertools;

use crate::{
    docvec,
    pretty::{Document, Documentable, break_, concat, join, line},
    scheme::{INDENT, expression::Expression},
};

/// A collection of Scheme import statements from Gleam imports and from
/// external functions, to be rendered into a Scheme module.
///
#[derive(Debug, Default)]
pub(crate) struct Imports<'a> {
    imports: HashMap<EcoString, Import<'a>>,
    exports: HashSet<EcoString>,
}

impl<'a> Imports<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_export(&mut self, export: EcoString) {
        let _ = self.exports.insert(export);
    }

    pub fn register_module(
        &mut self,
        path: EcoString,
        aliases: impl IntoIterator<Item = EcoString>,
        unqualified_imports: impl IntoIterator<Item = Member<'a>>,
    ) {
        let import = self
            .imports
            .entry(path.clone())
            .or_insert_with(|| Import::new(path.clone()));
        import.aliases.extend(aliases);
        import.unqualified.extend(unqualified_imports)
    }

    pub fn imports_into_expression(&self) -> Expression<'a> {
        Expression::Expression(
            vec![
                Expression::Str("import"),
                Expression::Str("(only (rnrs) define begin list vector < <= > >= = + - * /)"),
                Expression::Str("(pmatch)"),
            ]
            .into_iter()
            .chain(
                self.imports
                    .iter()
                    .flat_map(|(_, import)| Import::into_expression(import)),
            )
            .collect_vec(),
        )
    }

    pub fn exports_into_expression(&self) -> Expression<'a> {
        Expression::Expression(
            std::iter::once(Expression::Str("export"))
                .chain(
                    self.exports
                        .iter()
                        .map(|export| Expression::EcoString(export.clone())),
                )
                .collect_vec(),
        )
    }

    pub fn is_empty(&self) -> bool {
        self.imports.is_empty() && self.exports.is_empty()
    }
}

#[derive(Debug)]
struct Import<'a> {
    path: EcoString,
    aliases: HashSet<EcoString>,
    unqualified: Vec<Member<'a>>,
}

impl<'a> Import<'a> {
    fn new(path: EcoString) -> Self {
        Self {
            path,
            aliases: Default::default(),
            unqualified: Default::default(),
        }
    }

    pub fn into_expression(&self) -> Vec<Expression<'a>> {
        dbg!(&self.path);
        let name = self
            .path
            .strip_prefix("./")
            .unwrap()
            .strip_suffix(".sls")
            .unwrap()
            .replace("/", " ");
        let alias_imports = self
            .aliases
            .iter()
            .sorted()
            .map(|alias| {
                // docvec!["(import (prefix (", name.clone(), ") ", alias, "))", line()]
                Expression::Expression(vec![
                    Expression::Str("prefix"),
                    Expression::EcoString(eco_format!("({name})")),
                    Expression::EcoString(alias.clone()),
                ])
            })
            .collect_vec();
        if self.unqualified.is_empty() {
            alias_imports
        } else {
            todo!("Support unqualified imports");
            // let members = self.unqualified.into_iter().map(Member::into_doc);
            // let members = join(members, break_(",", ", "));
            // let members = docvec![
            //     docvec![break_("", " "), members].nest(INDENT),
            //     break_(",", " ")
            // ]
            // .group();
            // docvec![
            //     alias_imports,
            //     "import ",
            //     "{",
            //     members,
            //     "} from \"",
            //     path,
            //     r#"";"#,
            //     line()
            // ]
        }
    }
}

#[derive(Debug)]
pub struct Member<'a> {
    pub name: Document<'a>,
    pub alias: Option<Document<'a>>,
}

impl<'a> Member<'a> {
    fn into_doc(self) -> Document<'a> {
        match self.alias {
            None => self.name,
            Some(alias) => docvec![self.name, " as ", alias],
        }
    }
}

#[test]
fn into_doc() {
    let mut imports = Imports::new();
    imports.register_module("./gleam/empty".into(), [], []);
    imports.register_module(
        "./multiple/times".into(),
        ["wibble".into(), "wobble".into()],
        [],
    );
    imports.register_module("./multiple/times".into(), ["wubble".into()], []);
    imports.register_module(
        "./multiple/times".into(),
        [],
        [Member {
            name: "one".to_doc(),
            alias: None,
        }],
    );

    imports.register_module(
        "./other".into(),
        [],
        [
            Member {
                name: "one".to_doc(),
                alias: None,
            },
            Member {
                name: "one".to_doc(),
                alias: Some("onee".to_doc()),
            },
            Member {
                name: "two".to_doc(),
                alias: Some("twoo".to_doc()),
            },
        ],
    );

    imports.register_module(
        "./other".into(),
        [],
        [
            Member {
                name: "three".to_doc(),
                alias: None,
            },
            Member {
                name: "four".to_doc(),
                alias: None,
            },
        ],
    );

    imports.register_module(
        "./zzz".into(),
        [],
        [
            Member {
                name: "one".to_doc(),
                alias: None,
            },
            Member {
                name: "two".to_doc(),
                alias: None,
            },
        ],
    );

    // TODO: Readd this
    //     assert_eq!(
    //         line()
    //             .append(imports.into_expression())
    //             .to_pretty_string(40),
    //         r#"
    // import * as wibble from "./multiple/times";
    // import * as wobble from "./multiple/times";
    // import * as wubble from "./multiple/times";
    // import { one } from "./multiple/times";
    // import {
    //   one,
    //   one as onee,
    //   two as twoo,
    //   three,
    //   four,
    // } from "./other";
    // import { one, two } from "./zzz";
    // "#
    //         .to_string()
    //     );
}
