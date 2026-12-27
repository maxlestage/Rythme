//! The programs of `examples/`, built into the site with what they print (the `.out`
//! files that `cargo test` checks at the root of the repository).

use crate::i18n::{COUNT, Lang};

pub struct Example {
    /// The file name without `.ry`, also the anchor on the examples page.
    pub name: &'static str,
    pub code: &'static str,
    pub output: &'static str,
    /// What the example shows, in every language (`Lang::pick`).
    about: [&'static str; COUNT],
}

impl Example {
    pub fn about(&self, lang: Lang) -> &'static str {
        lang.pick(self.about)
    }

    /// Run with `rythme test` in the playground.
    pub fn is_test(&self) -> bool {
        self.name == "testing"
    }
}

/// `example!(name, [fr, en, es, de, pt, zh, it, ja])`.
macro_rules! example {
    ($name:literal, $about:expr) => {
        Example {
            name: $name,
            code: include_str!(concat!("../../examples/", $name, ".ry")),
            output: include_str!(concat!("../../examples/", $name, ".out")),
            about: $about,
        }
    };
}

/// In the order of the README.
pub const EXAMPLES: &[Example] = &[
    example!(
        "hello",
        [
            "le premier programme classique",
            "the classic first program",
            "el clásico primer programa",
            "das klassische erste Programm",
            "o clássico primeiro programa",
            "经典的第一个程序",
            "il classico primo programma",
            "定番の最初のプログラム",
        ]
    ),
    example!(
        "fizzbuzz",
        [
            "match sur une liste, intervalles, each",
            "match on a list, ranges, each",
            "match sobre una lista, rangos, each",
            "match auf einer Liste, Bereiche, each",
            "match em uma lista, intervalos, each",
            "对列表做 match、区间、each",
            "match su una lista, intervalli, each",
            "リストに対する match、範囲、each",
        ]
    ),
    example!(
        "loops",
        [
            "boucles for : décomposer chaque élément, un dictionnaire, des boucles imbriquées",
            "for loops: taking each element apart, a dict, loops inside loops",
            "bucles for: descomponer cada elemento, un diccionario, bucles anidados",
            "for-Schleifen: jedes Element zerlegen, ein Dict, Schleifen in Schleifen",
            "laços for: decompor cada elemento, um dicionário, laços aninhados",
            "for 循环：拆开每个元素、字典、嵌套循环",
            "cicli for: scomporre ogni elemento, un dizionario, cicli annidati",
            "for ループ：各要素の分解、辞書、入れ子のループ",
        ]
    ),
    example!(
        "fibonacci",
        [
            "définitions par cas, appels terminaux, documentation ##",
            "definitions by case, tail calls, ## docs",
            "definiciones por casos, llamadas de cola, documentación ##",
            "Definitionen pro Fall, Endaufrufe, ##-Dokumentation",
            "definições por caso, chamadas de cauda, documentação ##",
            "按情况定义、尾调用、## 文档",
            "definizioni per caso, chiamate in coda, documentazione ##",
            "ケースごとの定義、末尾呼び出し、## ドキュメント",
        ]
    ),
    example!(
        "shapes",
        [
            "vos propres types, gardes, sort_by",
            "your own types, guards, sort_by",
            "tus propios tipos, guardas, sort_by",
            "eigene Typen, Wächter, sort_by",
            "seus próprios tipos, guardas, sort_by",
            "自定义类型、守卫、sort_by",
            "i tuoi tipi, guardie, sort_by",
            "独自の型、ガード、sort_by",
        ]
    ),
    example!(
        "quicksort",
        [
            "motifs de listes, filter, + sur les listes",
            "list patterns, filter, + on lists",
            "patrones de listas, filter, + sobre listas",
            "Listenmuster, filter, + auf Listen",
            "padrões de listas, filter, + em listas",
            "列表模式、filter、列表上的 +",
            "pattern sulle liste, filter, + sulle liste",
            "リストのパターン、filter、リストの +",
        ]
    ),
    example!(
        "words",
        [
            "traitement de texte, group_by, enregistrements",
            "text processing, group_by, records",
            "procesamiento de texto, group_by, registros",
            "Textverarbeitung, group_by, Records",
            "processamento de texto, group_by, registros",
            "文本处理、group_by、记录",
            "elaborazione di testi, group_by, record",
            "テキスト処理、group_by、レコード",
        ]
    ),
    example!(
        "cipher",
        [
            "le chiffre de César : char_code, char, compter les lettres",
            "the Caesar cipher: char_code, char, counting letters",
            "el cifrado César: char_code, char, contar letras",
            "die Caesar-Verschlüsselung: char_code, char, Buchstaben zählen",
            "a cifra de César: char_code, char, contar letras",
            "凯撒密码：char_code、char、统计字母",
            "il cifrario di Cesare: char_code, char, contare le lettere",
            "シーザー暗号：char_code、char、文字を数える",
        ]
    ),
    example!(
        "results",
        [
            "Option, Result et ?",
            "Option, Result and ?",
            "Option, Result y ?",
            "Option, Result und ?",
            "Option, Result e ?",
            "Option、Result 和 ?",
            "Option, Result e ?",
            "Option、Result、?",
        ]
    ),
    example!(
        "students",
        [
            "enregistrements, mise à jour, regroupements, moyennes",
            "records, record update, grouping, averages",
            "registros, actualización, agrupaciones, promedios",
            "Records, Aktualisierung, Gruppierung, Durchschnitte",
            "registros, atualização, agrupamentos, médias",
            "记录、记录更新、分组、平均值",
            "record, aggiornamento di record, raggruppamenti, medie",
            "レコード、レコードの更新、グループ分け、平均",
        ]
    ),
    example!(
        "library",
        [
            "des listes d'enregistrements, |> d'étape en étape, for, noms en ?, symboles",
            "lists of records, |> from step to step, for, names ending with ?, symbols",
            "listas de registros, |> de paso en paso, for, nombres terminados en ?, símbolos",
            "Listen von Records, |> von Schritt zu Schritt, for, Namen mit ? am Ende, Symbole",
            "listas de registros, |> de etapa em etapa, for, nomes terminados em ?, símbolos",
            "记录的列表、用 |> 一步一步传值、for、以 ? 结尾的名字、符号",
            "liste di record, |> di passo in passo, for, nomi che finiscono con ?, simboli",
            "レコードのリスト、|> でステップごとに渡す、for、? で終わる名前、シンボル",
        ]
    ),
    example!(
        "bibliotheque",
        [
            "une bibliothèque en français : enchaînements avec . et avec |>, for, un test",
            "a library in French: chains with . and with |>, for, a test",
            "una biblioteca en francés: cadenas con . y con |>, for, un test",
            "eine Bibliothek auf Französisch: Ketten mit . und mit |>, for, ein Test",
            "uma biblioteca em francês: cadeias com . e com |>, for, um teste",
            "一个法语的图书馆：用 . 和 |> 链式调用、for、一个测试",
            "una biblioteca in francese: catene con . e con |>, for, un test",
            "フランス語の図書館：. と |> のチェーン、for、テスト",
        ]
    ),
    example!(
        "sales",
        [
            "un rapport : scan, colonnes alignées avec pad_left, windows, chunks, JSON",
            "a report: scan, columns lined up with pad_left, windows, chunks, JSON",
            "un informe: scan, columnas alineadas con pad_left, windows, chunks, JSON",
            "ein Bericht: scan, mit pad_left ausgerichtete Spalten, windows, chunks, JSON",
            "um relatório: scan, colunas alinhadas com pad_left, windows, chunks, JSON",
            "一份报表：scan、用 pad_left 对齐的列、windows、chunks、JSON",
            "un resoconto: scan, colonne allineate con pad_left, windows, chunks, JSON",
            "レポート：scan、pad_left でそろえた列、windows、chunks、JSON",
        ]
    ),
    example!(
        "calendar",
        [
            "des dates : la page d'un mois, des textes ISO 8601, days_between, add_days",
            "dates: the page of a month, ISO 8601 texts, days_between, add_days",
            "fechas: la página de un mes, textos ISO 8601, days_between, add_days",
            "Daten: das Blatt eines Monats, ISO-8601-Texte, days_between, add_days",
            "datas: a página de um mês, textos ISO 8601, days_between, add_days",
            "日期：一个月的日历页、ISO 8601 文本、days_between、add_days",
            "date: la pagina di un mese, testi ISO 8601, days_between, add_days",
            "日付：1 か月のカレンダー、ISO 8601 のテキスト、days_between、add_days",
        ]
    ),
    example!(
        "logs",
        [
            "lire un journal avec des regex : named_captures, matches, find_all, replace_all, format_number",
            "reading a log with regexes: named_captures, matches, find_all, replace_all, format_number",
            "leer un registro con regex: named_captures, matches, find_all, replace_all, format_number",
            "ein Protokoll mit Regex lesen: named_captures, matches, find_all, replace_all, format_number",
            "ler um log com regex: named_captures, matches, find_all, replace_all, format_number",
            "用正则表达式读日志：named_captures、matches、find_all、replace_all、format_number",
            "leggere un log con le regex: named_captures, matches, find_all, replace_all, format_number",
            "正規表現でログを読む：named_captures、matches、find_all、replace_all、format_number",
        ]
    ),
    example!(
        "grades",
        [
            "les notes d'un tableur : csv_records avec « ; », csv_format, un tirage répétable avec random_seed",
            "grades from a spreadsheet: csv_records with `;`, csv_format, a repeatable draw with random_seed",
            "notas de una hoja de cálculo: csv_records con «;», csv_format, un sorteo repetible con random_seed",
            "Noten aus einer Tabellenkalkulation: csv_records mit „;“, csv_format, eine wiederholbare Ziehung mit random_seed",
            "notas de uma planilha: csv_records com “;”, csv_format, um sorteio repetível com random_seed",
            "电子表格里的成绩：用“;”的 csv_records、csv_format、用 random_seed 可重复的抽签",
            "voti da un foglio di calcolo: csv_records con `;`, csv_format, un'estrazione ripetibile con random_seed",
            "表計算ソフトの成績：`;` 区切りの csv_records、csv_format、random_seed による再現できる抽選",
        ]
    ),
    example!(
        "report",
        [
            "un tableau écrit avec des spécifications de format et center, tally, most_common, sort_by_desc, un motif de date, word_wrap",
            "a table written with format specs and center, tally, most_common, sort_by_desc, a date pattern, word_wrap",
            "una tabla escrita con especificaciones de format y center, tally, most_common, sort_by_desc, un patrón de fecha, word_wrap",
            "eine Tabelle mit format-Angaben und center, tally, most_common, sort_by_desc, ein Datumsmuster, word_wrap",
            "uma tabela escrita com especificações de format e center, tally, most_common, sort_by_desc, um padrão de data, word_wrap",
            "用 format 格式说明和 center 写出的表格、tally、most_common、sort_by_desc、日期模式、word_wrap",
            "una tabella scritta con specifiche di formato e center, tally, most_common, sort_by_desc, un modello di data, word_wrap",
            "書式指定と center で書いた表、tally、most_common、sort_by_desc、日付のパターン、word_wrap",
        ]
    ),
    example!(
        "tidy",
        [
            "ranger les fichiers d'un dossier : temp_folder, list_folder, move_file, find_files, une valeur par défaut",
            "tidying the files of a folder: temp_folder, list_folder, move_file, find_files, a default value",
            "ordenar los archivos de una carpeta: temp_folder, list_folder, move_file, find_files, un valor por defecto",
            "die Dateien eines Ordners aufräumen: temp_folder, list_folder, move_file, find_files, ein Standardwert",
            "arrumar os arquivos de uma pasta: temp_folder, list_folder, move_file, find_files, um valor padrão",
            "整理文件夹中的文件：temp_folder、list_folder、move_file、find_files、一个默认值",
            "riordinare i file di una cartella: temp_folder, list_folder, move_file, find_files, un valore predefinito",
            "フォルダーのファイルを整理する：temp_folder、list_folder、move_file、find_files、デフォルト値",
        ]
    ),
    example!(
        "tree",
        [
            "un type récursif : arbre binaire de recherche",
            "a recursive type: binary search tree",
            "un tipo recursivo: árbol binario de búsqueda",
            "ein rekursiver Typ: binärer Suchbaum",
            "um tipo recursivo: árvore binária de busca",
            "递归类型：二叉搜索树",
            "un tipo ricorsivo: albero binario di ricerca",
            "再帰的な型：二分探索木",
        ]
    ),
    example!(
        "primes",
        [
            "un crible récursif, all, and",
            "a recursive sieve, all, and",
            "una criba recursiva, all, and",
            "ein rekursives Sieb, all, and",
            "um crivo recursivo, all, and",
            "递归筛法、all、and",
            "un crivello ricorsivo, all, and",
            "再帰的なふるい、all、and",
        ]
    ),
    example!(
        "testing",
        ["les blocs test", "test blocks", "los bloques test", "test-Blöcke", "os blocos test", "test 块", "blocchi test", "test ブロック",]
    ),
    example!(
        "bonjour",
        [
            "des noms avec des accents",
            "names with accents",
            "nombres con acentos",
            "Namen mit Akzenten",
            "nomes com acentos",
            "带重音符号的名字",
            "nomi con accenti",
            "アクセント付きの名前",
        ]
    ),
    example!(
        "linear_regression",
        [
            "régression linéaire par descente de gradient : gradient, scan, plot",
            "linear regression by gradient descent: gradient, scan, plot",
            "regresión lineal por descenso de gradiente: gradient, scan, plot",
            "lineare Regression mit Gradientenabstieg: gradient, scan, plot",
            "regressão linear por descida do gradiente: gradient, scan, plot",
            "用梯度下降做线性回归：gradient、scan、plot",
            "regressione lineare con la discesa del gradiente: gradient, scan, plot",
            "勾配降下法による線形回帰：gradient、scan、plot",
        ]
    ),
    example!(
        "perceptron",
        [
            "un perceptron, le premier neurone artificiel : dot, vector_add, fold",
            "a perceptron, the first artificial neuron: dot, vector_add, fold",
            "un perceptrón, la primera neurona artificial: dot, vector_add, fold",
            "ein Perzeptron, das erste künstliche Neuron: dot, vector_add, fold",
            "um perceptron, o primeiro neurônio artificial: dot, vector_add, fold",
            "感知机，第一个人工神经元：dot、vector_add、fold",
            "un percettrone, il primo neurone artificiale: dot, vector_add, fold",
            "パーセプトロン、最初の人工ニューロン：dot、vector_add、fold",
        ]
    ),
    example!(
        "xor_network",
        [
            "un petit réseau de neurones apprend XOR : sigmoid, matmul, rétropropagation",
            "a small neural network learns XOR: sigmoid, matmul, backpropagation",
            "una pequeña red neuronal aprende XOR: sigmoid, matmul, retropropagación",
            "ein kleines neuronales Netz lernt XOR: sigmoid, matmul, Backpropagation",
            "uma pequena rede neural aprende XOR: sigmoid, matmul, retropropagação",
            "一个小型神经网络学习 XOR：sigmoid、matmul、反向传播",
            "una piccola rete neurale impara lo XOR: sigmoid, matmul, retropropagazione",
            "小さなニューラルネットワークが XOR を学ぶ：sigmoid、matmul、誤差逆伝播法",
        ]
    ),
    example!(
        "kmeans",
        [
            "k-moyennes : des groupes dans des points sans étiquettes, random_normal, argmin",
            "k-means: groups in points without labels, random_normal, argmin",
            "k-medias: grupos en puntos sin etiquetas, random_normal, argmin",
            "k-Means: Gruppen in Punkten ohne Beschriftung, random_normal, argmin",
            "k-médias: grupos em pontos sem rótulos, random_normal, argmin",
            "k 均值：在无标签的点中找出分组，random_normal、argmin",
            "k-means: gruppi in punti senza etichette, random_normal, argmin",
            "k 平均法：ラベルのない点のグループ、random_normal、argmin",
        ]
    ),
    example!(
        "knn",
        [
            "k plus proches voisins : nommer un fruit, train_test_split, norm",
            "k nearest neighbours: naming a fruit, train_test_split, norm",
            "k vecinos más cercanos: nombrar una fruta, train_test_split, norm",
            "k nächste Nachbarn: eine Frucht benennen, train_test_split, norm",
            "k vizinhos mais próximos: nomear uma fruta, train_test_split, norm",
            "k 近邻：识别水果，train_test_split、norm",
            "k vicini più prossimi: dare un nome a un frutto, train_test_split, norm",
            "k 近傍法：果物の名前を当てる、train_test_split、norm",
        ]
    ),
    example!(
        "naive_bayes",
        [
            "un classifieur bayésien naïf trie les spams : words, log, softmax",
            "a naive Bayes classifier sorts spam: words, log, softmax",
            "un clasificador bayesiano ingenuo separa el spam: words, log, softmax",
            "ein naiver Bayes-Klassifikator sortiert Spam: words, log, softmax",
            "um classificador bayesiano ingênuo separa o spam: words, log, softmax",
            "朴素贝叶斯分类器筛选垃圾消息：words、log、softmax",
            "un classificatore bayesiano ingenuo riconosce lo spam: words, log, softmax",
            "ナイーブベイズ分類器でスパムを見分ける：words、log、softmax",
        ]
    ),
    example!(
        "markov",
        [
            "une chaîne de Markov écrit des phrases : windows, group_by, random_choice_weighted",
            "a Markov chain writes sentences: windows, group_by, random_choice_weighted",
            "una cadena de Markov escribe frases: windows, group_by, random_choice_weighted",
            "eine Markow-Kette schreibt Sätze: windows, group_by, random_choice_weighted",
            "uma cadeia de Markov escreve frases: windows, group_by, random_choice_weighted",
            "马尔可夫链写句子：windows、group_by、random_choice_weighted",
            "una catena di Markov scrive frasi: windows, group_by, random_choice_weighted",
            "マルコフ連鎖が文を書く：windows、group_by、random_choice_weighted",
        ]
    ),
    example!(
        "tictactoe",
        [
            "le minimax joue parfaitement au morpion : récursion, set_at, max_by",
            "minimax plays tic-tac-toe perfectly: recursion, set_at, max_by",
            "minimax juega perfectamente al tres en raya: recursión, set_at, max_by",
            "Minimax spielt Tic-Tac-Toe perfekt: Rekursion, set_at, max_by",
            "o minimax joga jogo da velha perfeitamente: recursão, set_at, max_by",
            "极小化极大算法完美地下井字棋：递归、set_at、max_by",
            "minimax gioca a tris alla perfezione: ricorsione, set_at, max_by",
            "ミニマックスが三目並べを完璧に指す：再帰、set_at、max_by",
        ]
    ),
    example!(
        "pathfinding",
        [
            "le plus court chemin dans un labyrinthe : parcours en largeur, dict, put",
            "the shortest way through a maze: breadth-first search, dict, put",
            "el camino más corto en un laberinto: búsqueda en anchura, dict, put",
            "der kürzeste Weg durch ein Labyrinth: Breitensuche, dict, put",
            "o caminho mais curto num labirinto: busca em largura, dict, put",
            "迷宫中的最短路径：广度优先搜索、dict、put",
            "la strada più corta in un labirinto: ricerca in ampiezza, dict, put",
            "迷路の最短経路：幅優先探索、dict、put",
        ]
    ),
    example!(
        "genetic",
        [
            "un algorithme génétique fait évoluer une phrase : sélection, croisement, mutation",
            "a genetic algorithm evolves a sentence: selection, crossover, mutation",
            "un algoritmo genético hace evolucionar una frase: selección, cruce, mutación",
            "ein genetischer Algorithmus entwickelt einen Satz: Selektion, Kreuzung, Mutation",
            "um algoritmo genético faz evoluir uma frase: seleção, cruzamento, mutação",
            "遗传算法让一句话进化：选择、交叉、变异",
            "un algoritmo genetico fa evolvere una frase: selezione, incrocio, mutazione",
            "遺伝的アルゴリズムが文を進化させる：選択、交叉、突然変異",
        ]
    ),
    example!(
        "fourmi",
        [
            "la fourmi de Langton, une simulation : changer une partie d'une valeur, break, des valeurs par défaut",
            "Langton's ant, a simulation in French: changing a part of a value, break, default values",
            "la hormiga de Langton, una simulación en francés: cambiar una parte de un valor, break, valores por defecto",
            "Langtons Ameise, eine Simulation auf Französisch: einen Teil eines Werts ändern, break, Standardwerte",
            "a formiga de Langton, uma simulação em francês: mudar uma parte de um valor, break, valores padrão",
            "兰顿蚂蚁，一个用法语写的模拟：修改值的一部分、break、默认值",
            "la formica di Langton, una simulazione in francese: cambiare una parte di un valore, break, valori predefiniti",
            "ラングトンのアリ、フランス語で書いたシミュレーション：値の一部の変更、break、デフォルト値",
        ]
    ),
    example!(
        "snake",
        [
            "un jeu dans le terminal : read_key_timeout, draw_screen, style, un nouvel état à chaque pas",
            "a game in the terminal: read_key_timeout, draw_screen, style, a new state at each step",
            "un juego en la terminal: read_key_timeout, draw_screen, style, un estado nuevo en cada paso",
            "ein Spiel im Terminal: read_key_timeout, draw_screen, style, ein neuer Zustand bei jedem Schritt",
            "um jogo no terminal: read_key_timeout, draw_screen, style, um novo estado a cada passo",
            "终端里的游戏：read_key_timeout、draw_screen、style，每一步一个新状态",
            "un gioco nel terminale: read_key_timeout, draw_screen, style, un nuovo stato a ogni passo",
            "端末のゲーム：read_key_timeout、draw_screen、style、1 歩ごとに新しい状態",
        ]
    ),
    example!(
        "server",
        [
            "un tout petit serveur web : serve, une fonction testée sans aucun serveur, du JSON",
            "a tiny web server: serve, a handler tested without any server, JSON",
            "un servidor web diminuto: serve, una función probada sin ningún servidor, JSON",
            "ein winziger Webserver: serve, eine ohne Server getestete Funktion, JSON",
            "um servidor web minúsculo: serve, uma função testada sem nenhum servidor, JSON",
            "一个很小的 Web 服务器：serve、不需要服务器就能测试的函数、JSON",
            "un minuscolo server web: serve, una funzione provata senza alcun server, JSON",
            "とても小さな Web サーバー：serve、サーバーなしでテストする関数、JSON",
        ]
    ),
];

pub fn find(name: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|e| e.name == name)
}

/// `{"hello": "…code…", …}`: the menu of the playground.
pub fn json() -> String {
    let mut out = String::from("{");
    for (i, e) in EXAMPLES.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_string(e.name));
        out.push(':');
        out.push_str(&json_string(e.code));
    }
    out.push('}');
    out
}

/// A JSON string literal.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // `<` too, so that the JSON can never close a `<script>` element.
            c if (c as u32) < 0x20 || c == '<' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
