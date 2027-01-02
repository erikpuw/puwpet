<p align="center">
  <img src="assets/icon.svg" width="96" alt="Icono de puwpet">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Una pequeña mascota 3D que persigue tu ratón en Windows.</b></p>

<p align="center">
  Cuatro gatos y dos perros corren, ruedan, saltan y duermen junto a tu cursor.<br>
  Gratis. El instalador pesa alrededor de 1 MB.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <b>Español</b> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=Última" alt="Última versión" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="Un gato siamés y un husky persiguen el puntero, ruedan, saltan sobre él, se marean, se lamen la pata o se rascan y luego se duermen"></p>

<p align="center"><sub>El siamés a la izquierda y el husky a la derecha siguen el mismo ratón.</sub></p>

> **Descárgalo solo del autor.** puwpet se publica únicamente en [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet). Las copias de otros sitios podrían haber sido modificadas.

[Instalación](#instalación) · [Mascotas](#mascotas) · [Motor propio](#motor-propio) · [Qué hace](#qué-hace) · [Ajustes](#ajustes) · [Bueno saber](#bueno-saber) · [Compilar](#compilar)

## Instalación

1. Descarga `puwpet-setup-v*-x64.exe` desde la [última versión](https://github.com/erikpuw/puwpet/releases/latest) y ábrelo.
2. Elige tu idioma en la esquina superior derecha.
3. Selecciona la carpeta, los accesos directos y si deseas iniciar con Windows.
4. Haz clic en **Instalar** y luego en **Finalizar**.

Necesitas Windows 10 u 11 de 64 bits. Al instalar una versión nueva se conservan tus ajustes. Para desinstalar puwpet, abre la lista de aplicaciones en la Configuración de Windows.

<details>
<summary>¿Windows muestra una advertencia?</summary>

El instalador no tiene firma digital, por lo que Windows puede preguntar antes de abrirlo. Si ves «Windows protected your PC», pulsa **More info** y luego **Run anyway**.

</details>

## Mascotas

<p align="center"><img src="assets/readme/pets.png" width="720" alt="Las seis mascotas de pie, corriendo, sentadas, durmiendo, saltando, rodando y mareadas"></p>

Cada mascota está hecha en 3D y gira hacia donde va tu ratón. Elige un gato siamés, negro, naranja o esmoquin, un corgi o un husky. Los perros sacan la lengua al sentarse y todas las mascotas abren la boca al maullar o ladrar.

## Motor propio

puwpet usa puw3D-engine, nuestro propio motor 3D, para dibujar cada mascota.

El cuerpo, el pelaje, las sombras suaves y el movimiento de la cola salen de este motor. Viene integrado en puwpet, así que no tienes que instalar nada más. Su código fuente es privado.

## Qué hace

| Cuando tú | Tu mascota |
|---|---|
| Mueves el ratón | Camina o corre detrás y se detiene a su lado |
| Usas la rueda del ratón | Se enrolla y rueda en la misma dirección |
| Haces círculos o agitas rápido el ratón | Se marea y se cae con estrellas sobre la cabeza |
| Agitas el ratón suavemente | Cierra los ojos feliz y da una vuelta |
| Haces clic | Pone una pata sobre el punto y salen pequeñas líneas |
| Mantienes clic izquierdo y arrastras | Salta sobre el puntero y lo sujeta con las patas delanteras |
| Escribes en el teclado | Se sienta con un teclado pequeño y teclea contigo |
| Mantienes Ctrl | Se queda quieta para que la acaricies |
| Mantienes Ctrl y la acaricias | Se acerca y suben corazones; si sigues, pide mimos en la panza |
| Dejas quieto el ratón | Se sienta, llama una vez y mira alrededor. Los gatos se lamen la pata; los perros se rascan y dan vueltas. Luego se estira y se duerme |

Al detenerse, mueve la cola. La cola, las orejas y los bigotes se balancean con cada movimiento. Su maullido o ladrido aparece en un globito en tu idioma. En cuanto mueves el ratón, vuelve a seguirte.

## Ajustes

Haz clic en el icono del gato junto al reloj. Todo cambia al instante.

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="Ventana de ajustes de puwpet"></p>

Hay tres tamaños y 11 idiomas: vietnamita, inglés, chino simplificado, coreano, japonés, tailandés, ruso, español, portugués, alemán y francés.

El cursor se convierte en un pequeño punto negro. Si prefieres la flecha blanca, desactiva «Convertir el puntero en punto». «Sombreado plano» le da un aspecto más de dibujo animado.

La sección «Acerca de» muestra la versión y botones para abrir GitHub y el sitio web.

## Bueno saber

- Puedes seguir haciendo clic en todo lo que esté debajo de tu mascota.
- Se oculta automáticamente en juegos y vídeos a pantalla completa, y vuelve el cursor normal.
- Para salir, haz clic derecho en el icono del gato junto al reloj o pulsa «Salir» en los ajustes.
- puwpet no usa internet.
- Al escribir, solo detecta que se pulsó una tecla, nunca cuál fue.

## Compilar

El código de este repositorio no puede compilarse solo porque puw3D-engine es privado. Para usar puwpet, [descarga el instalador](https://github.com/erikpuw/puwpet/releases/latest).

## Licencia

[MIT](LICENSE) para el código de este repositorio. No incluye puw3D-engine. Las bibliotecas utilizadas figuran en [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Créditos

La idea de una mascota que sigue al ratón y varios movimientos provienen de [PetCursor](https://github.com/DivXPro/PetCursor) y [cat-cursor](https://github.com/brocketdesign/cat-cursor). puwpet tiene sus propios gráficos y su propio código. Ninguno de esos proyectos está afiliado a puwpet.
