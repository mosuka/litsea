#!/bin/bash
set -euo pipefail

lang="${LANG_CODE:-ja}"
output_dir="."
# The UD release the bundled POS models (models/*_pos.model),
# models/chinese.model, models/thai.model, models/classical_chinese.model,
# models/vietnamese.model, models/cantonese.model, models/french.model,
# models/spanish.model, models/portuguese.model, models/russian.model,
# models/german.model, models/persian.model, models/indonesian.model,
# models/hebrew.model, models/turkish.model, models/romanian.model,
# models/dutch.model, models/czech.model, models/italian.model, models/hindi.model,
# models/arabic.model and the gold files in resources/eval were built from.
# A treebank's default branch moves on with each release, so cloning it would
# not reproduce them (issues #321, #331).
default_release="r2.19"
release="${default_release}"

###############################################################################
# usage function
# Displays the usage information for the script.
###############################################################################
usage() {
    echo "Usage: $0 [-h] [-l lang] [-o output_dir] [-r release]"
    echo ""
    echo "Download a UD Treebank release and print the path to the training CoNLL-U file"
    echo "(for yue, de-pud, id-pud, tr-pud, cs-pud, it-pud, hi, ar and pl, whose treebanks have only a test split, that to the test file)."
    echo ""
    echo "  -l lang        Language code: ja, ko, zh, zh-hans, en, th, lzh, vi, yue, fr,"
    echo "                 fr-parisstories, fr-rhapsodie, es, es-gsd, pt, pt-bosque,"
    echo "                 pt-petrogold, pt-portjur, pt-dantestocks, pt-alienista,"
    echo "                 ru, ru-taiga, de, de-pud, fa, id, id-csui, id-pud, he,"
    echo "                 he-knesset, tr, tr-framenet, tr-tourism, tr-pud, ro,"
    echo "                 ro-simonero, nl, nl-alpino, cs, cs-pud, it, it-markit,"
    echo "                 it-parlamint, it-pud, hi, ar, af, mr, mr-ufal, pl"
    echo "                 (default: ja)."
    echo "                 zh is UD Chinese-GSD (Traditional characters) and zh-hans"
    echo "                 is UD Chinese-GSDSimp (the same sentences in Simplified"
    echo "                 characters); the bundled Chinese models are trained on both."
    echo "                 th is UD Thai-TUD, lzh is UD Classical_Chinese-Kyoto and vi"
    echo "                 is UD Vietnamese-VTB (its dev split is next to the printed"
    echo "                 train file; the bundled Vietnamese models are trained on both)."
    echo "                 yue is UD Cantonese-HK (the bundled Cantonese models are"
    echo "                 trained on it and on the train split of zh)."
    echo "                 fr is UD French-GSD, fr-parisstories UD French-ParisStories"
    echo "                 and fr-rhapsodie UD French-Rhapsodie (spoken French); the"
    echo "                 bundled French models are trained on the three."
    echo "                 es is UD Spanish-AnCora and es-gsd UD Spanish-GSD; the"
    echo "                 bundled Spanish models are trained on both."
    echo "                 pt is UD Portuguese-Porttinari, and pt-bosque,"
    echo "                 pt-petrogold, pt-portjur, pt-dantestocks and"
    echo "                 pt-alienista are UD Portuguese-Bosque, -PetroGold,"
    echo "                 -PortJur, -DANTEStocks and -Alienista; the bundled"
    echo "                 Portuguese models are trained on the six (of Bosque,"
    echo "                 only on the sentences from Folha de S. Paulo)."
    echo "                 ru is UD Russian-GSD and ru-taiga UD Russian-Taiga, whose"
    echo "                 train split is in five files, train-a to train-e: the"
    echo "                 path printed is that of the first. The bundled Russian"
    echo "                 models are trained on both, without the poems of Taiga."
    echo "                 de is UD German-GSD; the bundled German models are trained"
    echo "                 on it without the sentences from newspapers. de-pud is"
    echo "                 UD German-PUD, which has only a test split."
    echo "                 fa is UD Persian-PerDT, which the bundled Persian models are"
    echo "                 trained on."
    echo "                 id is UD Indonesian-GSD, id-csui UD Indonesian-CSUI and"
    echo "                 id-pud UD Indonesian-PUD, which has only a test split; the"
    echo "                 bundled Indonesian models are trained on the first two and"
    echo "                 on the news of PUD."
    echo "                 he is UD Hebrew-IAHLTwiki and he-knesset UD"
    echo "                 Hebrew-IAHLTknesset (records of the Israeli parliament);"
    echo "                 the bundled Hebrew models are trained on both."
    echo "                 tr is UD Turkish-BOUN, tr-framenet UD Turkish-FrameNet,"
    echo "                 tr-tourism UD Turkish-Tourism and tr-pud UD Turkish-PUD,"
    echo "                 which has only a test split; the bundled Turkish models are"
    echo "                 trained on the first three and on the news of PUD."
    echo "                 ro is UD Romanian-RRT and ro-simonero UD Romanian-SiMoNERo"
    echo "                 (medical text); the bundled Romanian models are trained on"
    echo "                 both, without three of the sources of RRT."
    echo "                 nl is UD Dutch-LassySmall and nl-alpino UD Dutch-Alpino; the"
    echo "                 bundled Dutch models are trained on both, without 60"
    echo "                 sentences of Alpino."
    echo "                 cs is UD Czech-CAC and cs-pud UD Czech-PUD, which has only a"
    echo "                 test split; the bundled Czech models are trained on the first"
    echo "                 and on the news of PUD."
    echo "                 it is UD Italian-TWITTIRO (tweets), it-markit UD"
    echo "                 Italian-MarkIT (essays of students), it-parlamint UD"
    echo "                 Italian-ParlaMint (speeches in the Senate) and it-pud UD"
    echo "                 Italian-PUD, which has only a test split; the bundled"
    echo "                 Italian models are trained on the first three and on the"
    echo "                 news of PUD."
    echo "                 hi is UD Hindi-PUD, which has only a test split; the bundled"
    echo "                 Hindi models are trained on its news and on"
    echo "                 resources/train/hindi_wikipedia.tsv."
    echo "                 ar is UD Arabic-PUD, which has only a test split; the bundled"
    echo "                 Arabic models are trained on its news and on"
    echo "                 resources/train/arabic_wikipedia.tsv and arabic_tatoeba.tsv."
    echo "                 af is UD Afrikaans-AfriBooms; the bundled Afrikaans models are"
    echo "                 trained on it and on resources/train/afrikaans_wikipedia.tsv and"
    echo "                 afrikaans_tatoeba.tsv."
    echo "                 mr is UD Marathi-CMUPAN and mr-ufal UD Marathi-UFAL; the bundled"
    echo "                 Marathi models are trained on both and on"
    echo "                 resources/train/marathi_wikipedia.tsv and marathi_tatoeba.tsv."
    echo "                 pl is UD Polish-PUD, which has only a test split. The bundled"
    echo "                 Polish models are not trained on it but on NKJP1M-SGJP"
    echo "                 (download_nkjp.sh), and measured on it."
    echo "  -o output_dir  Directory to clone the treebank into (default: current directory)"
    echo "  -r release     UD release tag to clone (default: ${default_release}, which the"
    echo "                 bundled *_pos.model files, chinese.model, thai.model,"
    echo "                 classical_chinese.model, vietnamese.model, cantonese.model,"
    echo "                 french.model, spanish.model, portuguese.model,"
    echo "                 russian.model, german.model, persian.model,"
    echo "                 indonesian.model, hebrew.model, turkish.model,"
    echo "                 romanian.model, dutch.model, czech.model,"
    echo "                 italian.model, hindi.model, arabic.model, afrikaans.model,"
    echo "                 marathi.model and resources/eval were built from)"
    echo ""
    echo "An existing treebank directory is reused only if it is a checkout of the"
    echo "release; otherwise the script stops without changing it."
    exit 1
}

while getopts "hl:o:r:" opt; do
    case "$opt" in
        h) usage ;;
        l) lang="$OPTARG" ;;
        o) output_dir="${OPTARG%/}" ;;
        r) release="$OPTARG" ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))

if [ -z "${release}" ]; then
    echo "Error: -r needs a UD release tag, such as ${default_release}" >&2
    exit 1
fi

# The split whose path is printed. A treebank without a train split names
# another in its arm below.
ud_split="train"

###############################################################################
# Set language-specific UD Treebank variables
###############################################################################
case "$lang" in
    ja)
        ud_repo="UD_Japanese-GSD"
        ud_prefix="ja_gsd-ud"
        ;;
    ko)
        ud_repo="UD_Korean-GSD"
        ud_prefix="ko_gsd-ud"
        ;;
    zh)
        ud_repo="UD_Chinese-GSD"
        ud_prefix="zh_gsd-ud"
        ;;
    zh-hans)
        ud_repo="UD_Chinese-GSDSimp"
        ud_prefix="zh_gsdsimp-ud"
        ;;
    en)
        ud_repo="UD_English-EWT"
        ud_prefix="en_ewt-ud"
        ;;
    th)
        ud_repo="UD_Thai-TUD"
        ud_prefix="th_tud-ud"
        ;;
    lzh)
        ud_repo="UD_Classical_Chinese-Kyoto"
        ud_prefix="lzh_kyoto-ud"
        ;;
    vi)
        ud_repo="UD_Vietnamese-VTB"
        ud_prefix="vi_vtb-ud"
        ;;
    yue)
        ud_repo="UD_Cantonese-HK"
        ud_prefix="yue_hk-ud"
        # Only a test split is released (see the treebank's README).
        ud_split="test"
        ;;
    fr)
        ud_repo="UD_French-GSD"
        ud_prefix="fr_gsd-ud"
        ;;
    fr-parisstories)
        ud_repo="UD_French-ParisStories"
        ud_prefix="fr_parisstories-ud"
        ;;
    fr-rhapsodie)
        ud_repo="UD_French-Rhapsodie"
        ud_prefix="fr_rhapsodie-ud"
        ;;
    es)
        ud_repo="UD_Spanish-AnCora"
        ud_prefix="es_ancora-ud"
        ;;
    es-gsd)
        ud_repo="UD_Spanish-GSD"
        ud_prefix="es_gsd-ud"
        ;;
    pt)
        ud_repo="UD_Portuguese-Porttinari"
        ud_prefix="pt_porttinari-ud"
        ;;
    pt-bosque)
        ud_repo="UD_Portuguese-Bosque"
        ud_prefix="pt_bosque-ud"
        ;;
    pt-petrogold)
        ud_repo="UD_Portuguese-PetroGold"
        ud_prefix="pt_petrogold-ud"
        ;;
    pt-portjur)
        ud_repo="UD_Portuguese-PortJur"
        ud_prefix="pt_portjur-ud"
        ;;
    pt-dantestocks)
        ud_repo="UD_Portuguese-DANTEStocks"
        ud_prefix="pt_dantestocks-ud"
        ;;
    pt-alienista)
        ud_repo="UD_Portuguese-Alienista"
        ud_prefix="pt_alienista-ud"
        ;;
    ru)
        ud_repo="UD_Russian-GSD"
        ud_prefix="ru_gsd-ud"
        ;;
    ru-taiga)
        ud_repo="UD_Russian-Taiga"
        ud_prefix="ru_taiga-ud"
        # The first of five files, train-a to train-e.
        ud_split="train-a"
        ;;
    de)
        ud_repo="UD_German-GSD"
        ud_prefix="de_gsd-ud"
        ;;
    de-pud)
        ud_repo="UD_German-PUD"
        ud_prefix="de_pud-ud"
        ud_split="test"
        ;;
    fa)
        ud_repo="UD_Persian-PerDT"
        ud_prefix="fa_perdt-ud"
        ;;
    id)
        ud_repo="UD_Indonesian-GSD"
        ud_prefix="id_gsd-ud"
        ;;
    id-csui)
        ud_repo="UD_Indonesian-CSUI"
        ud_prefix="id_csui-ud"
        ;;
    id-pud)
        ud_repo="UD_Indonesian-PUD"
        ud_prefix="id_pud-ud"
        ud_split="test"
        ;;
    he)
        ud_repo="UD_Hebrew-IAHLTwiki"
        ud_prefix="he_iahltwiki-ud"
        ;;
    he-knesset)
        ud_repo="UD_Hebrew-IAHLTknesset"
        ud_prefix="he_iahltknesset-ud"
        ;;
    tr)
        ud_repo="UD_Turkish-BOUN"
        ud_prefix="tr_boun-ud"
        ;;
    tr-framenet)
        ud_repo="UD_Turkish-FrameNet"
        ud_prefix="tr_framenet-ud"
        ;;
    tr-tourism)
        ud_repo="UD_Turkish-Tourism"
        ud_prefix="tr_tourism-ud"
        ;;
    tr-pud)
        ud_repo="UD_Turkish-PUD"
        ud_prefix="tr_pud-ud"
        ud_split="test"
        ;;
    ro)
        ud_repo="UD_Romanian-RRT"
        ud_prefix="ro_rrt-ud"
        ;;
    ro-simonero)
        ud_repo="UD_Romanian-SiMoNERo"
        ud_prefix="ro_simonero-ud"
        ;;
    nl)
        ud_repo="UD_Dutch-LassySmall"
        ud_prefix="nl_lassysmall-ud"
        ;;
    nl-alpino)
        ud_repo="UD_Dutch-Alpino"
        ud_prefix="nl_alpino-ud"
        ;;
    cs)
        ud_repo="UD_Czech-CAC"
        ud_prefix="cs_cac-ud"
        ;;
    cs-pud)
        ud_repo="UD_Czech-PUD"
        ud_prefix="cs_pud-ud"
        ud_split="test"
        ;;
    it)
        ud_repo="UD_Italian-TWITTIRO"
        ud_prefix="it_twittiro-ud"
        ;;
    it-markit)
        ud_repo="UD_Italian-MarkIT"
        ud_prefix="it_markit-ud"
        ;;
    it-parlamint)
        ud_repo="UD_Italian-ParlaMint"
        ud_prefix="it_parlamint-ud"
        ;;
    it-pud)
        ud_repo="UD_Italian-PUD"
        ud_prefix="it_pud-ud"
        ud_split="test"
        ;;
    hi)
        ud_repo="UD_Hindi-PUD"
        ud_prefix="hi_pud-ud"
        ud_split="test"
        ;;
    ar)
        ud_repo="UD_Arabic-PUD"
        ud_prefix="ar_pud-ud"
        ud_split="test"
        ;;
    af)
        ud_repo="UD_Afrikaans-AfriBooms"
        ud_prefix="af_afribooms-ud"
        ;;
    mr)
        ud_repo="UD_Marathi-CMUPAN"
        ud_prefix="mr_cmupan-ud"
        ;;
    mr-ufal)
        ud_repo="UD_Marathi-UFAL"
        ud_prefix="mr_ufal-ud"
        ;;
    pl)
        ud_repo="UD_Polish-PUD"
        ud_prefix="pl_pud-ud"
        ud_split="test"
        ;;
    *)
        echo "Error: Unsupported language '${lang}'. Supported: ja, ko, zh, zh-hans, en, th, lzh, vi, yue, fr, fr-parisstories, fr-rhapsodie, es, es-gsd, pt, pt-bosque, pt-petrogold, pt-portjur, pt-dantestocks, pt-alienista, ru, ru-taiga, de, de-pud, fa, id, id-csui, id-pud, he, he-knesset, tr, tr-framenet, tr-tourism, tr-pud, ro, ro-simonero, nl, nl-alpino, cs, cs-pud, it, it-markit, it-parlamint, it-pud, hi, ar, af, mr, mr-ufal, pl" >&2
        exit 1
        ;;
esac

ud_url="https://github.com/UniversalDependencies/${ud_repo}.git"
ud_dir="${output_dir}/${ud_repo}"
conllu_file="${ud_dir}/${ud_prefix}-${ud_split}.conllu"

###############################################################################
# Download the UD Treebank release (clone if not already present)
###############################################################################
if [ -e "${ud_dir}" ]; then
    # Reuse the directory only if it is a checkout of the release. Several
    # release tags can name the same commit, so look for the requested one
    # among all the tags at HEAD. The .git check keeps git from answering
    # for an enclosing repository when the directory is not a checkout.
    tags=""
    if [ -e "${ud_dir}/.git" ]; then
        tags=$(git -C "${ud_dir}" tag --points-at HEAD 2>/dev/null || true)
    fi
    if ! grep -qxF -e "${release}" <<< "${tags}"; then
        echo "Error: ${ud_dir} exists but is not a checkout of UD release ${release}." >&2
        echo "Remove it, or pass another output directory with -o." >&2
        exit 1
    fi
    echo "UD Treebank ${release} already exists at ${ud_dir}, skipping download." >&2
else
    echo "Cloning ${ud_url} (${release}) ..." >&2
    git -c advice.detachedHead=false clone --depth 1 --branch "${release}" "${ud_url}" "${ud_dir}" >&2
    echo "Cloning completed." >&2
fi

if [ ! -f "${conllu_file}" ]; then
    echo "Error: CoNLL-U file not found: ${conllu_file}" >&2
    exit 1
fi

# Print the path to stdout so callers can capture it
echo "${conllu_file}"
