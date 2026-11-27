<div align="center">

<img src="assets/m355-side.png" alt="Marvo M355 Gaming Mouse" width="360" />

# M355 Studio

**Interface moderna, leve e portátil em Rust para o mouse gamer Marvo M355**

Criado por **[RD7 Void](https://github.com/RD7Void)**

![Platform](https://img.shields.io/badge/Windows-x64-DC2235?style=flat-square)
![Language](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-18191E?style=flat-square)
![Languages](https://img.shields.io/badge/Idiomas-PT--BR%20%7C%20EN%20%7C%20%E4%B8%AD%E6%96%87-7E1622?style=flat-square)
![Portable](https://img.shields.io/badge/Formato-Execut%C3%A1vel%20Port%C3%A1til-24262E?style=flat-square)

</div>

---

## Sobre o Projeto

Sou fã da **Marvo** e criei o **M355 Studio** porque queria atualizar e modernizar a interface do software original do **Marvo M355**, trazendo um visual contemporâneo, fluido e responsivo sem perder o controle direto do hardware — tudo empacotado em um único executável portátil para Windows x64.

> Projeto independente feito de fã da Marvo para a comunidade. Todos os créditos da criação desta versão são de **RD7 Void**.

---

## Preview da Interface

<div align="center">
  <img src="assets/studio-preview.png" alt="M355 Studio — Interface Real" width="860" />
</div>

<br />

<div align="center">
  <img src="assets/m355-top.png" alt="Marvo M355 Vista Superior" width="260" />
</div>

---

## Especificações & Configurações do Periférico (Marvo M355)

| Recurso | Detalhes |
| --- | --- |
| **Identificador USB (HID)** | `VID 30FA` / `PID 1340` |
| **Taxa de Polling (USB)** | `125 Hz`, `250 Hz`, `500 Hz` e `1000 Hz` (gravado no hardware) |
| **Estágios de DPI** | 4 estágios configuráveis (`200` a `7200 DPI`, 17 níveis) com ativação/desativação individual |
| **Botões Programáveis** | 9 botões físicos com remapeamento direto e menu lateral categorizado |
| **Intervalo de Disparo (Fire)** | Ajustável de `8 ms` a `296 ms` em passos de `8 ms` |
| **Ponteiro (Windows)** | Velocidade `1–20` e modo de precisão (*Precisão padrão* / *Aprimorar precisão*) |
| **Roda de Rolagem (Windows)** | Linhas por rolagem (`1–100`) ou modo *Rolagem por página* |

---

## O que tem no Software

- **Design Moderno & Efeitos Interativos:**
  - Cards translúcidos em **Liquid Glass** com brilho degradê reativo ao cursor em todo o contorno.
  - Fundo animado **Silk Waves** em vermelho carmesim interativo com o movimento do mouse.
  - Efeito **Vapor Type** nos títulos com fonte estilo cyberpunk (*Chakra Petch Bold*) e **Arc Cursor** vermelho com faíscas elétricas.
  - **Barra lateral retrátil** no hover, cantos arredondados nativos no Windows e navegação sem scroll desnecessário.
- **Sistema Multi-idioma + Tela de Boas-vindas:**
  - Suporte completo para **Português (BR)**, **English** e **中文 (Chinês Simplificado)** com troca instantânea na barra superior.
  - Tela de boas-vindas na primeira inicialização destacando a autoria de **RD7 Void**.
- **Aba Botões Completa:**
  - Layout em 3 colunas com o diagrama numerado do M355 ao centro.
  - Menu lateral completo sem scroll com as categorias legadas: **Estendido**, **Mídia**, **Macro**, **Atalhos**, **Modo**, **PUBG** (11 perfis de armas/miras) e **Converter K1 em macro**.
- **Aba Macros com Pastas e Presets do PUBG:**
  - Árvore de pastas e subpastas (`+ Pasta` e `+ Criar`), gravação de teclas/intervalos, inserção de pausa (`50 ms`), edição e remoção.
  - Já vem pré-carregado com os **7 presets originais de PUBG** (`Mirror`, `Run`, `Map`, `Snipe hotkey`, `Rescue`, `Knife` e `Grenade`).
- **Aba Perfis com Importar e Exportar:**
  - Crie, renomeie, duplique e remova quantos perfis quiser.
  - **Exportar** e **Importar** perfis em `.json` com diálogo nativo do Windows.
- **Modos Extras via Linha de Comando:**
  - `M355 Studio.exe` — Interface moderna padrão (**RD7 Void Edition**).
  - `M355 Studio.exe --original` — Interface com as skins originais do utilitário legado.
  - `M355 Studio.exe --studio` — Painel técnico com diagnóstico HID USB e leitura de perfis legados.

---

## Download

Baixe o executável portátil `M355 Studio.exe` diretamente na aba **[Releases](https://github.com/RD7Void/M355-Studio/releases)** — não precisa instalar, basta executar.

As preferências, perfis e macros são salvos automaticamente em `%LOCALAPPDATA%\M355Studio\`.

---

## Como Compilar

Requisitos: **Rust** (alvo `x86_64-pc-windows-msvc`) e **Windows SDK** (`rc.exe` para o ícone embutido).

```powershell
cargo build --release
```

O executável será gerado em `target\release\m355-studio.exe`.

---

## Usar como Skill

Este repositório também inclui um arquivo [`SKILL.md`](SKILL.md) completo (`m355-studio-builder`), permitindo que agentes de IA recriem, estendam ou adaptem o **M355 Studio** e o protocolo HID do Marvo M355 automaticamente.

## Créditos

Desenvolvido e redesenhado por **RD7 Void** — fã da **Marvo**, criado para dar uma nova vida e uma interface moderna ao **Marvo M355 Gaming Mouse**.
