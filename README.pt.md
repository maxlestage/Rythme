# Rythme

**Mais simples que Python, com um só jeito de escrever cada coisa: uma
pequena linguagem de programação, com ajuda em todo lugar.**
Os programas são arquivos que terminam em `.ry`. O interpretador é escrito em Rust.

O Rythme serve para scripts, arquivos, dados e ferramentas, não só para a web.
Ele trabalha com os seus programas em Python, Go, Rust ou Shell: inicia esses
programas, dá valores a eles e lê as respostas (`run`, `ask`,
`rythme help other_languages`).

*[English version →](README.md) · [Version française →](README.fr.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## Começar em 1 minuto

**1. Instalar** (Linux e macOS):

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

No Windows, no PowerShell:

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Escrever** `ola.ry`:

```rythme
idade = 36
print("Olá! Daqui a 10 anos: " + (idade + 10))   # Olá! Daqui a 10 anos: 46

if idade >= 18 then print("adulto")              # adulto

total = 0
for x in [1 2 3] do total += x                   # um laço em uma linha não precisa de `end`
print(total)                                     # 6
```

**3. Executar**: `rythme ola.ry`. Se algo estiver errado, o erro diz onde, por quê e como corrigir.

**4. Aprender**: `rythme learn` é um curso curto que corrige o que você digita, `rythme help` a ajuda curta, `rythme help essentials` as funções de que a maioria dos programas precisa. Nada para instalar: o [playground](https://maxlestage.github.io/Rythme/pt/) executa Rythme no seu navegador.

**Depois:** [o manual](docs/reference.md) · [os exemplos](examples/) · [Facile, para a web](https://github.com/maxlestage/Facile) (`rythme install facile`)

Este README é um resumo. As mensagens, a ajuda e as explicações do Rythme
existem em português (`--lang pt`), assim como o
[guia para professores](docs/teaching.pt.md); o
[manual de referência](docs/reference.md) completo está em inglês e em
francês. O site e o playground também estão
em português: <https://maxlestage.github.io/Rythme/pt/>.

```rythme
# As funções são valores: passe uma para outra, etapa por etapa.
fn quadrado(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # ficar com os números pares
  |> map(quadrado)        # elevar cada um ao quadrado
  |> sum                  # somá-los
  |> print                # 20
```

## Por que Rythme?

- **Mais simples que Python.** 18 palavras-chave. Sem classes, sem `null`,
  sem exceções: menos conceitos para aprender, menos bugs para procurar. E o
  que um iniciante espera funciona: `total = total + 1` ou `total += 1` muda
  um nome, `xs[0] = 9` uma parte do seu valor, `for` e `while` repetem, `break`
  sai de um laço, `return` de uma função.
- **Um só jeito de escrever cada coisa.** Uma chamada sempre tem parênteses
  (`print("olá")`), uma função sem nome é sempre `fn(x) = x * 2`, um valor
  passa de etapa em etapa com uma cadeia
  (`xs.filter(is_even).sum`) ou com `|>`, uma etapa por linha, e um laço é
  `for x in xs do ... end`. O que você lê no código dos outros é o que você
  aprendeu.
- **Fácil para quem vem do Ruby.** Nomes com `?` para suas próprias
  perguntas (`fn adulto?(p) = ...`), símbolos (`:ok`), `do ... end`.
  `rythme help ruby` dá o jeito Rythme de escrever o que você conhece do
  Ruby, e um hábito do Ruby (`xs.each do |x|`, `unless`, `"#{nome}"`) recebe
  um erro que mostra o que escrever; `rythme fix` o reescreve para você.
- **Tão poucas palavras quanto o REBOL.** Uma palavra lê um arquivo ou uma
  página web (`read("notas.txt")`, `read("https://example.com")`),
  `write_file` o escreve, e `rythme help rebol` mostra o que é igual e o que
  muda. E sem vírgulas: `[1 2 3]`, `f(a b)`, `{nome: "Ada" idade: 36}`.
- **Seguro como Rust.** Um valor que pode faltar é uma `Option` (`Some(x)` ou
  `None`); uma operação que pode falhar devolve um `Result` (`Ok(x)` ou
  `Err(e)`), e `?` repassa os erros para cima. O programa é verificado
  **antes** de rodar.
- **Ajuda em todo lugar.** Cada erro diz *onde* está, *por quê*, e *como*
  corrigi-lo. `rythme explain E003` explica cada código de erro,
  `rythme help` e `rythme learn` (um curso, passo a passo) ensinam a
  linguagem, e o servidor de linguagem (`rythme lsp`) leva a mesma ajuda para
  o seu editor.

É assim que um erro aparece, em português:

```
erro[E003]: nome desconhecido `idad`
 --> relatorio.ry:3:21
  |
3 |   print("idade: " + idad)
  |                     ^^^^ não definido
  |
  = ajuda: você quis dizer `idade`?
  = mais sobre este erro: `rythme explain E003`
```

```
erro[E001]: `null` não é usado no Rythme
 --> busca.ry:3:3
  |
3 |   null
  |   ^^^^ vem de outra linguagem
  |
  = ajuda: o Rythme não tem null: use `None` para "nenhum valor" e `Some(x)` para um valor
  = mais sobre este erro: `rythme explain E001`
```

## Instalar

**Linux e macOS:**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows** (PowerShell):

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**Com [Rust](https://rustup.rs), a partir do código-fonte:** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
Mais opções no [README em inglês](README.md#install).

## Usar

| Comando                     | O que faz                                        |
|-----------------------------|--------------------------------------------------|
| `rythme`                    | modo interativo: digite código, veja o resultado |
| `rythme ola.ry`             | executar um programa                             |
| `rythme run --watch ola.ry` | executá-lo de novo cada vez que você salva um dos seus arquivos |
| `rythme check ola.ry`       | encontrar os problemas sem executar o programa   |
| `rythme verify ola.ry`      | dizer quais promessas (`requires`, `ensures`...) estão provadas, sem executar o programa |
| `rythme profile ola.ry`     | dizer onde um programa gasta o tempo: as funções e as linhas que mais demoram |
| `rythme bench a.ry b.ry`    | dizer quanto tempo levam os programas e qual é o mais rápido |
| `rythme test ola.ry`        | executar os testes escritos no arquivo           |
| `rythme fmt ola.ry`         | dar ao código o seu layout oficial               |
| `rythme new ola`            | um projeto novo: `rythme.toml`, `src/`, `tests/` |
| `rythme install`            | instalar os pacotes do `rythme.toml`, do git ou de uma pasta ([manual](docs/reference.md#77-projects-and-packages)) |
| `rythme help [tema]`        | ajuda sobre um tema ou uma função (`rythme help listas`) |
| `rythme help --all`         | todos os comandos e temas (`rythme help` sozinho: a ajuda curta) |
| `rythme explain E003`       | explicar um código de erro                       |
| `rythme learn`              | um curso de 14 lições curtas, corrigidas na hora |
| `rythme steps fib.ry "fib(4)"` | o cálculo passo a passo                       |
| `rythme debug fib.ry`          | o depurador: pontos de parada, linha por linha, valores |

As mensagens ficam em português com `--lang pt` antes do comando, com
`RYTHME_LANG=pt`, ou automaticamente quando o idioma do sistema é o português
(`LANG=pt_BR.UTF-8`). As palavras-chave, os nomes das funções embutidas e os
comandos são os mesmos em todos os idiomas. No modo interativo, `:lang pt`
muda o idioma.

## Promessa de estabilidade

O Rythme segue o [versionamento semântico](https://semver.org/lang/pt-BR/). A
2.0 removeu os segundos nomes das funções (`rythme fix` reescreve um programa
da 1.x); a 2.1 e a 2.2 terminaram essa simplificação: os valores aparecem como
se escrevem (`[1 2]` e não `[1, 2]`), `for` é uma palavra-chave e entre
colchetes um espaço separa os valores (`[1 -2]` são dois números). A 3.0
removeu os segundos jeitos de escrever vindos do Ruby: os blocos (`do |x| ...
end`, `{ |x| ... }`), as chamadas sem parênteses (`print "olá"`), `unless` e
`#{x}` nos textos. Cada um agora é um erro (E028) que mostra o que escrever, e
`rythme fix` reescreve um programa da 2.x. A 4.0 aproximou a linguagem do que
um iniciante espera: um nome pode receber um novo valor (`total += 1`), os
laços mudam os nomes do código em volta deles, `while` e `return` existem, e
um laço em uma linha não precisa de `end`. Alguns programas da 3.x mudam de
sentido (um bloco que reutilizava um nome do código em volta dele agora o
muda): o [`CHANGELOG.md`](CHANGELOG.md) os lista. A 4.1 só acrescenta: `break` e
`continue`, valores padrão para os parâmetros, `xs[0] = 9`, `run` e `ask` para
trabalhar com outros programas. A 5.0 também só acrescenta: promessas
(`requires`, `ensures`, `invariant`, `where`) e `rythme verify`; nenhum programa
da 4.x precisa mudar. A partir da 5.0, em todas
as versões 5.x (5.0, 5.1, 5.2, 5.3, 5.4...), um programa que funciona continua
funcionando, com a mesma saída (para as mesmas entradas) e o mesmo código de
saída; os códigos de erro e de aviso (`E003`, `W004`...) mantêm o seu sentido;
o que for removido primeiro dá um aviso durante pelo menos uma versão menor
inteira, e só sai em uma 6.0. Podem mudar a redação das mensagens, o
desempenho e os avisos novos do `rythme check`. Os detalhes estão no
[README em inglês](README.md#stability-promise) e o conteúdo de cada versão
em [`CHANGELOG.md`](CHANGELOG.md).

## Licença

O Rythme é proprietário: © 2026 Maxime Nathan Lestage, todos os direitos
reservados. Usar as versões oficiais é gratuito, e os programas que você escreve
são seus. Copiar, modificar ou redistribuir o Rythme exige uma autorização por
escrito: veja a [licença](LICENSE).

Concebido e desenvolvido por Maxime Nathan Lestage.
