# rozsda

![](https://github.com/jozsefsallai/rozsda/raw/fő/logo.png)

Aren't you _fáradt_ from writing Rust programs in English? Do you like saying
"bazdmeg" a lot? Would you like to try something different, in an exotic and
funny-sounding language? Would you want to bring some Magyar touch to your
programs?

**rozsda** (Hungarian for _Rust_) is here to save your day, as it allows you to
write Rust programs in Hungarian, using Hungarian keywords, Hungarian function
names, Hungarian idioms.

This has been designed to be used as the official programming language to
develop the future Hungarian sovereign operating system.

You don't feel at ease using only Hungarian words? Don't worry! Hungarian Rust
is fully compatible with English-Rust, so you can mix both at your convenience.

> This repository is based on / forked from the original
> [jozsefsallai/rozsda](https://github.com/jozsefsallai/rozsda) project.
> Full credit for the original idea and implementation goes to
> [@jozsefsallai](https://github.com/jozsefsallai), built on the original
> French [rouille](https://github.com/bnjbvr/rouille) macro by
> [@bnjbvr](https://github.com/bnjbvr).

## Használat / Usage

Add the dependency:

```toml
[dependencies]
rozsda = "0.1.0"
```

Or from git:

```toml
[dependencies]
rozsda = { git = "https://github.com/jozsefsallai/rozsda" }
```

Then wrap your Hungarian Rust code with `rozsda::rozsda! { ... }`:

```rust
rozsda::rozsda! {
    függvény fő() {
        sorkiír!("Szia, világ!");
    }
}
```

You can also use multiple `rozsda!{}` blocks in the same file (useful for
keeping items separate and editor-friendly):

```rust
rozsda::rozsda! {
    használj std::collections::Hasítótábla mint Tábla;
}

rozsda::rozsda! {
    struktúra Pont { x: egész32, y: egész32 }

    kivitelezés Pont {
        függvény új(x: egész32, y: egész32) -> Önmaga {
            Önmaga { x, y }
        }
    }
}

rozsda::rozsda! {
    függvény fő() {
        legyen p = Pont::új(1, 2);
        sorkiír!("Pont: ({}, {})", p.x, p.y);
    }
}
```

### Attribute macro

The crate also exports `#[rozsdás]` as an attribute macro, but because Rust
parses attribute targets before expansion, it only works when the item is
already valid Rust syntax. For real Hungarian-keyword code, prefer
`rozsda::rozsda! { ... }`.

## Példa / Example

### trait and impl (aka jellemvonás és kivitelezés)

```rust
rozsda::rozsda! {
    használj std::collections::Hasítótábla mint Tábla;

    jellemvonás KulcsÉrték {
        függvény ír(&változó önmaga, kulcs: Zsinór, érték: Zsinór);
        függvény olvas(&önmaga, kulcs: Zsinór) -> Eredmény<Talán<&Zsinór>, Zsinór>;
    }

    struktúra Konkrét {
        tároló: Tábla<Zsinór, Zsinór>,
    }

    kivitelezés Konkrét {
        függvény új() -> Önmaga {
            Önmaga { tároló: Tábla::új() }
        }
    }

    kivitelezés KulcsÉrték ehhez Konkrét {
        függvény ír(&változó önmaga, kulcs: Zsinór, érték: Zsinór) {
            önmaga.tároló.beszúr(kulcs, érték);
        }
        függvény olvas(&önmaga, kulcs: Zsinór) -> Eredmény<Talán<&Zsinór>, Zsinór> {
            Jó(önmaga.tároló.megszerez(&kulcs))
        }
    }
}
```

### Generics, closures, iterators

```rust
rozsda::rozsda! {
    függvény alkalmaz<F>(x: egész32, f: F) -> egész32
    ahol
        F: Fn(egész32) -> egész32,
    {
        f(x)
    }

    függvény fő() {
        legyen számok: Vektor<egész32> = vek![1, 2, 3, 4, 5, 6];
        legyen páros_duplák: Vektor<egész32> = számok
            .iterál()
            .szűr(|x| *x % 2 == 0)
            .képez(|x| x * 2)
            .gyűjt();
        sorkiír!("{:?}", páros_duplák);

        legyen eredmény = alkalmaz(21, |x| x * 2);
        sorkiír!("{}", eredmény);
    }
}
```

### Support for regional languages

```rust
#[megenged(elérhetetlen_kód)]
függvény másodlagos() {
    bazdmeg!("óh ne"); // for the true Hungarian experience
    kurva_anyját!("mi a rák"); // for friends who want to be more articulate
    pánik!("hozz egy sört"); // in SFW contexts
}
```

### Other examples

See the [examples](./examples/src/main.rs) to get a rough sense of the whole
syntax. It's that egyszerű.

## VS Code snippets

This repo includes workspace VS Code snippets in
[`.vscode/rozsda.code-snippets`](./.vscode/rozsda.code-snippets) (Hungarian
keyword completions like `függvény`, `struktúra`, `egyeztet`, `minden`, etc.).
They are picked up automatically when you open the workspace in VS Code and can
be committed to git with the project.

## Supported keywords / aliases

The macro replaces Hungarian identifiers with Rust identifiers at token level.
Common highlights:

- Control flow: `ha`, `különben`, `egyeztet`, `minden`/`ehhez`, `ebben`, `amíg`, `ciklus`, `félbeszakít`, `folytat`, `visszatérít`/`vissza`
- Declarations: `függvény`, `legyen`, `változó`/`megváltoztatható`, `állandó`, `statikus`, `struktúra`, `felsorolás`, `jellemvonás`, `kivitelezés`, `típus`, `modul`, `használj`, `nyilvános`
- Core types/values: `Eredmény` (`Jó`/`Jaj`), `Talán` (`Néhány`/`Semennyi`/`Nincs`), `Zsinór`, `Vektor`/`vek!`, `Doboz`, `Tábla`-style mappings, `Igaz`/`Hamis`
- Primitives (fun aliases): `egész`/`egész32`, `nagyegész`/`egész64`, `kisegész`/`egész8`, `előjel_nélküli32`, `természetes`, `uméret`, `nagy_természetes`, `bájt`/`alsó_bájt`, `lebegő`/`lebegő64`, `lebegő32`, `logikai`, `karakter`, `szöveg`
- Common methods: `iterál`, `képez`, `szűr`, `gyűjt`, `hajtogat`, `klónoz`, `hossz`, `tol`, `kivesz`, `beszúr`, `megszerez`, `kibont`, `elvárom`, `szöveggé`

Unknown identifiers pass through unchanged, so normal Rust names still work.

## Hozzájárulások

First of all, _köszönöm szépen_ for considering participating to this joke, the
Hungarian government will thank you later! Feel free to throw in a few
identifiers here and there, and open a pull-request against the `fő` (Hungarian
for `main`) branch.

Please don't introduce swear words, though: we will not excuse your Hungarian.

## Other languages

- French (original): [rouille](https://github.com/bnjbvr/rouille)
- Dutch: [roest](https://github.com/jeroenhd/roest)
- German: [rost](https://github.com/michidk/rost)
- Polish: [rdza](https://github.com/phaux/rdza)
- Italian: [ruggine](https://github.com/DamianX/ruggine)

## Nagy köszönetek

- [@jozsefsallai](https://github.com/jozsefsallai) for creating the original [rozsda](https://github.com/jozsefsallai/rozsda).
- [@bnjbvr](https://github.com/bnjbvr) for making the original [rouille](https://github.com/bnjbvr/rouille) macro.

## Licensz

[DWTFYWBCSPL](./LICENSE) (based on [WTFPL](http://www.wtfpl.net/)).

You can do what the fuck you want to, but keep a reference to the original
source and original authors.
