<p align="center">
  <img src="assets/icons/app/shared/orbe.png" alt="Logo OrbeCad" width="128">
</p>

# OrbeCad

OrbeCad é um aplicativo desktop de CAD paramétrico 3D. Crie esboços, modele peças e organize as operações do projeto em uma linha do tempo.

## Instalação no Windows

Consulte a área de [Releases](../../releases) para baixar o instalador Windows x64 ou a edição portátil. No pacote portátil, extraia o ZIP e abra o executável do aplicativo.

## Abrir peças Solid Edge

No OrbeCad para Windows com o leitor incluído, selecione o arquivo `.par` ou `.psm` em **Abrir**. A conversão roda localmente e traz para o projeto a geometria que o leitor consegue interpretar. O histórico paramétrico da peça original não é recuperado. Em um build de desenvolvimento, coloque `cadmpeg.exe` ao lado do OrbeCad ou aponte `ORBE_CADMPEG` para o executável. Use a versão 0.7.8 do leitor distribuída pelo [projeto cadmpeg](https://github.com/cadmpeg/cadmpeg/releases/tag/v0.7.8).

## Compilação

O projeto usa Rust. O arquivo rust-toolchain.toml define a versão da ferramenta de compilação. O workflow OrbeCad Windows compila o aplicativo desktop e a CLI, gera o instalador e empacota a edição portátil.

## Desenvolvimento

O desenvolvimento e a manutenção desta versão do OrbeCad são conduzidos por DisneyMjr. Os avisos de licença e atribuição dos componentes utilizados estão em [ATTRIBUTION.md](ATTRIBUTION.md) e [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

Use **Relatar um erro** para abrir um rascunho no WhatsApp e revisar a mensagem antes de enviar.

### Solid Edge 0.51.0 — validação em andamento

A abertura de sólidos usa o CadMPEG local 0.7.8, com validação estrita, seguida da leitura STEP pelo kernel. As bibliotecas Rust internas permanecem em 0.6.12. A leitura nativa procura STREAM numerados no armazenamento PARASOLID. Quando falta a partição principal, o OrbeCad procura um único STREAM numerado X_B ou P_B na árvore CFB e tenta a leitura binária XT. A presença de várias alternativas é ambígua. O importador exige integridade geométrica e volume positivo de cada corpo.

Sem uma partição de sólido, Abrir pode recuperar um perfil 2D no plano XY pelo armazenamento PSM. Usa o leitor de perfis da [PR 3](https://github.com/DisneyMjr/OrbeCad/pull/3) com verificações adicionais de diretório. O perfil é editável e não recupera as restrições originais. A recuperação é limitada ao layout reconhecido do cluster 0, com um único perfil de linhas, círculos e arcos. O posicionamento de planos arbitrários e o histórico de operações não são reconstruídos. SKETCH e DESIGNREGIONS não comprovam a existência de um sólido. A extensão PSM habilita a leitura de geometria, sem inferência de espessuras, dobras ou planificação. O suporte de exportação é o do OrbeCad para o tipo de geometria obtido.

Para testar uma peça com sólido, defina ORBE_CADMPEG e ORBE_PAR_FIXTURE com caminhos absolutos e execute `cargo test --locked -p solidcraft-io --lib par_`. Não inclua peças privadas no repositório.

## Projetos OrbeCad

Projetos novos usam `.orbe`. Arquivos `.sc` e `.solidcraft` continuam abrindo. **Salvar como** cria uma cópia com a extensão `.orbe` por padrão.
