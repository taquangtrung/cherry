//! Digraphs: characters typed as two others after `C-k` in the Vim style,
//! by the mnemonics of RFC 1345 and Vim's additions to them, such as `e:`
//! for `ë`. Either order works, and two characters that make no digraph
//! give the second alone.

use super::command::{CommandContext, await_char};
use super::insert::insert_text;
use super::prompt;
use super::replace;
use super::view::Mode;

// ========================================================================
// Constants
// ========================================================================

/// The digraphs, each as three characters: the two typed, then the one
/// they make.
const DIGRAPHS: &[&str] = &[
    "SP Nb#DO$At@<([//\\)>]'>^'!`(!{!!|!)}'?~NS\u{a0}",
    "!I¡~!¡Ct¢c|¢Pd£$$£Cu¤ox¤Ye¥Y-¥BB¦||¦SE§':¨",
    "Co©cO©-aª<<«NO¬-,¬--\u{ad}Rg®'m¯-=¯DG°~o°+-±2S²",
    "22²3S³33³''´MyµPI¶pp¶.M·~.·',¸1S¹11¹-oº>>»",
    "14¼12½34¾?I¿~?¿A!ÀA`ÀA'ÁA>ÂA^ÂA?ÃA~ÃA:ÄA\"Ä",
    "AAÅA@ÅAEÆC,ÇE!ÈE`ÈE'ÉE>ÊE^ÊE:ËE\"ËI!ÌI`ÌI'Í",
    "I>ÎI^ÎI:ÏI\"ÏD-ÐN?ÑN~ÑO!ÒO`ÒO'ÓO>ÔO^ÔO?ÕO~Õ",
    "O:Ö*X×/\\×O/ØU!ÙU`ÙU'ÚU>ÛU^ÛU:ÜY'ÝTHÞIpÞssß",
    "a!àa`àa'áa>âa^âa?ãa~ãa:äa\"äaaåa@åaeæc,çe!è",
    "e`èe'ée>êe^êe:ëe\"ëi!ìi`ìi'íi>îi^îi:ïd-ðn?ñ",
    "n~ño!òo`òo'óo>ôo^ôo?õo~õo:ö-:÷o/øu!ùu`ùu'ú",
    "u>ûu^ûu:üy'ýthþy:ÿy\"ÿA-Āa-āA(Ăa(ăA;Ąa;ąC'Ć",
    "c'ćC>Ĉc>ĉC.Ċc.ċC<Čc<čD<Ďd<ďD/Đd/đE-Ēe-ēE(Ĕ",
    "e(ĕE.Ėe.ėE;Ęe;ęE<Ěe<ěG>Ĝg>ĝG(Ğg(ğG.Ġg.ġG,Ģ",
    "g,ģH>Ĥh>ĥH/Ħh/ħI?Ĩi?ĩI-Īi-īI(Ĭi(ĭI;Įi;įI.İ",
    "i.ıIJĲijĳJ>Ĵj>ĵK,Ķk,ķkkĸL'Ĺl'ĺL,Ļl,ļL<Ľl<ľ",
    "L.Ŀl.ŀL/Łl/łN'Ńn'ńN,Ņn,ņN<Ňn<ň'nŉNGŊngŋO-Ō",
    "o-ōO(Ŏo(ŏO\"Őo\"őOEŒoeœR'Ŕr'ŕR,Ŗr,ŗR<Řr<řS'Ś",
    "s'śS>Ŝs>ŝS,Şs,şS<Šs<šT,Ţt,ţT<Ťt<ťT/Ŧt/ŧU?Ũ",
    "u?ũU-Ūu-ūU(Ŭu(ŭU0Ůu0ůU\"Űu\"űU;Ųu;ųW>Ŵw>ŵY>Ŷ",
    "y>ŷY:ŸZ'Źz'źZ.Żz.żZ<Žz<žO9Ơo9ơOIƢoiƣyrƦU9Ư",
    "u9ưZ/Ƶz/ƶEDƷA<Ǎa<ǎI<Ǐi<ǐO<Ǒo<ǒU<Ǔu<ǔA1Ǟa1ǟ",
    "A7Ǡa7ǡA3Ǣa3ǣG/Ǥg/ǥG<Ǧg<ǧK<Ǩk<ǩO;Ǫo;ǫO1Ǭo1ǭ",
    "EZǮezǯj<ǰG'Ǵg'ǵ;Sʿ'<ˇ'(˘'.˙'0˚';˛'\"˝A%ΆE%Έ",
    "Y%ΉI%ΊO%ΌU%ΎW%Ώi3ΐA*ΑB*ΒG*ΓD*ΔE*ΕZ*ΖY*ΗH*Θ",
    "I*ΙK*ΚL*ΛM*ΜN*ΝC*ΞO*ΟP*ΠR*ΡS*ΣT*ΤU*ΥF*ΦX*Χ",
    "Q*ΨW*ΩJ*ΪV*Ϋa%άe%έy%ήi%ίu3ΰa*αb*βg*γd*δe*ε",
    "z*ζy*ηh*θi*ιk*κl*λm*μn*νc*ξo*οp*πr*ρ*sςs*σ",
    "t*τu*υf*φx*χq*ψw*ωj*ϊv*ϋo%όu%ύw%ώ'GϘ,GϙT3Ϛ",
    "t3ϛM3Ϝm3ϝK3Ϟk3ϟP3Ϡp3ϡ'%ϴj3ϵIOЁD%ЂG%ЃIEЄDSЅ",
    "IIІYIЇJ%ЈLJЉNJЊTsЋKJЌV%ЎDZЏA=АB=БV=ВG=ГD=Д",
    "E=ЕZ%ЖZ=ЗI=ИJ=ЙK=КL=ЛM=МN=НO=ОP=ПR=РS=СT=Т",
    "U=УF=ФH=ХC=ЦC%ЧS%ШScЩ=\"ЪY=Ы%\"ЬJEЭJUЮJAЯa=а",
    "b=бv=вg=гd=дe=еz%жz=зi=иj=йk=кl=лm=мn=нo=о",
    "p=пr=рs=сt=тu=уf=фh=хc=цc%чs%шscщ='ъy=ы%'ь",
    "jeэjuюjaяioёd%ђg%ѓieєdsѕiiіyiїj%јljљnjњtsћ",
    "kjќv%ўdzџY3Ѣy3ѣO3Ѫo3ѫF3Ѳf3ѳV3Ѵv3ѵC3Ҁc3ҁG3Ґ",
    "g3ґA+\u{5d0}B+\u{5d1}G+\u{5d2}D+\u{5d3}H+\u{5d4}W+\u{5d5}Z+\u{5d6}X+\u{5d7}Tj\u{5d8}J+\u{5d9}K%\u{5da}K+\u{5db}L+\u{5dc}",
    "M%\u{5dd}M+\u{5de}N%\u{5df}N+\u{5e0}S+\u{5e1}E+\u{5e2}P%\u{5e3}P+\u{5e4}Zj\u{5e5}ZJ\u{5e6}Q+\u{5e7}R+\u{5e8}Sh\u{5e9}T+\u{5ea}",
    ",+،;+\u{61b}?+\u{61f}H'\u{621}aM\u{622}aH\u{623}wH\u{624}ah\u{625}yH\u{626}a+\u{627}b+\u{628}tm\u{629}t+\u{62a}tk\u{62b}",
    "g+\u{62c}hk\u{62d}x+\u{62e}d+\u{62f}dk\u{630}r+\u{631}z+\u{632}s+\u{633}sn\u{634}c+\u{635}dd\u{636}tj\u{637}zH\u{638}e+\u{639}",
    "i+\u{63a}++\u{640}f+\u{641}q+\u{642}k+\u{643}l+\u{644}m+\u{645}n+\u{646}h+\u{647}w+\u{648}j+\u{649}y+\u{64a}:+\u{64b}\"+\u{64c}",
    "=+\u{64d}/+\u{64e}'+\u{64f}1+\u{650}3+\u{651}0+\u{652}aS\u{670}p+\u{67e}v+\u{6a4}gf\u{6af}0a۰1a۱2a۲3a۳",
    "4a۴5a۵6a۶7a۷8a۸9a۹B.Ḃb.ḃB_Ḇb_ḇD.Ḋd.ḋD_Ḏd_ḏ",
    "D,Ḑd,ḑF.Ḟf.ḟG-Ḡg-ḡH.Ḣh.ḣH:Ḧh:ḧH,Ḩh,ḩK'Ḱk'ḱ",
    "K_Ḵk_ḵL_Ḻl_ḻM'Ḿm'ḿM.Ṁm.ṁN.Ṅn.ṅN_Ṉn_ṉP'Ṕp'ṕ",
    "P.Ṗp.ṗR.Ṙr.ṙR_Ṟr_ṟS.Ṡs.ṡT.Ṫt.ṫT_Ṯt_ṯV?Ṽv?ṽ",
    "W!ẀW`Ẁw!ẁw`ẁW'Ẃw'ẃW:Ẅw:ẅW.Ẇw.ẇX.Ẋx.ẋX:Ẍx:ẍ",
    "Y.Ẏy.ẏZ>Ẑz>ẑZ_Ẕz_ẕh_ẖt:ẗw0ẘy0ẙA2Ảa2ảE2Ẻe2ẻ",
    "E?Ẽe?ẽI2Ỉi2ỉO2Ỏo2ỏU2Ủu2ủY!ỲY`Ỳy!ỳy`ỳY2Ỷy2ỷ",
    "Y?Ỹy?ỹ;'ἀ,'ἁ;!ἂ,!ἃ?;ἄ?,ἅ!:ἆ?:ἇ1N\u{2002}1M\u{2003}3M\u{2004}4M\u{2005}",
    "6M\u{2006}1T\u{2009}1H\u{200a}-1\u{2010}-N\u{2013}-M\u{2014}-3\u{2015}!2‖=2‗'6‘'9’.9‚9'‛\"6“",
    "\"9”:9„9\"‟/-†/=‡oo•..‥,.…%0‰1'′2'″3'‴4'⁗1\"‵",
    "2\"‶3\"‷Ca‸<1‹>1›:X※'-‾/f⁄0S⁰4S⁴5S⁵6S⁶7S⁷8S⁸",
    "9S⁹+S⁺-S⁻=S⁼(S⁽)S⁾nSⁿ0s₀1s₁2s₂3s₃4s₄5s₅6s₆",
    "7s₇8s₈9s₉+s₊-s₋=s₌(s₍)s₎Li₤Pt₧W=₩=e€Eu€=R₽",
    "=P₽oC℃co℅oF℉N0№PO℗Rx℞SM℠TM™OmΩAOÅ13⅓23⅔15⅕",
    "25⅖35⅗45⅘16⅙56⅚18⅛38⅜58⅝78⅞1RⅠ2RⅡ3RⅢ4RⅣ5RⅤ",
    "6RⅥ7RⅦ8RⅧ9RⅨaRⅩbRⅪcRⅫ1rⅰ2rⅱ3rⅲ4rⅳ5rⅴ6rⅵ7rⅶ",
    "8rⅷ9rⅸarⅹbrⅺcrⅻ<-←-!↑->→-v↓<>↔UD↕<=⇐=>⇒==⇔",
    "FA∀dP∂TE∃/0∅DE∆NB∇(-∈-)∋*P∏+Z∑-2−-+∓*-∗Ob∘",
    "Sb∙RT√0(∝00∞-L∟-V∠PP∥AN∧OR∨(U∩)U∪In∫DI∬Io∮",
    ".:∴:.∵:R∶::∷?1∼CG∾?-≃?=≅?2≈=?≌HI≓!=≠=3≡=<≤",
    ">=≥<*≪*>≫!<≮!>≯(C⊂)C⊃(_⊆)_⊇0.⊙02⊚-T⊥.P⋅:3⋮",
    ".3⋯Eh⌂<7⌈>7⌉7<⌊7>⌋NI⌐(A⌒TR⌕Iu⌠Il⌡</〈/>〉Vs␣",
    "1h⑀3h⑁2h⑂4h⑃1j⑆2j⑇3j⑈4j⑉1.⒈2.⒉3.⒊4.⒋5.⒌6.⒍",
    "7.⒎8.⒏9.⒐hh─HH━vv│VV┃3-┄3_┅3!┆3/┇4-┈4_┉4!┊",
    "4/┋dr┌dR┍Dr┎DR┏dl┐dL┑Dl┒LD┓ur└uR┕Ur┖UR┗ul┘",
    "uL┙Ul┚UL┛vr├vR┝Vr┠VR┣vl┤vL┥Vl┨VL┫dh┬dH┯Dh┰",
    "DH┳uh┴uH┷Uh┸UH┻vh┼vH┿Vh╂VH╋FD╱BD╲TB▀LB▄FB█",
    "lB▌RB▐.S░:S▒?S▓fS■OS□RO▢Rr▣RF▤RY▥RH▦RZ▧RK▨",
    "RX▩sB▪SR▬Or▭UT▲uT△PR▶Tr▷Dt▼dT▽PL◀Tl◁Db◆Dw◇",
    "LZ◊0m○0o◎0M●0L◐0R◑Sn◘Ic◙Fd◢Bd◣*2★*1☆<H☜>H☞",
    "0u☺0U☻SU☼Fm♀Ml♂cS♠cH♡cD♢cC♣Md♩M8♪M2♫Mb♭Mx♮",
    "MX♯OK✓XX✗-X✠IS\u{3000},_、._。+\"〃+_〄*_々;_〆0_〇<+《>+》",
    "<'「>'」<\"『>\"』(\"【)\"】=T〒=_〓('〔)'〕(I〖)I〗-?\u{301c}A5ぁ",
    "a5あI5ぃi5いU5ぅu5うE5ぇe5えO5ぉo5おkaかgaがkiきgiぎkuく",
    "guぐkeけgeげkoこgoごsaさzaざsiしziじsuすzuずseせzeぜsoそ",
    "zoぞtaたdaだtiちdiぢtUっtuつduづteてdeでtoとdoどnaなniに",
    "nuぬneねnoのhaはbaばpaぱhiひbiびpiぴhuふbuぶpuぷheへbeべ",
    "peぺhoほboぼpoぽmaまmiみmuむmeめmoもyAゃyaやyUゅyuゆyOょ",
    "yoよraらriりruるreれroろwAゎwaわwiゐweゑwoをn5んvuゔ\"5゛",
    "05゜*5ゝ+5ゞa6ァA6アi6ィI6イu6ゥU6ウe6ェE6エo6ォO6オKaカ",
    "GaガKiキGiギKuクGuグKeケGeゲKoコGoゴSaサZaザSiシZiジSuス",
    "ZuズSeセZeゼSoソZoゾTaタDaダTiチDiヂTUッTuツDuヅTeテDeデ",
    "ToトDoドNaナNiニNuヌNeネNoノHaハBaバPaパHiヒBiビPiピHuフ",
    "BuブPuプHeヘBeベPeペHoホBoボPoポMaマMiミMuムMeメMoモYAャ",
    "YaヤYUュYuユYOョYoヨRaラRiリRuルReレRoロWAヮWaワWiヰWeヱ",
    "WoヲN6ンVuヴKAヵKEヶVaヷViヸVeヹVoヺ.6・-6ー*6ヽ+6ヾb4ㄅ",
    "p4ㄆm4ㄇf4ㄈd4ㄉt4ㄊn4ㄋl4ㄌg4ㄍk4ㄎh4ㄏj4ㄐq4ㄑx4ㄒzhㄓ",
    "chㄔshㄕr4ㄖz4ㄗc4ㄘs4ㄙa4ㄚo4ㄛe4ㄜaiㄞeiㄟauㄠouㄡanㄢ",
    "enㄣaNㄤeNㄥerㄦi4ㄧu4ㄨiuㄩv4ㄪnGㄫgnㄬ1c㈠2c㈡3c㈢4c㈣",
    "5c㈤6c㈥7c㈦8c㈧9c㈨ffﬀfiﬁflﬂftﬅstﬆ",
];

// ========================================================================
// Functions
// ========================================================================

/// `C-k` in the Vim style: waits for two characters and types the one they
/// make, over the text in Replace mode, and in a prompt when one is open.
pub(crate) fn insert_digraph(cx: &mut CommandContext<'_>) {
    await_char(cx, |cx, first| {
        cx.editor.view_mut(cx.view).set_digraph_start(Some(first));
        await_char(cx, |cx, second| {
            let state = cx.editor.view_mut(cx.view);
            let mode = state.mode();
            let Some(first) = state.take_digraph_start() else {
                return;
            };
            let typed = digraph(first, second);
            let mut buffer = [0; 4];
            let text = typed.encode_utf8(&mut buffer);
            match mode {
                Mode::CommandLine => prompt::type_text(cx.editor, cx.view, text),
                Mode::Replace => replace::type_over(cx.editor, cx.view, typed),
                Mode::Insert
                | Mode::Normal
                | Mode::OperatorPending
                | Mode::Visual
                | Mode::VisualBlock
                | Mode::VisualLine => insert_text(cx.editor, cx.view, text),
            }
        });
    });
}

/// The character `first` and `second` make in either order, that order
/// first, or `second` when they make none.
fn digraph(first: char, second: char) -> char {
    made_by(first, second)
        .or_else(|| made_by(second, first))
        .unwrap_or(second)
}

/// The character of the digraph written `first` then `second`.
fn made_by(first: char, second: char) -> Option<char> {
    let mut entries = DIGRAPHS.iter().flat_map(|row| {
        let mut chars = row.chars();
        std::iter::from_fn(move || Some((chars.next()?, chars.next()?, chars.next()?)))
    });
    entries
        .find(|(a, b, _)| (*a, *b) == (first, second))
        .map(|(_, _, made)| made)
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::{EditingStyle, EditorOptions};
    use crate::testing::Harness;

    /// A harness editing `marked` in the Vim style.
    fn vim(marked: &str) -> Harness {
        let options = EditorOptions {
            editing_style: EditingStyle::Vim,
            ..EditorOptions::default()
        };
        Harness::with_options(marked, options)
    }

    #[test]
    fn test_every_row_holds_whole_digraphs() {
        for row in DIGRAPHS {
            assert_eq!(row.chars().count() % 3, 0, "{row}");
        }
        assert_eq!(digraph('Z', '%'), 'Ж');
        assert_eq!(digraph('-', 'M'), '\u{2014}');
        assert_eq!(digraph('s', 't'), '\u{fb06}', "the last one");
    }

    #[test]
    fn test_c_k_types_the_character_two_others_make() {
        let mut harness = vim("|");
        harness.keys("i C-k e : C-k : e C-k z q");
        assert_eq!(harness.marked(), "ëëq|", "either order, or the second");
        harness.keys("<esc> .");
        assert_eq!(harness.marked().replace('|', ""), "ëëëëqq", "repeated");
    }

    #[test]
    fn test_escape_drops_a_digraph_half_typed() {
        let mut harness = vim("|");
        harness.keys("i C-k e <esc> x");
        assert_eq!(harness.marked(), "x|", "still typing");
    }

    #[test]
    fn test_c_k_types_over_in_replace_mode_and_in_a_prompt() {
        let mut harness = vim("|abc");
        harness.keys("R C-k e : <esc>");
        assert_eq!(harness.marked().replace('|', ""), "ëbc");
        harness.keys("0 / C-k b * <cr>");
        let mut harness = vim("|a βb");
        harness.keys("/ C-k b * <cr>");
        assert_eq!(harness.marked(), "a |βb", "searched for the letter");
    }
}
