<p align="center">
  <img src="assets/icons/app/shared/orbe.png" alt="Logo OrbeCad" width="128">
</p>

# OrbeCad

OrbeCad é um aplicativo desktop de CAD paramétrico 3D. Crie esboços, modele peças e organize as operações do projeto em uma linha do tempo.

## Instalação no Windows

Consulte a área de [Releases](../../releases) para baixar o instalador Windows x64 ou a edição portátil. No pacote portátil, extraia o ZIP e abra o executável do aplicativo.

## Abrir peças Solid Edge

No OrbeCad para Windows com o leitor incluído, selecione o arquivo `.par` em **Abrir**. A conversão roda localmente e traz para o projeto a geometria que o leitor consegue interpretar. Quando o arquivo tem apenas um perfil 2D compatível, o OrbeCad tenta abrir as curvas como esboço editável no plano XY. Restrições, recursos paramétricos originais e variantes de arquivo ainda não interpretadas pelo leitor ficam de fora. Em um build de desenvolvimento, coloque `cadmpeg.exe` ao lado do OrbeCad ou aponte `ORBE_CADMPEG` para o executável. Use a versão 0.7.0 do leitor distribuída pelo [projeto cadmpeg](https://github.com/cadmpeg/cadmpeg/releases/tag/v0.7.0).

## Compilação

O projeto usa Rust. O arquivo rust-toolchain.toml define a versão da ferramenta de compilação. O workflow OrbeCad Windows compila o aplicativo desktop e a CLI, gera o instalador e empacota a edição portátil.

## Desenvolvimento

O desenvolvimento e a manutenção desta versão do OrbeCad são conduzidos por DisneyMjr. Os avisos de licença e atribuição dos componentes utilizados estão em [ATTRIBUTION.md](ATTRIBUTION.md) e [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

Use **Relatar um erro** para abrir um rascunho no WhatsApp e revisar a mensagem antes de enviar.
