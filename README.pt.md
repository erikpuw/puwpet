<p align="center">
  <img src="assets/icon.svg" width="96" alt="Ícone do puwpet">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Um pequeno pet 3D que persegue o mouse no Windows.</b></p>

<p align="center">
  Quatro gatos e dois cães correm, rolam, pulam e cochilam ao lado do cursor.<br>
  Grátis. O instalador tem cerca de 1 MB.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <b>Português</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=Última" alt="Última versão" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="Um gato siamês e um husky perseguem o cursor, rolam, pulam sobre ele, ficam tontos, lambem a pata ou se coçam e depois dormem"></p>

<p align="center"><sub>O siamês à esquerda e o husky à direita seguem o mesmo mouse.</sub></p>

> **Baixe apenas do autor.** O puwpet é distribuído somente em [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet). Cópias de outros sites podem ter sido modificadas.

[Instalação](#instalação) · [Pets](#pets) · [Motor próprio](#motor-próprio) · [O que ele faz](#o-que-ele-faz) · [Configurações](#configurações) · [Bom saber](#bom-saber) · [Compilar](#compilar)

## Instalação

1. Baixe `puwpet-setup-v*-x64.exe` na [última versão](https://github.com/erikpuw/puwpet/releases/latest) e abra o arquivo.
2. Escolha seu idioma no canto superior direito.
3. Defina a pasta, os atalhos e se o puwpet deve iniciar com o Windows.
4. Clique em **Instalar** e depois em **Concluir**.

É necessário Windows 10 ou 11 de 64 bits. Instalar uma nova versão mantém suas configurações. Para remover o puwpet, abra a lista de aplicativos nas Configurações do Windows.

<details>
<summary>O Windows mostra um aviso?</summary>

O instalador não possui assinatura digital, então o Windows pode avisar antes de abrir. Se aparecer «Windows protected your PC», clique em **More info** e depois em **Run anyway**.

</details>

## Pets

<p align="center"><img src="assets/readme/pets.png" width="720" alt="Os seis pets em pé, correndo, sentados, dormindo, pulando, rolando e tontos"></p>

Todos os pets são desenhados em 3D e se viram para onde o mouse vai. Escolha gato siamês, preto, laranja ou frajola, corgi ou husky. Os cães mostram a língua quando sentam e todos abrem a boca ao miar ou latir.

## Motor próprio

O puwpet usa o puw3D-engine, nosso próprio motor 3D, para desenhar cada pet.

O corpo, o pelo, as sombras suaves e o balanço da cauda vêm desse motor. Ele já vem embutido no puwpet, então você não precisa instalar nada extra. O código-fonte não é público.

## O que ele faz

| Quando você | Seu pet |
|---|---|
| Move o mouse | Anda ou corre atrás e para ao lado |
| Rola o scroll | Se enrola e rola na direção da rolagem |
| Gira o mouse em círculos ou sacode forte | Fica tonto e cai com estrelinhas na cabeça |
| Sacode o mouse de leve | Fecha os olhos feliz e dá uma volta |
| Clica | Coloca uma pata no ponto e solta pequenos traços |
| Segura o botão esquerdo e arrasta | Pula no cursor e segura com as patas da frente |
| Digita no teclado | Senta com um tecladinho e digita junto |
| Segura Ctrl | Fica parado para você fazer carinho |
| Segura Ctrl e passa o mouse nele | Se aproxima e sobem corações; se continuar, pede carinho na barriga |
| Deixa o mouse parado | Senta, chama uma vez e olha ao redor. O gato lambe a pata; o cão se coça e gira. Depois se espreguiça e dorme |

Quando para, ele abana a cauda. Cauda, orelhas e bigodes balançam a cada movimento. O miado ou latido aparece em um balão no seu idioma. Basta mexer o mouse e ele volta a seguir você.

## Configurações

Clique no ícone do gato perto do relógio. Tudo muda na hora.

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="Janela de configurações do puwpet"></p>

Há três tamanhos e 11 idiomas: vietnamita, inglês, chinês simplificado, coreano, japonês, tailandês, russo, espanhol, português, alemão e francês.

O cursor vira um pequeno ponto preto. Para manter a seta branca, desative «Transformar cursor em ponto». A opção «Cores planas» deixa o visual mais cartoon.

A aba «Sobre» mostra a versão e traz botões para abrir o GitHub e o site.

## Bom saber

- Você continua clicando normalmente em tudo abaixo do pet.
- Em jogos e vídeos em tela cheia ele se esconde e o cursor normal volta.
- Para sair, clique com o botão direito no ícone do gato perto do relógio ou clique em «Sair» nas configurações.
- O puwpet não usa internet.
- Ao digitar, ele sabe apenas que uma tecla foi pressionada, nunca qual foi.

## Compilar

O código deste repositório não compila sozinho porque o puw3D-engine é privado. Para usar o puwpet, [baixe o instalador](https://github.com/erikpuw/puwpet/releases/latest).

## Licença

[MIT](LICENSE) para o código deste repositório. Não inclui o puw3D-engine. As bibliotecas usadas estão em [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Créditos

A ideia de um pet seguindo o mouse e vários movimentos vieram de [PetCursor](https://github.com/DivXPro/PetCursor) e [cat-cursor](https://github.com/brocketdesign/cat-cursor). O puwpet tem gráficos e código próprios. Nenhum desses projetos tem vínculo com o puwpet.
