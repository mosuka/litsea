//! Adding sentences with abbreviations that a treebank has rarely or never.
//!
//! A model trained on lines of several sentences (`corpus join`) cuts a
//! period before a space unless the corpus shows that the word before it is
//! an abbreviation (issue #501). Treebanks have `Mr.` and `Dr.`, but `Prof.`
//! rarely or never. For each abbreviation, sentences with a frequent one
//! before a name (`Mr. Smith`) are copied with both replaced (`Prof. Jones`).
//!
//! A model sees three characters before the period, so these copies alone
//! teach it to leave the period of `It was made of. She` in its word as
//! well. As many sentences are therefore added that end after a word like the
//! abbreviation (`of`, `proof`), with another sentence after them. An
//! abbreviation whose last three letters are those of common words cannot be
//! told from them and is not in the tables: `Mlle.` (`belle.`), `Srta.`
//! (`puerta.`, `aberta.`), `Sres.` (`tres.`), `dra.` (`pedra.`), `стр.`
//! (`министр.`), `тел.` (`хотел.`), `franz.` (`Bilanz.`), `gest.` (`fest.`),
//! `col.` (`protocol.`). Neither is one that is a word itself: `cap.` ("head"
//! in Romanian).
//! One that is more frequent than such words is in the tables all the same,
//! and the words keep their period too: `руб.` (`груб.`), `пос.` (`эпос.`).
//!
//! The sentences of `short_names` teach a model to cut the period after a short
//! capitalized word that no table has. The abbreviations of the Wikipedia that
//! kept theirs less often with these sentences are in the tables for that reason,
//! such as `Av.` in Spanish, `Co.` in Portuguese, `Fa.` in German and `Bp.` in
//! Indonesian. `Vol.` is added before numbers only: before names, it taught
//! Spanish and Portuguese models to keep the period of `Sol.` (issue #536).
//!
//! Before the period of a small letter (`с.`) the three characters include
//! the end of the word before it. So the sentences copied for it are ones
//! that have a word there, and not a number (`1990 г.`). `n. Chr.` (AD) and
//! `v. Chr.` (BC) are the exception. They follow a year, so they are put into
//! sentences that have one, and as many sentences end after a number and a unit
//! of one letter (`28 m.`).
//!
//! German writes a period after an ordinal as well (`am 3. Oktober`), which is
//! a word of the table like the others. The sentences that end after a word
//! like it are those with a longer number (`1990.`).

use std::collections::{BTreeMap, HashSet};

use litsea::Upos;

use super::random::Random;
use super::{Line, Token};

/// Abbreviations that stand at the same places of a sentence.
#[derive(Debug)]
pub(super) struct Group {
    /// The frequent ones, which the copied sentences have. If there are none, the
    /// copied sentences are those that have what follows the abbreviation, which is
    /// put before it: `con Anna` becomes `con M. Anna`.
    frequent: &'static [&'static str],
    /// The ones to add.
    add: &'static [&'static str],
    /// Which of `add` to leave out, since they are also something else.
    except: &'static [&'static str],
    next: Next,
    tag: Upos,
}

/// What follows an abbreviation in the sentences to add.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// A name.
    Name,
    /// A name, or in every other sentence a number in brackets (`(d. 1923)`).
    NameOrNumber,
    /// A number, in every other sentence in brackets.
    Number,
    /// Always this name. Both of them are put after a year: `1990 wurde` becomes
    /// `1990 n. Chr. wurde`. The sentences stay whole, and need no frequent
    /// abbreviation.
    AfterYear(&'static str),
    /// A word in lower case or a mark. The abbreviation is put after a word of this
    /// kind, with the given word between them if there is one: `pane e` becomes
    /// `pane ecc. e`, or `pane ad es. e`. The sentences stay whole but for every
    /// fifth, which ends there, and need no frequent abbreviation. One in four has
    /// a comma after the abbreviation, and one in five without a word between has
    /// brackets around both. The word between can also be an opening bracket:
    /// `pane (es. e`.
    Word(After, Option<(&'static str, Upos)>),
}

/// The kind of word that an abbreviation is put after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    /// A noun or an adjective.
    Noun,
    /// A name.
    Name,
    /// An article.
    Article,
    /// A year or a century, in digits or in Roman numerals.
    Year,
}

const INITIALS: &[&str] = &[
    "A.", "B.", "C.", "D.", "E.", "F.", "G.", "H.", "I.", "J.", "K.", "L.", "M.", "N.", "O.", "P.",
    "Q.", "R.", "S.", "T.", "U.", "V.", "W.", "X.", "Y.", "Z.",
];

/// The letters that Romanian names start with.
const ROMANIAN_INITIALS: &[&str] = &[
    "A.", "B.", "C.", "D.", "E.", "F.", "G.", "H.", "I.", "J.", "K.", "L.", "M.", "N.", "O.", "P.",
    "R.", "S.", "Ș.", "T.", "Ț.", "U.", "V.", "W.", "Z.",
];

/// The letters that Russian names start with.
const RUSSIAN_INITIALS: &[&str] = &[
    "А.", "Б.", "В.", "Г.", "Д.", "Е.", "Ж.", "З.", "И.", "К.", "Л.", "М.", "Н.", "О.", "П.", "Р.",
    "С.", "Т.", "У.", "Ф.", "Х.", "Ц.", "Ч.", "Ш.", "Э.", "Ю.", "Я.",
];

/// The days of a month, which cover the centuries.
const ORDINALS: &[&str] = &[
    "1.", "2.", "3.", "4.", "5.", "6.", "7.", "8.", "9.", "10.", "11.", "12.", "13.", "14.", "15.",
    "16.", "17.", "18.", "19.", "20.", "21.", "22.", "23.", "24.", "25.", "26.", "27.", "28.",
    "29.", "30.", "31.",
];

/// The abbreviations that UD German-GSD often has before a name.
const GERMAN_TITLES: &[&str] = &["Dr.", "St."];

pub(super) const ENGLISH: &[Group] = &[
    Group {
        frequent: &["Dr.", "Mr."],
        add: &[
            "Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "Capt.", "Sgt.", "Gen.", "Sen.", "Rep.", "Rev.",
            "Lt.", "Col.", "Maj.", "Gov.", "Hon.", "Inc.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: INITIALS,
        add: INITIALS,
        // Also ends sentences ("So did I.").
        except: &["I."],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: &["a.m.", "p.m."],
        add: &["a.m.", "p.m."],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &["Dr.", "Mr."],
        add: &["Mar."],
        except: &[],
        next: Next::Number,
        tag: Upos::PROPN,
    },
];

pub(super) const FRENCH: &[Group] = &[
    Group {
        frequent: &["Dr.", "M."],
        add: &["M.", "Mme.", "MM.", "Dr.", "Pr."],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: INITIALS,
        add: INITIALS,
        // The title above.
        except: &["M."],
        next: Next::Name,
        tag: Upos::PROPN,
    },
];

pub(super) const SPANISH: &[Group] = &[
    Group {
        frequent: &["Dr.", "Sr."],
        add: &[
            "Sr.", "Sra.", "Dr.", "Dra.", "Dña.", "Prof.", "Lic.", "Ing.", "Av.", "Mr.", "Ms.",
            "Bs.", "Co.", "Mrs.", "Cap.", "Fr.", "Lt.", "Sgt.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &["Dr.", "Sr."],
        add: &["Vol."],
        except: &[],
        next: Next::Number,
        tag: Upos::NOUN,
    },
];

pub(super) const PORTUGUESE: &[Group] = &[
    Group {
        frequent: &["Dr.", "Sr."],
        add: &[
            "Sr.", "Sra.", "Srs.", "Dr.", "Dra.", "Prof.", "Profa.", "Eng.", "Exmo.", "Dep.",
            "Sen.", "Gov.", "Gen.", "Cel.", "Cap.", "Des.", "Min.", "Pe.", "sr.", "sra.", "srs.",
            "dr.", "prof.", "Mr.", "Av.", "Co.", "séc.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &["Dr.", "Sr."],
        add: &["Vol.", "vol."],
        except: &[],
        next: Next::Number,
        tag: Upos::NOUN,
    },
    Group {
        frequent: INITIALS,
        add: INITIALS,
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
];

/// Places, addresses, titles and currencies. `им.` is not in the table: it is
/// also a pronoun, which ends sentences (`им.`, "to them").
pub(super) const RUSSIAN: &[Group] = &[
    Group {
        // `г.` stands after a word in too few sentences: most have a year.
        frequent: RUSSIAN_INITIALS,
        add: &["г.", "о.", "р.", "с."],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &["г."],
        add: &[
            "ул.",
            "пр.",
            "просп.",
            "пл.",
            "наб.",
            "пос.",
            "обл.",
            "ст.",
            "оз.",
            "проф.",
            "Проф.",
            "акад.",
            "доц.",
            "инж.",
            "гр.",
            "св.",
            "Св.",
            "руб.",
            "долл.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
];

/// `Art.` and `Jan.` are not in the table: `Art` is also a noun and `Jan` a
/// name, which end sentences.
///
/// Only five sentences of the training data have an ordinal before a
/// capitalized word, since the treebank cuts most of them in two, so the ones
/// added with an ordinal are all copies of these.
///
/// With sentences that end after a unit of one letter (`700 m.`), a model cut
/// the period of `200 v. Chr.`, which is far more frequent.
pub(super) const GERMAN: &[Group] = &[
    Group {
        frequent: ORDINALS,
        add: ORDINALS,
        except: &[],
        next: Next::Name,
        tag: Upos::ADJ,
    },
    Group {
        frequent: INITIALS,
        add: INITIALS,
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &[
            "II.", "III.", "IV.", "VI.", "VII.", "VIII.", "IX.", "XI.", "XII.", "XIII.", "XIV.",
            "XV.", "XVI.", "XVII.", "XVIII.", "XIX.", "XX.", "St.", "Chr.", "Prof.", "Jr.", "Sr.",
            "Mrs.", "Ms.", "Lt.", "Joh.", "Th.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &[
            "Dr.", "Dipl.", "Ing.", "Hr.", "Fr.", "Nr.", "Abs.", "Abb.", "Bd.", "Kap.", "Aufl.",
            "Hrsg.", "Str.", "Tel.", "Mio.", "Mrd.", "Std.", "Jh.", "Jhs.", "Feb.", "Aug.",
            "Sept.", "Okt.", "Nov.", "Dez.", "op.", "No.", "Sg.", "Fa.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &["Vol.", "Jan.", "Az."],
        except: &[],
        next: Next::Number,
        tag: Upos::NOUN,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &["ca.", "Ca.", "evtl.", "ggf.", "bspw.", "insb.", "rd.", "usw.", "max."],
        except: &[],
        next: Next::Name,
        tag: Upos::ADV,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &["sog.", "ehem.", "Hl.", "hl.", "dt.", "engl.", "lat.", "griech.", "jap."],
        except: &[],
        next: Next::Name,
        tag: Upos::ADJ,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &[
            "z.", "u.", "a.", "d.", "v.", "e.", "s.", "i.", "o.", "bzgl.", "inkl.", "zzgl.", "vs.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::ADP,
    },
    // `n. Chr.` (AD) is not in the training data. With `n.` between words and
    // names, POS models of eight seeds left its period in 79 of 109 places of
    // the Wikipedia on average, and in 53 with 600 short names. `v.` is in both
    // groups: with only `n.` after years, one of the models cut its period in a
    // third of the places before `Chr.` (issue #536).
    Group {
        frequent: &[],
        add: &["n.", "v."],
        except: &[],
        next: Next::AfterYear("Chr."),
        tag: Upos::ADP,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &["bzw."],
        except: &[],
        next: Next::Name,
        tag: Upos::CCONJ,
    },
    Group {
        frequent: GERMAN_TITLES,
        add: &["vgl.", "geb."],
        except: &[],
        next: Next::Name,
        tag: Upos::VERB,
    },
];

pub(super) const VIETNAMESE: &[Group] = &[Group {
    frequent: &["TP.", "tp."],
    add: &["TS.", "ThS.", "GS.", "PGS.", "BS.", "KS.", "LS."],
    except: &[],
    next: Next::Name,
    tag: Upos::NOUN,
}];

/// Titles, words of addresses and names of companies. `PT` has no period in the
/// treebanks, where `Tbk` has none either.
pub(super) const INDONESIAN: &[Group] = &[
    Group {
        frequent: &["Dr.", "Drs.", "Prof.", "Mr."],
        add: &[
            "Dr.", "Dra.", "Drs.", "Prof.", "Ir.", "Mr.", "Mrs.", "Ny.", "Tn.", "Nn.", "Hj.",
            "KH.", "Pdt.", "St.", "Mgr.", "Kol.", "Jend.", "Moh.", "RM.", "Jl.", "Kab.", "Kec.",
            "No.", "PT.", "Inc.", "Ltd.", "Co.", "Jr.", "Sr.", "Bros.", "Bp.", "Bpk.", "Dg.",
            "Kel.", "Tk.", "Ch.", "Fr.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: INITIALS,
        add: INITIALS,
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: INITIALS,
        add: &["A.S.", "K.H.", "S.H.", "J.K.", "M.A.", "B.J.", "D.C.", "U.S.", "F.C.", "R.A."],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: &["Dr.", "Drs.", "Prof.", "Mr."],
        add: &["Vol."],
        except: &[],
        next: Next::Number,
        tag: Upos::PROPN,
    },
];

/// The titles that UD Turkish-BOUN has before a name.
const TURKISH_TITLES: &[&str] = &["Dr.", "Prof."];

/// Turkish writes a period after an ordinal (`19. yüzyıl`), also a Roman one
/// (`II. Mehmed`). UD Turkish-BOUN tags both as numbers, and has them mostly
/// before a word in lower case.
pub(super) const TURKISH: &[Group] = &[
    Group {
        frequent: TURKISH_TITLES,
        add: ORDINALS,
        except: &[],
        next: Next::Name,
        tag: Upos::NUM,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &[
            "I.", "II.", "III.", "IV.", "V.", "VI.", "VII.", "VIII.", "IX.", "X.", "XI.", "XII.",
            "XIII.", "XIV.", "XV.", "XVI.", "XVII.", "XVIII.", "XIX.", "XX.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NUM,
    },
    Group {
        frequent: INITIALS,
        add: &[
            "A.", "B.", "C.", "Ç.", "D.", "E.", "F.", "G.", "H.", "İ.", "J.", "K.", "L.", "M.",
            "N.", "O.", "Ö.", "P.", "R.", "S.", "Ş.", "T.", "U.", "Ü.", "W.", "Y.", "Z.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &[
            "Dr.", "Prof.", "Doç.", "Yrd.", "Av.", "Öğr.", "Gör.", "Uzm.", "Hz.", "Sn.", "Müh.",
            "Org.", "Alb.", "Mah.", "Cad.", "Sok.", "Üniv.", "San.", "Tic.", "Şti.", "vb.", "vs.",
            "vd.", "yy.", "m.", "km.", "cm.", "mm.", "kg.", "gr.", "sn.", "dk.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &[
            "St.", "Mr.", "Mrs.", "Inc.", "Ltd.", "Co.", "Jr.", "Sr.", "Bros.", "A.Ş.", "T.C.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &["d.", "ö.", "s.", "No.", "Op.", "M.Ö.", "M.S.", "İ.Ö.", "İ.S."],
        except: &[],
        next: Next::NameOrNumber,
        tag: Upos::NOUN,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &["örn.", "Örn."],
        except: &[],
        next: Next::Name,
        tag: Upos::ADV,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &["bkz.", "Bkz."],
        except: &[],
        next: Next::Name,
        tag: Upos::VERB,
    },
    Group {
        frequent: TURKISH_TITLES,
        add: &["İng.", "Alm.", "Fr.", "Ar.", "Lat.", "Yun."],
        except: &[],
        next: Next::Name,
        tag: Upos::ADJ,
    },
];

/// The titles that UD Romanian-RRT and UD Romanian-SiMoNERo have before names.
const ROMANIAN_TITLES: &[&str] = &["Dr.", "dr.", "Prof."];

/// The abbreviations of Romanian (issue #466). The treebanks tag most of theirs
/// as nouns, the initials of names too.
pub(super) const ROMANIAN: &[Group] = &[
    Group {
        frequent: ROMANIAN_TITLES,
        add: &[
            "Dr.", "dr.", "Prof.", "prof.", "dl.", "dna.", "ing.", "Ing.", "univ.", "conf.",
            "acad.", "Gen.", "lt.", "cpt.", "mr.", "av.", "Sf.", "sf.", "Gh.", "Al.", "Șt.", "Th.",
            "Em.", "Mr.", "St.", "str.", "bd.", "jud.", "com.", "î.Hr.", "d.Hr.", "î.e.n.", "e.n.",
            "S.U.A.", "ș.a.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: ROMANIAN_INITIALS,
        add: ROMANIAN_INITIALS,
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: ROMANIAN_TITLES,
        add: &[
            "sec.", "cca.", "vol.", "pag.", "ed.", "Ed.", "cf.", "mil.", "alin.", "max.", "lat.",
            "germ.", "engl.", "fr.", "op.",
        ],
        except: &[],
        next: Next::NameOrNumber,
        tag: Upos::NOUN,
    },
];

/// The titles that the Dutch treebanks have before a name.
const DUTCH_TITLES: &[&str] = &["mr.", "dr.", "drs.", "prof.", "St.", "Dr.", "Mr."];

/// The abbreviations of Dutch (issue #432). The treebanks have the initials of
/// names. Those that stand before a number, such as the names of months, are
/// put nowhere else: before a name, they would teach that a period stays with
/// the words that end like them (`concept.` and `sept.`).
pub(super) const DUTCH: &[Group] = &[
    Group {
        frequent: DUTCH_TITLES,
        add: &[
            "dr.",
            "drs.",
            "mr.",
            "ir.",
            "prof.",
            "ds.",
            "jhr.",
            "mevr.",
            "mgr.",
            "dhr.",
            "Dr.",
            "Drs.",
            "Mr.",
            "Ir.",
            "Prof.",
            "Ds.",
            "Jhr.",
            "Mevr.",
            "Mgr.",
            "St.",
            "Kon.",
            "Ned.",
            "Chr.",
            "Ph.",
            "Th.",
            "Joh.",
            "Wm.",
            "Inc.",
            "Ltd.",
            "Jr.",
            "Sr.",
            "Jansz.",
            "Pietersz.",
            "Cornelisz.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: DUTCH_TITLES,
        add: &[
            "ca.", "nr.", "blz.", "p.", "art.", "geb.", "afb.", "max.", "min.", "ong.", "plm.",
            "gem.", "Nr.", "No.", "Art.", "jan.", "feb.", "aug.", "sept.", "okt.", "nov.", "dec.",
        ],
        except: &[],
        next: Next::Number,
        tag: Upos::X,
    },
    Group {
        frequent: DUTCH_TITLES,
        add: &[
            "vgl.", "cf.", "incl.", "excl.", "v.", "o.a.", "bijv.", "bv.", "zgn.", "zg.", "nl.",
            "evt.", "vnl.", "mln.", "mld.", "inw.", "jl.", "jr.", "sr.", "vs.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::X,
    },
];

/// The abbreviations of Italian (issue #446). The treebanks have 63 words with a
/// period in all, so the abbreviations stand before the names, the numbers and
/// the other words of the corpus.
pub(super) const ITALIAN: &[Group] = &[
    Group {
        frequent: &[],
        add: INITIALS,
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: &[],
        add: &[
            "sig.", "Sig.", "sig.ra", "Sig.ra", "sigg.", "dott.", "Dott.", "dott.ssa", "Dott.ssa",
            "dr.", "Dr.", "prof.", "Prof.", "prof.ssa", "Prof.ssa", "avv.", "Avv.", "ing.", "Ing.",
            "on.", "On.", "sen.", "Sen.", "mons.", "Mons.", "gen.", "Gen.", "col.", "Col.", "cap.",
            "Cap.", "ten.", "mar.", "card.", "Card.", "Mr.", "Mrs.", "arch.", "Arch.", "geom.",
            "rag.", "cav.",
        ],
        except: &[],
        next: Next::Name,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["SS."],
        except: &[],
        next: Next::Name,
        tag: Upos::ADJ,
    },
    Group {
        frequent: &[],
        add: &["St."],
        except: &[],
        next: Next::Name,
        tag: Upos::PROPN,
    },
    Group {
        frequent: &[],
        add: &[
            "n.", "N.", "nn.", "nr.", "art.", "artt.", "Art.", "pag.", "pagg.", "pp.", "p.",
            "cap.", "vol.", "voll.", "Vol.", "sec.", "fig.", "Fig.", "tav.", "c.", "op.", "No.",
            "ed.", "v.", "vv.",
        ],
        except: &[],
        next: Next::Number,
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["ca."],
        except: &[],
        next: Next::Number,
        tag: Upos::ADV,
    },
    Group {
        frequent: &[],
        add: &["cfr."],
        except: &[],
        next: Next::Number,
        tag: Upos::VERB,
    },
    Group {
        frequent: &[],
        add: &["ecc.", "etc.", "s.l.m.", "ca."],
        except: &[],
        next: Next::Word(After::Noun, None),
        tag: Upos::ADV,
    },
    Group {
        frequent: &[],
        add: &["lat.", "lett.", "sec.", "c.p.", "c.c.", "d.lgs.", "D.Lgs.", "D.L.", "D.P.R."],
        except: &[],
        next: Next::Word(After::Noun, None),
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["U.S.A."],
        except: &[],
        next: Next::Word(After::Noun, None),
        tag: Upos::PROPN,
    },
    Group {
        frequent: &[],
        add: &["u.s.", "max.", "min."],
        except: &[],
        next: Next::Word(After::Noun, None),
        tag: Upos::ADJ,
    },
    Group {
        frequent: &[],
        add: &["es."],
        except: &[],
        next: Next::Word(After::Noun, Some(("ad", Upos::ADP))),
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["es."],
        except: &[],
        next: Next::Word(After::Noun, Some(("per", Upos::ADP))),
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["es.", "trad."],
        except: &[],
        next: Next::Word(After::Noun, Some(("(", Upos::PUNCT))),
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["S.p.A.", "s.p.a.", "S.r.l.", "s.r.l."],
        except: &[],
        next: Next::Word(After::Name, None),
        tag: Upos::NOUN,
    },
    Group {
        frequent: &[],
        add: &["Inc.", "Jr.", "Bros."],
        except: &[],
        next: Next::Word(After::Name, None),
        tag: Upos::PROPN,
    },
    Group {
        frequent: &[],
        add: &["al."],
        except: &[],
        next: Next::Word(After::Name, Some(("et", Upos::CCONJ))),
        tag: Upos::PRON,
    },
    Group {
        frequent: &[],
        add: &["cd.", "c.d."],
        except: &[],
        next: Next::Word(After::Article, None),
        tag: Upos::ADJ,
    },
    Group {
        frequent: &[],
        add: &["a.C.", "d.C."],
        except: &[],
        next: Next::Word(After::Year, None),
        tag: Upos::ADJ,
    },
];

/// Whether a word is one of the abbreviations to add, without its period.
pub(super) fn has_stem(groups: &[Group], word: &str) -> bool {
    groups
        .iter()
        .flat_map(|group| group.add)
        .any(|abbreviation| abbreviation.strip_suffix('.') == Some(word))
}

/// The place of a word: its line and its index there.
pub(super) type Place = (usize, usize);

/// Makes the sentences to add to a corpus from its own ones.
///
/// # Arguments
/// * `lines` - The corpus.
/// * `groups` - The abbreviations.
/// * `copies` - How many sentences to add with each abbreviation, every other
///   one from the abbreviation on. As many end after a word like it, if the
///   corpus has one.
/// * `tagged` - Whether the words of the corpus have tags.
/// * `random` - Makes the choices, which do not depend on the tags.
///
/// # Returns
/// The sentences to add.
///
/// # Errors
/// Returns a message if the corpus lacks what the sentences are made of.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    groups: &[Group],
    copies: usize,
    tagged: bool,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let names = places(lines, is_name);
    // Sentences that end with a period, and those that start with a capital
    // letter too.
    let ends: Vec<usize> = (0..lines.len())
        .filter(|&n| lines[n].len() > 1 && lines[n].last().is_some_and(|token| token.word == "."))
        .collect();
    let starts: Vec<usize> =
        ends.iter().copied().filter(|&n| is_capitalized(&lines[n][0].word)).collect();
    if starts.is_empty() {
        return Err("no sentence starts with a capital letter and ends with a period".to_string());
    }
    if names.is_empty() {
        return Err("no sentence has a name after a word in lower case".to_string());
    }
    let has_numbers = groups
        .iter()
        .any(|group| matches!(group.next, Next::NameOrNumber | Next::Number));
    let numbers = if has_numbers {
        places(lines, |line, index| is_integer(&line[index].word))
    } else {
        Vec::new()
    };
    if numbers.is_empty() && has_numbers {
        return Err("no sentence has a number".to_string());
    }

    // Some texts have the abbreviations without their periods (`PGS`), and one
    // of a small letter can be a word as well (`с`, "with"). To cut the period
    // after one of these would teach the opposite. A capital letter alone is
    // no stem here: `I` ends sentences.
    let stems: HashSet<&str> = groups
        .iter()
        .flat_map(|group| group.frequent.iter().chain(group.add))
        .filter_map(|word| word.strip_suffix('.'))
        .filter(|stem| stem.chars().count() > 1 || stem.ends_with(char::is_lowercase))
        .collect();

    let mut added = Vec::new();
    for group in groups {
        let frequent = places(lines, |line, index| match group.next {
            Next::AfterYear(_) => is_year_before_word(line, index),
            Next::Word(after, _) => is_before_small_word(line, index) && after.holds(line, index),
            Next::Number if group.frequent.is_empty() => {
                index > 0 && is_integer(&line[index].word) && line[index - 1].is_whitespace()
            }
            _ if group.frequent.is_empty() => is_name(line, index),
            _ => group.frequent.contains(&&*line[index].word) && is_before_capitalized(line, index),
        });
        if frequent.is_empty() {
            return Err(match group.next {
                Next::AfterYear(_) => "no sentence has a year before a word".to_string(),
                Next::Word(after, _) => {
                    format!("no sentence has {} before a word in lower case", after.name())
                }
                Next::Number if group.frequent.is_empty() => {
                    "no sentence has a number after a space".to_string()
                }
                _ => format!("no sentence has {} before a name", group.frequent.join(" or ")),
            });
        }
        let after_words: Vec<Place> = frequent
            .iter()
            .copied()
            .filter(|&(line, index)| index > 1 && is_letters(&lines[line][index - 2].word))
            .collect();
        for abbreviation in group.add.iter().filter(|word| !group.except.contains(word)) {
            let is_small_letter =
                abbreviation.chars().count() == 2 && abbreviation.starts_with(char::is_lowercase);
            let is_after_year = matches!(group.next, Next::AfterYear(_));
            let is_after_word = is_after_year || matches!(group.next, Next::Word(..));
            let from = if is_small_letter && !is_after_word { &after_words } else { &frequent };
            if from.is_empty() {
                return Err(match group.frequent {
                    [] => "no sentence has a number after a word".to_string(),
                    frequent => {
                        format!(
                            "no sentence has {} between a word and a name",
                            frequent.join(" or ")
                        )
                    }
                });
            }
            for copy in 0..copies {
                let &(line, index) = random.choice(from);
                if let Next::Word(_, between) = group.next {
                    let word = Token::new(*abbreviation, tagged.then_some(group.tag));
                    let between =
                        between.map(|(word, tag)| Token::new(word, tagged.then_some(tag)));
                    added.push(after_word(&lines[line], index, between, word, copy));
                    continue;
                }
                if let Next::AfterYear(name) = group.next {
                    let mut tokens = lines[line].clone();
                    let space = tokens[index + 1].clone();
                    let words = [
                        Token::new(*abbreviation, tagged.then_some(group.tag)),
                        space.clone(),
                        Token::new(name, tagged.then_some(Upos::PROPN)),
                        space,
                    ];
                    tokens.splice(index + 2..index + 2, words);
                    added.push(tokens);
                    continue;
                }
                let in_brackets = group.next != Next::Name && copy % 2 == 1;
                let is_number = in_brackets || group.next == Next::Number;
                let next = if is_number { &numbers } else { &names };
                let &(next_line, next) = random.choice(next);
                let mut tokens = lines[line].clone();
                if group.frequent.is_empty() {
                    // The abbreviation goes before the name or the number.
                    let word = tokens[index].clone();
                    tokens.splice(index..index, [word, tokens[index - 1].clone()]);
                }
                tokens[index] = Token::new(*abbreviation, tagged.then_some(group.tag));
                tokens[index + 2] = lines[next_line][next].clone();
                if copy % 2 == 1 {
                    tokens.drain(..index);
                }
                if in_brackets {
                    tokens.insert(0, Token::new("(", tagged.then_some(Upos::PUNCT)));
                }
                added.push(tokens);
            }

            let mut alike: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
            for (line, index) in places(lines, |line, index| {
                index > 0
                    && line.get(index + 1).is_some_and(Token::is_whitespace)
                    && !stems.contains(&*line[index].word)
                    && if is_after_year {
                        is_unit_after_number(line, index)
                    } else {
                        is_like(&line[index].word, abbreviation)
                    }
            }) {
                alike.entry(&lines[line][index].word).or_default().push((line, index));
            }
            let words: Vec<&str> = alike.keys().copied().collect();
            for _ in 0..if words.is_empty() { 0 } else { copies } {
                let word = *random.choice(&words);
                let &(line, index) = random.choice(&alike[word]);
                let period = lines[*random.choice(&ends)].last().expect("a period");
                let next = &lines[*random.choice(&starts)];
                let mut tokens = lines[line][..=index].to_vec();
                tokens.extend([period.clone(), lines[line][index + 1].clone()]);
                tokens.extend_from_slice(next);
                added.push(tokens);
            }
        }
    }
    Ok(added)
}

/// Puts an abbreviation after a word of a sentence.
///
/// # Arguments
/// * `line` - The sentence.
/// * `index` - Where the word is, which has a space after it.
/// * `between` - A word to put between the two.
/// * `abbreviation` - The abbreviation.
/// * `copy` - The number of the copy, which decides on what follows.
fn after_word<'a>(
    line: &Line<'a>,
    index: usize,
    between: Option<Token<'a>>,
    abbreviation: Token<'a>,
    copy: usize,
) -> Line<'a> {
    let mark = |mark: &'static str| Token::new(mark, abbreviation.tag.map(|_| Upos::PUNCT));
    let space = &line[index + 1];
    let mut tokens = line[..index].to_vec();
    let has_brackets = copy % 5 == 4 && between.is_none();
    if has_brackets {
        tokens.push(mark("("));
    }
    tokens.extend([line[index].clone(), space.clone()]);
    if let Some(between) = between {
        let is_bracket = between.word == "(";
        tokens.push(between);
        if !is_bracket {
            tokens.push(space.clone());
        }
    }
    tokens.push(abbreviation.clone());
    if copy % 5 == 3 {
        return tokens;
    }
    if has_brackets {
        tokens.push(mark(")"));
    } else if copy % 4 == 1 {
        tokens.push(mark(","));
    }
    tokens.extend_from_slice(&line[index + 1..]);
    tokens
}

/// Puts the added sentences at random places of a corpus, whose own lines
/// stay in the same order. Training reads the corpus in order and averages
/// the weights over it, so most of what a block at the end teaches would be
/// averaged away.
pub(super) fn spread<'a>(
    lines: Vec<Line<'a>>,
    added: Vec<Line<'a>>,
    random: &mut Random,
) -> Vec<Line<'a>> {
    let mut places: Vec<usize> = added.iter().map(|_| random.below(lines.len() + 1)).collect();
    places.sort_unstable();
    let mut added = places.into_iter().zip(random.shuffled(added)).peekable();
    let mut result = Vec::with_capacity(lines.len() + added.len());
    for (index, line) in lines.into_iter().enumerate() {
        while let Some((_, line)) = added.next_if(|(place, _)| *place == index) {
            result.push(line);
        }
        result.push(line);
    }
    result.extend(added.map(|(_, line)| line));
    result
}

/// Returns the places of the words that a condition holds for.
pub(super) fn places<'a>(
    lines: &[Line<'a>],
    holds: impl Fn(&Line<'a>, usize) -> bool,
) -> Vec<Place> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(n, line)| (0..line.len()).map(move |index| (n, index)))
        .filter(|&(n, index)| holds(&lines[n], index))
        .collect()
}

fn is_capitalized(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
}

pub(super) fn is_letters(word: &str) -> bool {
    !word.is_empty() && word.chars().all(char::is_alphabetic)
}

/// Whether the word is a number of up to four digits, such as a day or a year.
fn is_integer(word: &str) -> bool {
    (1..=4).contains(&word.len()) && word.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether a space and a capitalized word follow.
pub(super) fn is_before_capitalized(line: &Line<'_>, index: usize) -> bool {
    match line.get(index + 1..index + 3) {
        Some([space, next]) => space.is_whitespace() && is_capitalized(&next.word),
        _ => false,
    }
}

/// Whether the word is a number of four digits, before a space and a word in
/// lower case. A few of these are no years (`1500 m`).
fn is_year_before_word(line: &Line<'_>, index: usize) -> bool {
    let word = &*line[index].word;
    word.len() == 4 && is_integer(word) && is_before_small_word(line, index)
}

/// Whether a space and a word in lower case follow.
fn is_before_small_word(line: &Line<'_>, index: usize) -> bool {
    line.get(index + 1).is_some_and(Token::is_whitespace)
        && line
            .get(index + 2)
            .is_some_and(|next| is_letters(&next.word) && next.word.starts_with(char::is_lowercase))
}

impl After {
    /// Whether the word is of this kind. In a corpus without tags, any word in
    /// lower case of five letters or more counts as a noun.
    fn holds(self, line: &Line<'_>, index: usize) -> bool {
        let Token { word, tag } = &line[index];
        match (self, tag) {
            (After::Noun, Some(tag)) => matches!(tag, Upos::NOUN | Upos::ADJ) && is_letters(word),
            (After::Noun, None) => {
                is_letters(word) && word.starts_with(char::is_lowercase) && word.chars().count() > 4
            }
            (After::Name, _) => is_name(line, index),
            (After::Article, _) => {
                matches!(&**word, "il" | "lo" | "la" | "i" | "gli" | "le" | "un" | "una")
            }
            (After::Year, _) => {
                // `I` is an article too.
                word.len() > 1
                    && (is_integer(word) || word.bytes().all(|byte| b"IVX".contains(&byte)))
            }
        }
    }

    /// What it is, for a message.
    fn name(self) -> &'static str {
        match self {
            After::Noun => "a noun",
            After::Name => "a name",
            After::Article => "an article",
            After::Year => "a year",
        }
    }
}

/// Whether the word is a small letter after a number and a space (`28 m`).
fn is_unit_after_number(line: &Line<'_>, index: usize) -> bool {
    let word = &*line[index].word;
    index > 1
        && word.chars().count() == 1
        && word.starts_with(char::is_lowercase)
        && line[index - 1].is_whitespace()
        && line[index - 2].word.ends_with(|c: char| c.is_ascii_digit())
}

/// Whether the word is most likely a name: capitalized, of three letters or
/// more, after a word in lower case.
pub(super) fn is_name(line: &Line<'_>, index: usize) -> bool {
    let word = &*line[index].word;
    if index < 2 || !is_capitalized(word) || !is_letters(word) || word.chars().count() < 3 {
        return false;
    }
    let before = &*line[index - 2].word;
    line[index - 1].is_whitespace()
        && is_letters(before)
        && before.contains(char::is_lowercase)
        && !before.contains(char::is_uppercase)
}

/// Whether a word before the period of a sentence end looks like an
/// abbreviation: it has the same last two letters. For an abbreviation that
/// ends with a capital letter, any word does that ends with one (`TV`, `I`),
/// and for an ordinal any number of three characters or more (`1990`).
fn is_like(word: &str, abbreviation: &str) -> bool {
    /// The last two characters in reverse order.
    fn ending(word: &str) -> Vec<char> {
        word.chars().rev().take(2).collect()
    }
    let stem = abbreviation.strip_suffix('.').unwrap_or(abbreviation);
    let last_is = |word: &str, is: fn(char) -> bool| word.ends_with(is);
    if last_is(stem, char::is_uppercase) {
        return last_is(word, char::is_uppercase) && (word.chars().count() > 1 || word == "I");
    }
    let is_digit = |c: char| c.is_ascii_digit();
    if last_is(stem, is_digit) {
        return last_is(word, is_digit) && word.chars().count() > 2;
    }
    last_is(word, char::is_alphabetic) && ending(word) == ending(stem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    /// A corpus line of a sentence whose period is a word of its own, as are
    /// its spaces.
    fn sentence(text: &str) -> String {
        let words = text.strip_suffix('.').expect("a period").replace(' ', "\t \t");
        format!("{words}\t.")
    }

    const TITLE: &[Group] = &[Group {
        frequent: &["Mr."],
        add: &["Mr.", "Prof."],
        except: &["Mr."],
        next: Next::Name,
        tag: Upos::PROPN,
    }];

    fn added(sentences: &[&str], copies: usize) -> Result<Vec<String>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| sentence(text)).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let mut random = Random::new(0, "test");
        let added = additions(&lines, TITLE, copies, false, &mut random)?;
        Ok(added.iter().map(|line| text(line).replace('\t', "")).collect())
    }

    /// With one sentence of each kind there is only one choice: the title and
    /// the name are replaced, every other copy starts at the title, and as
    /// many sentences end after the word that looks like it.
    #[test]
    fn test_additions() {
        let corpus = ["then Mr. Smith left.", "a lot of tea.", "we saw Mary."];
        let message = added(&corpus, 2).expect_err("no sentence to go on with");
        assert!(message.contains("starts with a capital letter"), "{message}");

        let corpus = ["then Mr. Smith left.", "a lot of tea.", "She saw Mary."];
        let expected = [
            "then Prof. Mary left.",
            "Prof. Mary left.",
            "a lot of. She saw Mary.",
            "a lot of. She saw Mary.",
        ];
        assert_eq!(added(&corpus, 2).expect("sentences"), expected);
        assert_eq!(added(&corpus, 0).expect("sentences"), [""; 0]);

        // No word like the title.
        let corpus = ["then Mr. Smith left.", "She saw Mary."];
        assert_eq!(added(&corpus, 1).expect("sentences"), ["then Prof. Mary left."]);

        let message = added(&["She saw Mary."], 1).expect_err("no title");
        assert_eq!(message, "no sentence has Mr. before a name");
        let message = added(&["She saw Mr. Smith."], 1).expect_err("no name");
        assert_eq!(message, "no sentence has a name after a word in lower case");
    }

    /// The tags of the additions are those of the words they are made of, and
    /// the tag of the group for the abbreviation.
    #[test]
    fn test_additions_tags() {
        let corpus = [
            "then/ADV\t \tMr./PROPN\t \tSmith/PROPN\t./PUNCT",
            "She/PRON\t \tof/ADP\t \tMary/X\t./PUNCT",
        ];
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let added = additions(&lines, TITLE, 1, true, &mut Random::new(0, "test"));
        let added: Vec<String> = added.expect("sentences").iter().map(text).collect();
        assert_eq!(added[0], "then/ADV\t \tProf./PROPN\t \tMary/X\t./PUNCT");
        let end = "She/PRON\t \tof/ADP\t./PUNCT\t \tShe/PRON\t \tof/ADP\t \tMary/X\t./PUNCT";
        assert_eq!(added[1..], [end]);
    }

    /// The sentences that go on after a word like an abbreviation do not have
    /// one of the abbreviations themselves there.
    #[test]
    fn test_an_abbreviation_is_not_like_another() {
        let ends = |groups: &[&'static [&'static str]], corpus: &[&str]| {
            let groups: Vec<Group> = groups
                .iter()
                .map(|&add| Group {
                    frequent: &["TP."],
                    add,
                    except: &[],
                    next: Next::Name,
                    tag: Upos::NOUN,
                })
                .collect();
            let corpus: Vec<String> = corpus.iter().map(|text| sentence(text)).collect();
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let mut random = Random::new(0, "test");
            let added = additions(&lines, &groups, 20, false, &mut random).expect("sentences");
            let mut ends: Vec<String> = added
                .iter()
                .map(|line| text(line).replace('\t', ""))
                .filter_map(|line| line.strip_suffix(". She saw Mary.").map(str::to_string))
                .collect();
            assert_eq!(ends.len(), 20 * groups.iter().map(|group| group.add.len()).sum::<usize>());
            ends.dedup();
            ends
        };
        let corpus = [
            "in TP. Hue now.",
            "with PGS at Ten Gen here.",
            "on TV TP then.",
            "She saw Mary.",
        ];
        // For `TS.`, for `Gen.`, and for `PGS.`.
        let expected = ["on TV", "with PGS at Ten", "on TV"];
        assert_eq!(ends(&[&["TS.", "Gen."], &["PGS."]], &corpus), expected);
        // `I` is a word, whatever `I.` is.
        let corpus = ["in TP. Hue now.", "as did I then.", "She saw Mary."];
        assert_eq!(ends(&[&["J.", "I."]], &corpus), ["as did I"]);
    }

    /// Every other sentence with an abbreviation that stands in brackets starts
    /// with one, and a number of the corpus follows.
    #[test]
    fn test_additions_before_a_number() {
        const BORN: &[Group] = &[Group {
            frequent: &["Dr."],
            add: &["d."],
            except: &[],
            next: Next::NameOrNumber,
            tag: Upos::NOUN,
        }];
        let corpus = [
            "Sonra/ADV\t \tDr./PROPN\t \tAli/PROPN\t \tgeldi/VERB\t./PUNCT",
            "Bugün/ADV\t \tiyi/ADJ\t \tAyşe/PROPN\t \tvar/NOUN\t./PUNCT",
            "O/PRON\t \t1923/NUM\t \tyılında/NOUN\t./PUNCT",
        ];
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let added = |lines: &[Line<'_>], groups| -> Result<Vec<String>, String> {
            let added = additions(lines, groups, 2, true, &mut Random::new(0, "test"))?;
            Ok(added.iter().map(text).collect())
        };
        let expected = [
            "Sonra/ADV\t \td./NOUN\t \tAyşe/PROPN\t \tgeldi/VERB\t./PUNCT",
            "(/PUNCT\td./NOUN\t \t1923/NUM\t \tgeldi/VERB\t./PUNCT",
        ];
        assert_eq!(added(&lines, BORN).expect("sentences"), expected);
        assert_eq!(added(&lines[..2], BORN).expect_err("no number"), "no sentence has a number");

        // Only before numbers.
        let page = [Group {
            next: Next::Number,
            ..BORN[0]
        }];
        let expected = [
            "Sonra/ADV\t \td./NOUN\t \t1923/NUM\t \tgeldi/VERB\t./PUNCT",
            "(/PUNCT\td./NOUN\t \t1923/NUM\t \tgeldi/VERB\t./PUNCT",
        ];
        assert_eq!(added(&lines, &page).expect("sentences"), expected);
        assert_eq!(added(&lines[..2], &page).expect_err("no number"), "no sentence has a number");
    }

    /// The abbreviation and the name go between a year and a word in lower case.
    #[test]
    fn test_additions_after_a_year() {
        const AD: &[Group] = &[Group {
            frequent: &[],
            add: &["n."],
            except: &[],
            next: Next::AfterYear("Chr."),
            tag: Upos::ADP,
        }];
        // A name and a sentence to go on with, and numbers that are no such year.
        let others = [
            "Er/PRON\t \tsah/VERB\t \tAnna/PROPN\t./PUNCT",
            "um/ADP\t \t10/NUM\t \tging/VERB\t./PUNCT",
            "ab/ADP\t \t20062007/NUM\t \tging/VERB\t./PUNCT",
            "die/DET\t \t2000/NUM\t \tMeter/NOUN\t./PUNCT",
            "die/DET\t \t1990/NUM\t-/PUNCT\ter/ADJ\t./PUNCT",
            "um/ADP\t \t1200/NUM\t \tv./ADP\t \tChr./PROPN\t./PUNCT",
            "ab/ADP\t \tEnde/NOUN\t \twar/AUX\t./PUNCT",
        ];
        let added = |corpus: &[&str]| {
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let added = additions(&lines, AD, 20, true, &mut Random::new(0, "test"))?;
            let mut added: Vec<String> = added.iter().map(text).collect();
            assert_eq!(added.len(), 20);
            added.dedup();
            Ok::<_, String>(added)
        };
        assert_eq!(added(&others), Err("no sentence has a year before a word".to_string()));
        // No word is needed before the year.
        let corpus =
            [&others[..], &["(/PUNCT\t1200/NUM\t \terbaut/VERB\t)/PUNCT\t./PUNCT"]].concat();
        let expected =
            "(/PUNCT\t1200/NUM\t \tn./ADP\t \tChr./PROPN\t \terbaut/VERB\t)/PUNCT\t./PUNCT";
        assert_eq!(added(&corpus), Ok(vec![expected.to_string()]));
    }

    /// The lines that one group makes, without those that show the end after a
    /// word like an abbreviation.
    fn made(sentences: &[&str], group: Group, copies: usize) -> Result<Vec<String>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let tagged = corpus[0].contains('/');
        let copies_of_all = copies * group.add.len();
        let added = additions(&lines, &[group], copies, tagged, &mut Random::new(0, "test"))?;
        Ok(added[..copies_of_all]
            .iter()
            .map(|line| text(line).replace('\t', "|"))
            .collect())
    }

    const ITALIAN_GROUP: Group = Group {
        frequent: &[],
        add: &["ecc."],
        except: &[],
        next: Next::Word(After::Noun, None),
        tag: Upos::ADV,
    };
    const SHE: &str = "Lei/PRON| |vide/VERB| |Anna/PROPN|./PUNCT";

    /// An abbreviation of Italian that stands at several places has the same tag at
    /// all of them, but for initials (`N. Rossi`, `N. 5`).
    #[test]
    fn test_italian_abbreviations_have_one_tag() {
        let mut tags = std::collections::BTreeMap::new();
        for group in ITALIAN.iter().filter(|group| group.add != INITIALS) {
            for word in group.add {
                assert_eq!(*tags.entry(*word).or_insert(group.tag), group.tag, "{word}");
            }
        }
        for (word, tag) in [("ca.", Upos::ADV), ("cfr.", Upos::VERB), ("SS.", Upos::ADJ)] {
            assert_eq!(tags[word], tag, "{word}");
        }
    }

    /// Without a frequent abbreviation in the corpus, the new one goes before a name
    /// or a number, which another one replaces.
    #[test]
    fn test_additions_without_a_frequent_one() {
        let title = |next, add| Group {
            add,
            next,
            tag: Upos::NOUN,
            ..ITALIAN_GROUP
        };
        let expected = [
            "Lei/PRON| |vide/VERB| |dott./NOUN| |Anna/PROPN|./PUNCT",
            "dott./NOUN| |Anna/PROPN|./PUNCT",
        ];
        let got = made(&[SHE], title(Next::Name, &["dott."]), 2).expect("sentences");
        assert_eq!(got[0], expected[0]);
        assert_eq!(got[1], expected[1]);
        let message = "no sentence has a name after a word in lower case".to_string();
        let error = made(&["Lei/PRON| |va/VERB|./PUNCT"], title(Next::Name, &["dott."]), 2);
        assert_eq!(error, Err(message));

        let page = "La/DET| |pagina/NOUN| |12/NUM| |manca/VERB|./PUNCT";
        let got = made(&[page, SHE], title(Next::Number, &["pag."]), 2).expect("sentences");
        assert_eq!(got[0], "La/DET| |pagina/NOUN| |pag./NOUN| |12/NUM| |manca/VERB|./PUNCT");
        assert!(got[1].ends_with("ag./NOUN| |12/NUM| |manca/VERB|./PUNCT"), "{}", got[1]);
        // A small letter needs a word before the number.
        let got = made(
            &[page, SHE, "Nel/ADP| |3/NUM| |4/NUM| |5/NUM"],
            title(Next::Number, &["p."]),
            40,
        );
        let got = got.expect("sentences");
        assert!(got.iter().all(|line| !line.contains("3/NUM| |p.")), "{got:?}");
        for (sentence, add, message) in [
            ("Nel/ADP|3/NUM| |mare/NOUN", "pag.", "no sentence has a number after a space"),
            ("3/NUM| |4/NUM| |anni/NOUN", "p.", "no sentence has a number after a word"),
        ] {
            let add: &'static [&'static str] = if add == "p." { &["p."] } else { &["pag."] };
            assert_eq!(
                made(&[sentence, SHE], title(Next::Number, add), 2),
                Err(message.to_string())
            );
        }
    }

    /// The abbreviation goes after a word of the kind, and every tenth, fourth and
    /// fifth copy has another mark or end.
    #[test]
    fn test_additions_after_a_word() {
        const BREAD: &str = "il/DET| |pane/NOUN| |fresco/ADJ|,/PUNCT| |ora/ADV|./PUNCT";
        let after = |after, between, add, tag| Group {
            add,
            next: Next::Word(after, between),
            tag,
            ..ITALIAN_GROUP
        };
        let got = made(&[BREAD, SHE], ITALIAN_GROUP, 20).expect("sentences");
        let rest = "| |fresco/ADJ|,/PUNCT| |ora/ADV|./PUNCT";
        for (n, line) in got.iter().enumerate() {
            let expected = match (n % 5, n % 4) {
                (3, _) => "il/DET| |pane/NOUN| |ecc./ADV".to_string(),
                (4, _) => format!("il/DET| |(/PUNCT|pane/NOUN| |ecc./ADV|)/PUNCT{rest}"),
                (_, 1) => format!("il/DET| |pane/NOUN| |ecc./ADV|,/PUNCT{rest}"),
                _ => format!("il/DET| |pane/NOUN| |ecc./ADV{rest}"),
            };
            assert_eq!(line, &expected, "{n}");
        }

        // Words between the two.
        let example = |between| after(After::Noun, Some(between), &["es."], Upos::NOUN);
        let got = made(&[BREAD, SHE], example(("ad", Upos::ADP)), 5).expect("sentences");
        assert_eq!(got[0], format!("il/DET| |pane/NOUN| |ad/ADP| |es./NOUN{rest}"));
        assert_eq!(got[4], got[0]);
        let got = made(&[BREAD, SHE], example(("(", Upos::PUNCT)), 5).expect("sentences");
        assert_eq!(got[0], format!("il/DET| |pane/NOUN| |(/PUNCT|es./NOUN{rest}"));
        assert_eq!(got[3], "il/DET| |pane/NOUN| |(/PUNCT|es./NOUN");

        // Without tags.
        let got =
            made(&["il| |pesce| |fresco|.", "Lei| |vide| |Anna|."], example(("ad", Upos::ADP)), 1);
        assert_eq!(got.expect("sentences"), ["il| |pesce| |ad| |es.| |fresco|."]);

        // One small letter needs no word before the noun, unlike `p. 12`.
        let got = made(
            &["pane/NOUN| |fresco/ADJ", SHE],
            after(After::Noun, None, &["c."], Upos::NOUN),
            1,
        );
        assert_eq!(got.expect("sentences"), ["pane/NOUN| |c./NOUN| |fresco/ADJ"]);
    }

    #[test]
    fn test_kinds_of_words() {
        let holds = |after: After, sentence: &str| {
            let sentence = sentence.replace('|', "\t");
            let line = line(&sentence);
            let found = (0..line.len()).filter(|index| after.holds(&line, *index));
            found.map(|index| line[index].word.to_string()).collect::<Vec<_>>().join(" ")
        };
        let tagged = "Il/DET| |cane/NOUN| |rosso/ADJ| |di/ADP| |Anna/PROPN| |corre/VERB| |50%/NOUN";
        assert_eq!(holds(After::Noun, tagged), "cane rosso");
        assert_eq!(holds(After::Name, tagged), "Anna");
        assert_eq!(holds(After::Noun, "Il| |bravo| |cane| |Fido| |Grande| |10000"), "bravo");
        let articles = "il lo la i gli le un una".replace(' ', "| |");
        assert_eq!(
            holds(After::Article, &format!("{articles}| |di| |Il")),
            "il lo la i gli le un una"
        );
        assert_eq!(holds(After::Year, "I| |XIV| |44| |7| |XM| |anni| |1,5"), "XIV 44");
        for (kind, what) in [
            (After::Noun, "a noun"),
            (After::Name, "a name"),
            (After::Article, "an article"),
            (After::Year, "a year"),
        ] {
            let group = Group {
                next: Next::Word(kind, None),
                ..ITALIAN_GROUP
            };
            // Only words in lower case can follow.
            let error = made(&["va/VERB| |il/DET| |12/NUM| |Mare/NOUN|./PUNCT", SHE], group, 1);
            assert_eq!(error, Err(format!("no sentence has {what} before a word in lower case")));
        }
    }

    /// As many sentences end after a unit of one letter, which looks like `n.`
    /// after a year.
    #[test]
    fn test_additions_after_a_unit() {
        const AD: &[Group] = &[Group {
            frequent: &[],
            add: &["n."],
            except: &[],
            next: Next::AfterYear("Chr."),
            tag: Upos::ADP,
        }];
        let corpus = [
            "Er sah Anna.",
            "um 1200 war es.",
            "aus 28 m fiel es.",
            // No number, no space, no letter alone, no small one, and `n` itself.
            "der x fiel um.",
            "auf 5 km ging es.",
            "bei 5 V ging es.",
            "bei 5 n ging es.",
        ];
        let corpus: Vec<String> = corpus
            .iter()
            .map(|text| sentence(text))
            .chain(["bei\t \t5\t-\td\t \tging\t \tes\t.".to_string()])
            .collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let added = additions(&lines, AD, 20, false, &mut Random::new(0, "test"));
        let added: Vec<String> = added
            .expect("sentences")
            .iter()
            .map(|line| text(line).replace('\t', ""))
            .collect();
        assert_eq!(added.len(), 40);
        assert_eq!(added[..20], ["um 1200 n. Chr. war es."; 20]);
        assert_eq!(added[20..], ["aus 28 m. Er sah Anna."; 20]);
    }

    /// The sentences copied for a small letter are ones that have a word at
    /// that place, not a number, and no sentence is added that ends after the
    /// same letter as a word (`с`, "with").
    #[test]
    fn test_additions_of_small_letters() {
        const VILLAGE: &[Group] = &[Group {
            frequent: &["г."],
            add: &["с."],
            except: &[],
            next: Next::Name,
            tag: Upos::NOUN,
        }];
        let added = |sentences: &[&str]| {
            let corpus: Vec<String> = sentences.iter().map(|text| sentence(text)).collect();
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let added = additions(&lines, VILLAGE, 20, false, &mut Random::new(0, "test"))?;
            let mut added: Vec<String> =
                added.iter().map(|line| text(line).replace('\t', "")).collect();
            assert_eq!(added.len(), 20);
            added.sort_unstable();
            added.dedup();
            Ok::<_, String>(added)
        };
        let corpus = [
            "В 1990 г. Киров рос.",
            "г. Киров стоял.",
            "Он жил в г. Киров.",
            "Он пришёл с ней.",
            "Он видел Ольгу.",
        ];
        assert_eq!(added(&corpus).expect("sentences"), ["Он жил в с. Ольгу.", "с. Ольгу."]);
        let corpus = ["В 1990 г. Киров рос.", "г. Киров стоял.", "Он видел Ольгу."];
        let message = added(&corpus).expect_err("no word before the abbreviation");
        assert_eq!(message, "no sentence has г. between a word and a name");
    }

    #[test]
    fn test_is_like() {
        let mut failures = Vec::new();
        for (word, abbreviation, expected) in [
            ("of", "Prof.", true),
            ("proof", "Prof.", true),
            ("if", "Prof.", false),
            ("f", "Prof.", false),
            ("TV", "TS.", true),
            ("I", "J.", true),
            ("A", "J.", false),
            ("Tv", "TS.", false),
            // The period of "p.m" is one of its last two characters.
            ("am", "a.m.", false),
            ("ña", "Dña.", true),
            ("груб", "руб.", true),
            ("рубль", "руб.", false),
            ("1990", "3.", true),
            ("3,5", "13.", true),
            ("13", "3.", false),
            ("Mai", "3.", false),
            ("1990", "Dr.", false),
        ] {
            if is_like(word, abbreviation) != expected {
                failures.push(format!("{word} for {abbreviation}: not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_is_name() {
        let names = |sentence: &str| -> Vec<String> {
            let words = sentence.replace(' ', "\t \t");
            let line = line(&words);
            (0..line.len())
                .filter(|&index| is_name(&line, index))
                .map(|index| line[index].word.to_string())
                .collect()
        };
        assert_eq!(names("Then he met Mary and Éva"), ["Mary", "Éva"]);
        // After a capitalized word, too short, not of letters only, and after
        // a word that is not of letters only.
        assert_eq!(names("met Mary Smith and Al or B2B at 5 Avenue"), ["Mary"]);
        // The second word of a line, with no word before the space.
        assert!(!is_name(&line(" \tMary"), 1));
    }

    /// The lines of the corpus stay in order, and all the added ones are in.
    #[test]
    fn test_spread() {
        let own: Vec<String> = (0..100).map(|n| format!("own{n}")).collect();
        let new: Vec<String> = (0..50).map(|n| format!("new{n}")).collect();
        let lines = |texts: &[String]| -> Vec<Line<'static>> {
            texts.iter().map(|text| vec![Token::new(text.clone(), None)]).collect()
        };
        let result = spread(lines(&own), lines(&new), &mut Random::new(0, "test"));
        let words: Vec<String> = result.iter().map(text).collect();
        let (mut added, kept): (Vec<String>, Vec<String>) =
            words.iter().cloned().partition(|word| word.starts_with("new"));
        assert_eq!(kept, own);
        assert_ne!(added, new);
        added.sort_by_key(|word| word[3..].parse::<usize>().expect("a number"));
        assert_eq!(added, new);
        // Not in one block.
        let first_half = words[..75].iter().filter(|word| word.starts_with("new")).count();
        assert!((10..=40).contains(&first_half), "{first_half}");
    }
}
