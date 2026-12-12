rozsda::rozsda! {
    használj std::fmt::Debug;

    #[származtat(Hibakeresés, Klónozható, RészlegesEgyezés)]
    struktúra Dobozka<T> {
        érték: T,
    }

    kivitelezés<T> Dobozka<T> {
        függvény új(érték: T) -> Maga {
            Maga { érték }
        }

        függvény kap(&maga) -> &T {
            &maga.érték
        }

        függvény kibont_önmagát(maga) -> T {
            maga.érték
        }
    }

    jellemvonás Összegezhető {
        függvény összegez(&önmaga) -> egész32;
    }

    kivitelezés Összegezhető ehhez Dobozka<egész32> {
        függvény összegez(&önmaga) -> egész32 {
            *önmaga.kap()
        }
    }

    függvény alkalmaz<F>(x: egész32, f: F) -> egész32
    ahol
        F: Fn(egész32) -> egész32,
    {
        f(x)
    }

    függvény faktoriális(n: előjel_nélküli64) -> előjel_nélküli64 {
        ha n <= 1 {
            1
        } különben {
            n * faktoriális(n - 1)
        }
    }

    függvény biztonságos_osztás(a: egész32, b: egész32) -> Eredmény<egész32, Zsinór> {
        ha b == 0 {
            Jaj("nullával osztás".ebbe())
        } különben {
            Rendben(a / b)
        }
    }

    függvény fő() {
        legyen d: Dobozka<egész32> = Dobozka::új(21);
        legyen duplázott = alkalmaz(d.kibont_önmagát(), |x| x * 2);
        sorkiír!("dupla: {}", duplázott);

        legyen számok: Vektor<egész32> = vek![1, 2, 3, 4, 5, 6];
        legyen páros_duplák: Vektor<egész32> = számok
            .iterál()
            .szűr(|x| *x % 2 == 0)
            .képez(|x| x * 2)
            .gyűjt();
        sorkiír!("páros duplák: {:?}", páros_duplák);

        sorkiír!("5! = {}", faktoriális(5));
        sorkiír!("osztás: {:?}", biztonságos_osztás(10, 2));
        sorkiír!("hiba: {:?}", biztonságos_osztás(10, 0));

        legyen nevek: Vektor<Zsinór> = vek!["Anna".ebbe(), "Béla".ebbe(), "Cili".ebbe()];
        legyen nagybetűs: Vektor<Zsinór> = nevek.bele_iter().képez(|n| n).gyűjt();
        sorkiír!("nevek: {:?}", nagybetűs);

        legyen maybe: Talán<egész32> = Van(42);
        ha legyen Van(érték) = maybe {
            sorkiír!("megvan: {}", érték);
        }
    }
}
