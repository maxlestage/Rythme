//! The bottom of every page, and the page it links: *Legal notice and privacy*
//! (`/{lang}/legal/`). Their texts, in every language of the site, are here together: a
//! language without them does not compile.

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::pages::{Ctx, REPO, external, layout, page_head};

/// The other projects of the author that have a website.
pub const PROJECTS: [&str; 6] = ["Facile", "FERRO", "RYVEX", "VYRON", "HOSTRIX", "RUNIX"];

/// A paragraph of the legal page: its title and its texts.
pub type Part = (&'static str, &'static [&'static str]);

pub struct Foot {
    /// The headings of the columns: the site, resources, by the same author, legal,
    /// languages.
    pub heads: [&'static str; 5],
    /// Report an issue, what's new, site map.
    pub links: [&'static str; 3],
    /// The name of the legal page.
    pub legal: &'static str,
    pub legal_lead: &'static str,
    pub legal_parts: [Part; 5],
    /// How to install the site as an app, for iPhone and iPad, Android, a computer.
    pub install: [(&'static str, &'static str); 3],
}

/// The texts of a language.
pub fn texts(lang: Lang) -> &'static Foot {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
        Lang::Es => &ES,
        Lang::De => &DE,
        Lang::Pt => &PT,
        Lang::Zh => &ZH,
        Lang::It => &IT,
        Lang::Ja => &JA,
    }
}

const FR: Foot = Foot {
    heads: ["Le site", "Ressources", "Du même auteur", "Informations légales", "Langues"],
    links: ["Signaler un problème", "Nouveautés", "Plan du site"],
    legal: "Mentions légales et confidentialité",
    legal_lead: "Qui publie ce site, et ce qu'il garde de vous : rien.",
    legal_parts: [
        (
            "Éditeur",
            &[
                "Rythme et ce site sont conçus et développés par Maxime Nathan Lestage. Pour toute question, ouvrez une demande sur le dépôt du projet.",
            ],
        ),
        (
            "Hébergeur",
            &["Le site est hébergé par GitHub Pages : GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis."],
        ),
        (
            "Licence",
            &[
                "© 2026 Maxime Nathan Lestage. Tous droits réservés. Utiliser Rythme est gratuit, et vos programmes sont à vous. Copier, modifier ou redistribuer Rythme demande un accord écrit : voir la licence.",
            ],
        ),
        (
            "Ce qui reste sur votre appareil",
            &[
                "La langue et le thème choisis, le programme écrit dans le playground, et une copie des pages pour marcher sans connexion. Le playground exécute vos programmes dans votre navigateur.",
                "Rien de tout cela n'est envoyé à l'auteur. Pour tout effacer, supprimez les données de ce site dans les réglages de votre navigateur.",
            ],
        ),
        (
            "Ce que d'autres reçoivent",
            &[
                "Le site n'a ni publicité ni mesure d'audience. Les polices viennent de Google Fonts : à leur téléchargement, Google reçoit votre adresse IP. GitHub, l'hébergeur, la reçoit aussi.",
            ],
        ),
    ],
    install: [
        ("iPhone et iPad", "dans Safari, touchez Partager, puis « Sur l'écran d'accueil »."),
        ("Android", "dans Chrome, ouvrez le menu ⋮, puis « Installer l'application »."),
        ("Ordinateur", "dans Chrome ou Edge, cliquez l'icône d'installation de la barre d'adresse."),
    ],
};

const EN: Foot = Foot {
    heads: ["The site", "Resources", "By the same author", "Legal", "Languages"],
    links: ["Report an issue", "What's new", "Site map"],
    legal: "Legal notice and privacy",
    legal_lead: "Who publishes this site, and what it keeps about you: nothing.",
    legal_parts: [
        (
            "Publisher",
            &[
                "Rythme and this site are designed and developed by Maxime Nathan Lestage. For any question, open an issue on the project's repository.",
            ],
        ),
        ("Host", &["The site is hosted by GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA."]),
        (
            "License",
            &[
                "© 2026 Maxime Nathan Lestage. All rights reserved. Using Rythme is free, and your programs are yours. Copying, changing or redistributing Rythme needs a written agreement: see the license.",
            ],
        ),
        (
            "What stays on your device",
            &[
                "The language and the theme you chose, the program written in the playground, and a copy of the pages to work without a connection. The playground runs your programs in your browser.",
                "None of it is sent to the author. To erase everything, delete the data of this site in your browser's settings.",
            ],
        ),
        (
            "What others receive",
            &[
                "The site has no advertising and no analytics. The fonts come from Google Fonts: when they are downloaded, Google receives your IP address. GitHub, the host, receives it too.",
            ],
        ),
    ],
    install: [
        ("iPhone and iPad", "in Safari, tap Share, then “Add to Home Screen”."),
        ("Android", "in Chrome, open the ⋮ menu, then “Install app”."),
        ("Computer", "in Chrome or Edge, click the install icon in the address bar."),
    ],
};

const ES: Foot = Foot {
    heads: ["El sitio", "Recursos", "Del mismo autor", "Información legal", "Idiomas"],
    links: ["Informar de un problema", "Novedades", "Mapa del sitio"],
    legal: "Aviso legal y privacidad",
    legal_lead: "Quién publica este sitio y qué guarda de ti: nada.",
    legal_parts: [
        (
            "Editor",
            &[
                "Rythme y este sitio están diseñados y desarrollados por Maxime Nathan Lestage. Para cualquier pregunta, abre una incidencia en el repositorio del proyecto.",
            ],
        ),
        (
            "Alojamiento",
            &[
                "El sitio está alojado en GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Estados Unidos.",
            ],
        ),
        (
            "Licencia",
            &[
                "© 2026 Maxime Nathan Lestage. Todos los derechos reservados. Usar Rythme es gratis y tus programas son tuyos. Copiar, modificar o redistribuir Rythme requiere un acuerdo por escrito: consulta la licencia.",
            ],
        ),
        (
            "Lo que queda en tu dispositivo",
            &[
                "El idioma y el tema elegidos, el programa escrito en el playground y una copia de las páginas para funcionar sin conexión. El playground ejecuta tus programas en tu navegador.",
                "Nada de eso se envía al autor. Para borrarlo todo, elimina los datos de este sitio en los ajustes de tu navegador.",
            ],
        ),
        (
            "Lo que reciben otros",
            &[
                "El sitio no tiene publicidad ni medición de audiencia. Las fuentes vienen de Google Fonts: al descargarlas, Google recibe tu dirección IP. GitHub, que aloja el sitio, también la recibe.",
            ],
        ),
    ],
    install: [
        ("iPhone y iPad", "en Safari, toca Compartir y luego «Añadir a pantalla de inicio»."),
        ("Android", "en Chrome, abre el menú ⋮ y luego «Instalar aplicación»."),
        ("Ordenador", "en Chrome o Edge, haz clic en el icono de instalación de la barra de direcciones."),
    ],
};

const DE: Foot = Foot {
    heads: ["Die Website", "Ressourcen", "Vom selben Autor", "Rechtliches", "Sprachen"],
    links: ["Problem melden", "Neuigkeiten", "Sitemap"],
    legal: "Impressum und Datenschutz",
    legal_lead: "Wer diese Website veröffentlicht und was sie über dich speichert: nichts.",
    legal_parts: [
        (
            "Herausgeber",
            &[
                "Rythme und diese Website wurden von Maxime Nathan Lestage entworfen und entwickelt. Bei Fragen eröffne ein Issue im Repository des Projekts.",
            ],
        ),
        ("Hosting", &["Die Website liegt bei GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA."]),
        (
            "Lizenz",
            &[
                "© 2026 Maxime Nathan Lestage. Alle Rechte vorbehalten. Rythme zu benutzen ist kostenlos, und deine Programme gehören dir. Rythme zu kopieren, zu ändern oder weiterzugeben braucht eine schriftliche Zustimmung: siehe die Lizenz.",
            ],
        ),
        (
            "Was auf deinem Gerät bleibt",
            &[
                "Die gewählte Sprache und das Farbschema, das Programm aus dem Playground und eine Kopie der Seiten, damit alles ohne Verbindung funktioniert. Der Playground führt deine Programme in deinem Browser aus.",
                "Nichts davon wird an den Autor gesendet. Um alles zu löschen, entferne die Daten dieser Website in den Einstellungen deines Browsers.",
            ],
        ),
        (
            "Was andere erhalten",
            &[
                "Die Website hat weder Werbung noch Besucherstatistik. Die Schriften kommen von Google Fonts: Beim Herunterladen erhält Google deine IP-Adresse. GitHub, der Host, erhält sie ebenfalls.",
            ],
        ),
    ],
    install: [
        ("iPhone und iPad", "tippe in Safari auf Teilen, dann auf „Zum Home-Bildschirm“."),
        ("Android", "öffne in Chrome das Menü ⋮, dann „App installieren“."),
        ("Computer", "klicke in Chrome oder Edge auf das Installationssymbol in der Adressleiste."),
    ],
};

const PT: Foot = Foot {
    heads: ["O site", "Recursos", "Do mesmo autor", "Informações legais", "Idiomas"],
    links: ["Relatar um problema", "Novidades", "Mapa do site"],
    legal: "Aviso legal e privacidade",
    legal_lead: "Quem publica este site e o que ele guarda sobre você: nada.",
    legal_parts: [
        (
            "Editor",
            &[
                "O Rythme e este site foram concebidos e desenvolvidos por Maxime Nathan Lestage. Para qualquer dúvida, abra uma issue no repositório do projeto.",
            ],
        ),
        (
            "Hospedagem",
            &["O site é hospedado no GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Estados Unidos."],
        ),
        (
            "Licença",
            &[
                "© 2026 Maxime Nathan Lestage. Todos os direitos reservados. Usar o Rythme é gratuito, e os seus programas são seus. Copiar, modificar ou redistribuir o Rythme exige um acordo por escrito: veja a licença.",
            ],
        ),
        (
            "O que fica no seu dispositivo",
            &[
                "O idioma e o tema escolhidos, o programa escrito no playground e uma cópia das páginas para funcionar sem conexão. O playground executa os seus programas no seu navegador.",
                "Nada disso é enviado ao autor. Para apagar tudo, exclua os dados deste site nas configurações do navegador.",
            ],
        ),
        (
            "O que outros recebem",
            &[
                "O site não tem publicidade nem medição de audiência. As fontes vêm do Google Fonts: ao baixá-las, o Google recebe o seu endereço IP. O GitHub, que hospeda o site, também o recebe.",
            ],
        ),
    ],
    install: [
        ("iPhone e iPad", "no Safari, toque em Compartilhar e depois em “Adicionar à Tela de Início”."),
        ("Android", "no Chrome, abra o menu ⋮ e depois “Instalar app”."),
        ("Computador", "no Chrome ou no Edge, clique no ícone de instalação na barra de endereço."),
    ],
};

const ZH: Foot = Foot {
    heads: ["网站", "资源", "同一作者的项目", "法律信息", "语言"],
    links: ["报告问题", "更新内容", "网站地图"],
    legal: "法律声明与隐私",
    legal_lead: "谁发布本网站，以及它保存了您的哪些信息：没有。",
    legal_parts: [
        ("发布者", &["Rythme 和本网站由 Maxime Nathan Lestage 设计和开发。如有任何问题，请在项目仓库中提交 issue。"]),
        ("托管", &["本网站由 GitHub Pages 托管：GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA。"]),
        (
            "许可证",
            &[
                "© 2026 Maxime Nathan Lestage。保留所有权利。使用 Rythme 是免费的，您的程序属于您。复制、修改或再分发 Rythme 需要书面许可：请参阅许可证。",
            ],
        ),
        (
            "保存在您设备上的内容",
            &[
                "您选择的语言和主题、在 playground 中编写的程序，以及供离线使用的页面副本。playground 在您的浏览器中运行您的程序。",
                "这些内容都不会发送给作者。要全部清除，请在浏览器设置中删除本网站的数据。",
            ],
        ),
        (
            "其他方收到的内容",
            &["本网站没有广告，也没有访问统计。字体来自 Google Fonts：下载字体时，Google 会收到您的 IP 地址。托管方 GitHub 也会收到。"],
        ),
    ],
    install: [
        ("iPhone 和 iPad", "在 Safari 中点按“共享”，然后点按“添加到主屏幕”。"),
        ("Android", "在 Chrome 中打开 ⋮ 菜单，然后选择“安装应用”。"),
        ("电脑", "在 Chrome 或 Edge 中，点击地址栏中的安装图标。"),
    ],
};

const IT: Foot = Foot {
    heads: ["Il sito", "Risorse", "Dello stesso autore", "Informazioni legali", "Lingue"],
    links: ["Segnala un problema", "Novità", "Mappa del sito"],
    legal: "Note legali e privacy",
    legal_lead: "Chi pubblica questo sito e che cosa conserva di te: niente.",
    legal_parts: [
        (
            "Editore",
            &[
                "Rythme e questo sito sono ideati e sviluppati da Maxime Nathan Lestage. Per qualsiasi domanda, apri una issue nel repository del progetto.",
            ],
        ),
        (
            "Hosting",
            &["Il sito è ospitato da GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Stati Uniti."],
        ),
        (
            "Licenza",
            &[
                "© 2026 Maxime Nathan Lestage. Tutti i diritti riservati. Usare Rythme è gratuito e i tuoi programmi sono tuoi. Copiare, modificare o ridistribuire Rythme richiede un accordo scritto: vedi la licenza.",
            ],
        ),
        (
            "Che cosa resta sul tuo dispositivo",
            &[
                "La lingua e il tema scelti, il programma scritto nel playground e una copia delle pagine per funzionare senza connessione. Il playground esegue i tuoi programmi nel tuo browser.",
                "Niente di tutto questo viene inviato all'autore. Per cancellare tutto, elimina i dati di questo sito nelle impostazioni del browser.",
            ],
        ),
        (
            "Che cosa ricevono altri",
            &[
                "Il sito non ha pubblicità né statistiche sui visitatori. I caratteri vengono da Google Fonts: quando vengono scaricati, Google riceve il tuo indirizzo IP. Lo riceve anche GitHub, che ospita il sito.",
            ],
        ),
    ],
    install: [
        ("iPhone e iPad", "in Safari, tocca Condividi, poi “Aggiungi alla schermata Home”."),
        ("Android", "in Chrome, apri il menu ⋮, poi “Installa app”."),
        ("Computer", "in Chrome o Edge, fai clic sull'icona di installazione nella barra degli indirizzi."),
    ],
};

const JA: Foot = Foot {
    heads: ["サイト", "リソース", "同じ作者のプロジェクト", "法的情報", "言語"],
    links: ["問題を報告", "更新情報", "サイトマップ"],
    legal: "法的表示とプライバシー",
    legal_lead: "このサイトの発行者と、あなたについて保存する情報：何もありません。",
    legal_parts: [
        (
            "発行者",
            &[
                "Rythme とこのサイトは Maxime Nathan Lestage が設計・開発しています。ご質問は、プロジェクトのリポジトリで issue を作成してください。",
            ],
        ),
        (
            "ホスティング",
            &["このサイトは GitHub Pages で公開されています：GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA。"],
        ),
        (
            "ライセンス",
            &[
                "© 2026 Maxime Nathan Lestage. All rights reserved. Rythme は無料で使え、あなたのプログラムはあなたのものです。Rythme の複製、変更、再配布には書面による許可が必要です。ライセンスをご覧ください。",
            ],
        ),
        (
            "お使いの端末に残るもの",
            &[
                "選んだ言語とテーマ、playground で書いたプログラム、オフラインで使うためのページのコピーです。playground はプログラムをブラウザーの中で実行します。",
                "これらが作者に送られることはありません。すべて消すには、ブラウザーの設定でこのサイトのデータを削除してください。",
            ],
        ),
        (
            "第三者が受け取るもの",
            &[
                "このサイトには広告もアクセス解析もありません。フォントは Google Fonts から読み込むため、ダウンロード時に Google があなたの IP アドレスを受け取ります。ホスティング元の GitHub も受け取ります。",
            ],
        ),
    ],
    install: [
        ("iPhone と iPad", "Safari で「共有」をタップし、「ホーム画面に追加」を選びます。"),
        ("Android", "Chrome で ⋮ メニューを開き、「アプリをインストール」を選びます。"),
        ("パソコン", "Chrome または Edge で、アドレスバーのインストールアイコンをクリックします。"),
    ],
};

/// The page *Legal notice and privacy*.
pub fn legal(ctx: &Ctx) -> Page {
    let t = texts(ctx.lang());
    let parts = t.legal_parts.iter().enumerate().map(|(i, (title, texts))| {
        let part = section().child(h2().text(*title)).children(texts.iter().map(|text| p().text(*text)));
        match i {
            0 => part.child(p().child(external(a().href(format!("{REPO}/issues")).text(t.links[0])))),
            2 => part.child(p().child(external(a().href(format!("{REPO}/blob/master/LICENSE")).text(ctx.t().footer_license)))),
            _ => part,
        }
    });
    let content = main().class("page").child(page_head(t.legal, t.legal_lead)).child(div().class("prose legal").children(parts));
    layout(ctx, &format!("{} — Rythme", t.legal), t.legal_lead, content)
}
