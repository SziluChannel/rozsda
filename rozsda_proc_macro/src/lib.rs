use proc_macro::{Group, Ident, TokenStream, TokenTree};

fn replace_ident(ident: Ident) -> Option<TokenTree> {
    let ident_str = ident.to_string();

    let new_str = match ident_str.as_str() {
        // Core Result/Option
        "Jaj" => "Err",
        "Jó" => "Ok",
        "HibaEredmény" => "Err",
        "Rendben" => "Ok",
        "Talán" => "Option",
        "Opció" => "Option",
        "Néhány" => "Some",
        "Van" => "Some",
        "Semennyi" => "None",
        "Nincs" => "None",
        "Eredmény" => "Result",

        // Common std types/traits
        "Zsinór" => "String",
        "Szöveg" => "str",
        "szöveg" => "str",
        "Hasítótábla" => "HashMap",
        "Halmaz" => "HashSet",
        "Vektor" => "Vec",
        "vek" => "vec",
        "Doboz" => "Box",
        "Alapértelmezett" => "Default",
        "Hiba" => "Error",
        "Iterátor" => "Iterator",
        "BeIterátor" => "IntoIterator",
        "Ebből" => "From",
        "Ebbe" => "Into",
        "Klónozható" => "Clone",
        "Másolható" => "Copy",
        "Hibakeresés" => "Debug",
        "Megjelenít" => "Display",
        "RészlegesEgyezés" => "PartialEq",
        "Egyezés" => "Eq",
        "Rendezhető" => "Ord",
        "RészlegesRendezés" => "PartialOrd",

        // Primitive types (fun Hungarian aliases)
        "egész8" => "i8",
        "egész16" => "i16",
        "egész32" => "i32",
        "egész64" => "i64",
        "egész128" => "i128",
        "egész_méret" => "isize",
        "egész" => "i32",
        "nagyegész" => "i64",
        "kisegész" => "i8",

        "előjel_nélküli8" => "u8",
        "előjel_nélküli16" => "u16",
        "előjel_nélküli32" => "u32",
        "előjel_nélküli64" => "u64",
        "előjel_nélküli128" => "u128",
        "előjel_nélküli_méret" => "usize",
        "uméret" => "usize",
        "természetes" => "u32",
        "nagy_természetes" => "u64",
        "nagytetemény" => "u64",
        "bájt" => "u8",
        "alsó_bájt" => "u8",
        "alsóbájt" => "u8",

        "lebegő32" => "f32",
        "lebegő64" => "f64",
        "lebegő" => "f64",
        "kislebegő" => "f32",

        "logikai" => "bool",
        "karakter" => "char",

        // Keywords / control flow
        "Önmaga" => "Self",
        "önmaga" => "self",
        "Maga" => "Self",
        "maga" => "self",
        "sorkiír" => "println",
        "sorkiir" => "println",
        "nyomtat" => "print",
        "formáz" => "format",
        "hiba_keres" => "dbg",
        "félbeszakít" => "break",
        "folytat" => "continue",
        "aszinkron" => "async",
        "megvár" => "await",
        "ciklus" => "loop",
        "mozgat" => "move",
        "láda" => "crate",
        "elérhetetlen_kód" => "unreachable_code",
        "elérhetetlen" => "unreachable",
        "mint" => "as",
        "állandó" => "const",
        "jellemvonás" => "trait",
        "veszélyes" => "unsafe",
        "ebben" => "in",
        "ebből" => "from",
        "ebbe" => "into",
        "dinamikus" => "dyn",
        "kibont" => "unwrap",
        "kibont_vagy" => "unwrap_or",
        "kibont_vagy_másképp" => "unwrap_or_else",
        "elvárom" => "expect",
        "elvárom_hogy" => "expect",
        "alapértelmezett" => "default",
        "mint_referencia" => "as_ref",
        "bk" => "io",
        "külső" => "extern",
        "hamis" => "false",
        "igaz" => "true",
        "függvény" => "fn",
        "remek" => "super",
        "beszúr" => "insert",
        "beilleszt" => "insert",
        "megszerez" => "get",
        "eltávolít" => "remove",
        "tartalmaz" => "contains",
        "megenged" => "allow",
        "származtat" => "derive",
        "teszt" => "test",
        "figyelmen_kívül_hagy" => "ignore",
        "kell_pánikoljon" => "should_panic",
        "bazdmeg" | "kurva_anyját" | "pánik" => "panic",
        "modul" => "mod",
        "megváltoztatható" => "mut",
        "változó" => "mut",
        "új" => "new",
        "ahol" => "where",
        "minden" | "ehhez" => "for",
        "megszerez_vagy_beilleszt_ezzel" => "get_or_insert_with",
        "fő" => "main",
        "nyilvános" => "pub",
        "visszatérít" => "return",
        "vissza" => "return",
        "kivitelezés" => "impl",
        "referencia" => "ref",
        "egyeztet" => "match",
        "ha" => "if",
        "különben" => "else",
        "legyen" => "let",
        "statikus" => "static",
        "struktúra" => "struct",
        "amíg" => "while",
        "használj" => "use",
        "típus" => "type",
        "unió" => "union",
        "felsorolás" => "enum",

        // Common methods
        "klónoz" => "clone",
        "hossz" => "len",
        "üres_e" => "is_empty",
        "tol" => "push",
        "kivesz" => "pop",
        "iterál" => "iter",
        "iterál_változón" => "iter_mut",
        "bele_iter" => "into_iter",
        "képez" => "map",
        "szűr" => "filter",
        "szűr_képez" => "filter_map",
        "gyűjt" => "collect",
        "hajtogat" => "fold",
        "csökkent" => "reduce",
        "mindenre" => "for_each",
        "bármelyik" => "any",
        "mindegyik" => "all",
        "keres" => "find",
        "helye" => "position",
        "számold" => "count",
        "összeg" => "sum",
        "sorszámoz" => "enumerate",
        "cipzár" => "zip",
        "vesz" => "take",
        "kihagy" => "skip",
        "láncol" => "chain",
        "lapít" => "flatten",
        "fordított" => "rev",
        "rendez" => "sort",
        "szöveggé" => "to_string",
        "mint_szöveg" => "as_str",
        "sorok" => "lines",
        "darabol" => "split",
        "nyír" => "trim",
        "cserél" => "replace",
        "kezdődik" => "starts_with",
        "végződik" => "ends_with",

        // Test / utility macros/functions
        "állít" => "assert",
        "állít_egyenlő" => "assert_eq",
        "állít_nem_egyenlő" => "assert_ne",
        "teendő" => "todo",
        "nincs_megvalósítva" => "unimplemented",

        _ => &ident_str,
    };

    let new_ident = Ident::new(new_str, ident.span());
    Some(TokenTree::Ident(new_ident))
}

fn replace_tree(tok: TokenTree, out: &mut Vec<TokenTree>) {
    match tok {
        TokenTree::Group(group) => {
            let mut group_elem = Vec::new();
            replace_stream(group.stream(), &mut group_elem);
            let mut new_stream = TokenStream::new();
            new_stream.extend(group_elem);
            out.push(TokenTree::Group(Group::new(group.delimiter(), new_stream)));
        }
        TokenTree::Ident(ident) => {
            if let Some(ident) = replace_ident(ident) {
                out.push(ident);
            }
        }
        TokenTree::Punct(..) | TokenTree::Literal(..) => {
            out.push(tok);
        }
    }
}

fn replace_stream(ts: TokenStream, out: &mut Vec<TokenTree>) {
    for tok in ts {
        replace_tree(tok, out)
    }
}

/// Function-like form (backward compatible): `rozsda::rozsda! { ... }`
#[proc_macro]
pub fn rozsda(item: TokenStream) -> TokenStream {
    let mut returned = Vec::new();
    replace_stream(item, &mut returned);
    let mut out = TokenStream::new();
    out.extend(returned);
    out
}

/// Attribute form: annotate items/modules with `#[rozsda::rozsdás]` (or `use rozsda::rozsdás; #[rozsdás]`).
///
/// Translates Hungarian identifiers inside the annotated item to Rust identifiers.
/// Works on functions, structs, enums, traits, impls, modules, uses, etc.
#[proc_macro_attribute]
pub fn rozsdás(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut returned = Vec::new();
    replace_stream(item, &mut returned);
    let mut out = TokenStream::new();
    out.extend(returned);
    out
}
