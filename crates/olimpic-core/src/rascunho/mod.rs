//! Rascunho do aluno: uma folha em branco onde ele monta e faz a conta à mão livre antes de responder. Os traços são
//! dados puros (pontos lógicos relativos ao canto da folha); o app só os desenha e traduz os eventos do ponteiro em
//! [`Gesto`]s. O rascunho **não vale nota**: vive na pergunta ativa (ver `motor::atendimento`) e nunca entra na
//! avaliação, no feedback, no registro nem no caderno. Onde a folha aparece na tela é decidido por [`layout`].
//!
//! # Regras (cada uma tem teste neste arquivo)
//!
//! 1. **Caneta:** `Pressionar(p)` começa o traço em curso com `[p]`. `Arrastar(p)` acrescenta `p` se ele estiver a
//!    [`DISTANCIA_MIN_PONTOS`] ou mais do último ponto. `Soltar` guarda o traço (antes, empilha uma cópia dos traços
//!    no histórico). Toque sem arraste vira um traço de 1 ponto (um pingo). `Arrastar` e `Soltar` sem `Pressionar`
//!    não fazem nada.
//! 2. **Teto:** com [`MAX_PONTOS_RASCUNHO`] pontos, pontos novos são ignorados, inclusive o `Pressionar`.
//! 3. **Borracha:** apaga cada traço **inteiro** que tenha algum segmento a uma distância
//!    `<= RAIO_BORRACHA + ESPESSURA_TRACO / 2` do ponto da borracha (distância ponto-segmento; no pingo, ponto-ponto).
//!    Entre o último ponto da borracha e o novo, o caminho é amostrado em passos de no máximo `RAIO_BORRACHA / 2`,
//!    então um arraste rápido não pula traços. Um gesto de borracha que apagou algo vira **uma** mudança no
//!    histórico; um gesto que não apagou nada não entra nele.
//! 4. **Desfazer:** volta à cópia mais recente do histórico (`false` se ele está vazio). O histórico guarda no máximo
//!    [`HISTORICO_MAX`] cópias e descarta a mais antiga.
//! 5. **Limpar tudo:** sem traços, não faz nada e não entra no histórico. Com traços, empilha uma cópia e esvazia.
//! 6. **Gesto em curso:** [`Rascunho::alternar_ferramenta`], [`Rascunho::desfazer`] e [`Rascunho::limpar_tudo`]
//!    primeiro encerram o gesto em curso, como um `Soltar`, e depois agem.

pub mod layout;

pub use layout::{FERRAMENTAS, LayoutRascunho, ModoRascunho, RECUO_BORDA_FRENTE, layout_rascunho};

use crate::sala::Retangulo;

/// Espessura do traço, em pontos lógicos.
pub const ESPESSURA_TRACO: f32 = 3.0;
/// Raio da borracha, em pontos lógicos.
pub const RAIO_BORRACHA: f32 = 12.0;
/// Distância mínima entre dois pontos de um traço.
pub const DISTANCIA_MIN_PONTOS: f32 = 1.5;
/// Teto de pontos do rascunho inteiro.
pub const MAX_PONTOS_RASCUNHO: usize = 20_000;
/// Quantas mudanças o "Desfazer" lembra.
pub const HISTORICO_MAX: usize = 50;
/// Lado de cada quadrado do quadriculado da folha.
pub const LADO_QUADRICULA: f32 = 24.0;

/// Rótulo do botão do rascunho, igual aberto e fechado ("Fechar rascunho" não cabe no botão da tela mínima): quando o
/// rascunho está aberto o botão vem marcado como selecionado (`Botao::selecionado`), e a dica diz o resto.
pub const ROTULO_RASCUNHO: &str = "Rascunho";
pub const ROTULO_USAR_BORRACHA: &str = "Usar borracha";
pub const ROTULO_USAR_CANETA: &str = "Usar caneta";
pub const ROTULO_DESFAZER: &str = "Desfazer";
pub const ROTULO_LIMPAR_TUDO: &str = "Limpar tudo";
/// Nome da folha (leitores de tela); [`Rascunho::rotulo`] acrescenta quantos traços há.
pub const ROTULO_FOLHA: &str = "Folha de rascunho";
/// Dica escrita na folha enquanto ela está vazia.
pub const DICA_FOLHA_VAZIA: &str =
    "Faça aqui suas contas. O rascunho não vale nota e é apagado quando a pergunta acaba.";

/// Um ponto lógico, relativo ao canto superior esquerdo da folha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ponto {
    pub x: f32,
    pub y: f32,
}

impl Ponto {
    /// Converte coordenadas relativas à sala em ponto da folha, **preso** à folha. `None` se algum valor não é finito.
    pub fn da_tela(x: f32, y: f32, folha: &Retangulo) -> Option<Ponto> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Ponto {
            x: (x - folha.x).clamp(0.0, folha.largura.max(0.0)),
            y: (y - folha.y).clamp(0.0, folha.altura.max(0.0)),
        })
    }

    /// O inverso de [`Ponto::da_tela`]: coordenadas relativas à sala.
    pub fn na_tela(&self, folha: &Retangulo) -> (f32, f32) {
        (folha.x + self.x, folha.y + self.y)
    }

    fn distancia(&self, outro: &Ponto) -> f32 {
        (self.x - outro.x).hypot(self.y - outro.y)
    }

    /// Distância deste ponto ao segmento `a`-`b`.
    fn distancia_ao_segmento(&self, a: &Ponto, b: &Ponto) -> f32 {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let comprimento2 = dx * dx + dy * dy;
        if comprimento2 <= f32::EPSILON {
            return self.distancia(a);
        }
        let t = (((self.x - a.x) * dx + (self.y - a.y) * dy) / comprimento2).clamp(0.0, 1.0);
        self.distancia(&Ponto {
            x: a.x + t * dx,
            y: a.y + t * dy,
        })
    }
}

/// Um traço à mão livre. Com 1 ponto só, é um pingo (desenhado como um círculo).
#[derive(Debug, Clone, PartialEq)]
pub struct Traco {
    pub pontos: Vec<Ponto>,
}

impl Traco {
    /// Algum segmento (ou o pingo) está ao alcance da borracha em `p`.
    fn ao_alcance(&self, p: &Ponto) -> bool {
        let alcance = RAIO_BORRACHA + ESPESSURA_TRACO / 2.0;
        match self.pontos.as_slice() {
            [] => false,
            [unico] => unico.distancia(p) <= alcance,
            pontos => pontos
                .windows(2)
                .any(|s| p.distancia_ao_segmento(&s[0], &s[1]) <= alcance),
        }
    }
}

/// O que o aluno usa para mexer na folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ferramenta {
    Caneta,
    Borracha,
}

/// O que o ponteiro fez na folha, já em pontos da folha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesto {
    Pressionar(Ponto),
    Arrastar(Ponto),
    Soltar,
}

/// A folha de rascunho de uma pergunta.
#[derive(Debug, Clone, PartialEq)]
pub struct Rascunho {
    tracos: Vec<Traco>,
    em_curso: Option<Traco>,
    ferramenta: Ferramenta,
    ultimo_da_borracha: Option<Ponto>,
    historico: Vec<Vec<Traco>>,
    /// O gesto de borracha em curso já apagou algo (e já entrou no histórico).
    borracha_apagou: bool,
}

impl Default for Rascunho {
    fn default() -> Self {
        Rascunho::novo()
    }
}

impl Rascunho {
    /// Uma folha vazia, com a caneta.
    pub fn novo() -> Rascunho {
        Rascunho {
            tracos: Vec::new(),
            em_curso: None,
            ferramenta: Ferramenta::Caneta,
            ultimo_da_borracha: None,
            historico: Vec::new(),
            borracha_apagou: false,
        }
    }

    pub fn ferramenta(&self) -> Ferramenta {
        self.ferramenta
    }

    /// Os traços guardados e, por último, o que está sendo feito.
    pub fn tracos(&self) -> impl Iterator<Item = &Traco> {
        self.tracos.iter().chain(self.em_curso.iter())
    }

    pub fn vazio(&self) -> bool {
        self.tracos.is_empty() && self.em_curso.is_none()
    }

    pub fn pode_desfazer(&self) -> bool {
        !self.historico.is_empty()
    }

    /// Pontos de todos os traços, inclusive o em curso (o teto vale para este total).
    pub fn total_pontos(&self) -> usize {
        self.tracos().map(|t| t.pontos.len()).sum()
    }

    /// O nome da folha com a contagem de traços: "Folha de rascunho (vazia)", "(1 traço)" ou "(N traços)".
    pub fn rotulo(&self) -> String {
        match self.tracos().count() {
            0 => format!("{ROTULO_FOLHA} (vazia)"),
            1 => format!("{ROTULO_FOLHA} (1 traço)"),
            n => format!("{ROTULO_FOLHA} ({n} traços)"),
        }
    }

    /// Aplica um gesto do ponteiro com a ferramenta atual (regras 1 a 3).
    pub fn aplicar(&mut self, gesto: Gesto) {
        match self.ferramenta {
            Ferramenta::Caneta => self.caneta(gesto),
            Ferramenta::Borracha => self.borracha(gesto),
        }
    }

    /// Troca a caneta pela borracha e vice-versa (regra 6).
    pub fn alternar_ferramenta(&mut self) {
        self.aplicar(Gesto::Soltar);
        self.ferramenta = match self.ferramenta {
            Ferramenta::Caneta => Ferramenta::Borracha,
            Ferramenta::Borracha => Ferramenta::Caneta,
        };
    }

    /// Volta a última mudança (regras 4 e 6). `false` se não há o que desfazer.
    pub fn desfazer(&mut self) -> bool {
        self.aplicar(Gesto::Soltar);
        match self.historico.pop() {
            Some(antes) => {
                self.tracos = antes;
                true
            }
            None => false,
        }
    }

    /// Apaga tudo, de um jeito que dá para desfazer (regras 5 e 6).
    pub fn limpar_tudo(&mut self) {
        self.aplicar(Gesto::Soltar);
        if self.tracos.is_empty() {
            return;
        }
        self.guardar_no_historico();
        self.tracos.clear();
    }

    /// Empilha uma cópia dos traços, descartando a mais antiga acima de [`HISTORICO_MAX`].
    fn guardar_no_historico(&mut self) {
        if self.historico.len() >= HISTORICO_MAX {
            self.historico.remove(0);
        }
        self.historico.push(self.tracos.clone());
    }

    fn cheio(&self) -> bool {
        self.total_pontos() >= MAX_PONTOS_RASCUNHO
    }

    fn caneta(&mut self, gesto: Gesto) {
        match gesto {
            Gesto::Pressionar(p) => {
                self.caneta(Gesto::Soltar);
                if !self.cheio() {
                    self.em_curso = Some(Traco { pontos: vec![p] });
                }
            }
            Gesto::Arrastar(p) => {
                let cheio = self.cheio();
                let Some(traco) = self.em_curso.as_mut() else {
                    return;
                };
                let longe = traco
                    .pontos
                    .last()
                    .is_none_or(|ultimo| ultimo.distancia(&p) >= DISTANCIA_MIN_PONTOS);
                if longe && !cheio {
                    traco.pontos.push(p);
                }
            }
            Gesto::Soltar => {
                if let Some(traco) = self.em_curso.take() {
                    self.guardar_no_historico();
                    self.tracos.push(traco);
                }
            }
        }
    }

    fn borracha(&mut self, gesto: Gesto) {
        match gesto {
            Gesto::Pressionar(p) => {
                self.borracha_apagou = false;
                self.ultimo_da_borracha = Some(p);
                self.apagar_ao_longo(p, p);
            }
            Gesto::Arrastar(p) => {
                let Some(de) = self.ultimo_da_borracha else {
                    return;
                };
                self.ultimo_da_borracha = Some(p);
                self.apagar_ao_longo(de, p);
            }
            Gesto::Soltar => {
                self.ultimo_da_borracha = None;
                self.borracha_apagou = false;
            }
        }
    }

    /// Apaga os traços tocados pela borracha ao longo do caminho de `de` até `para` (amostrado).
    fn apagar_ao_longo(&mut self, de: Ponto, para: Ponto) {
        let passo = RAIO_BORRACHA / 2.0;
        let n = (de.distancia(&para) / passo).ceil().max(1.0) as usize;
        let amostras: Vec<Ponto> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                Ponto {
                    x: de.x + (para.x - de.x) * t,
                    y: de.y + (para.y - de.y) * t,
                }
            })
            .collect();
        let restantes: Vec<Traco> = self
            .tracos
            .iter()
            .filter(|t| !amostras.iter().any(|p| t.ao_alcance(p)))
            .cloned()
            .collect();
        if restantes.len() == self.tracos.len() {
            return;
        }
        // Uma passada de borracha é uma mudança só no histórico.
        if !self.borracha_apagou {
            self.guardar_no_historico();
            self.borracha_apagou = true;
        }
        self.tracos = restantes;
    }
}

/// Posições (a partir do canto da folha) das linhas do quadriculado: `LADO_QUADRICULA`, o dobro, e assim por diante,
/// sempre menores que `comprimento`.
pub fn posicoes_quadricula(comprimento: f32) -> impl Iterator<Item = f32> {
    (1..)
        .map(|i| i as f32 * LADO_QUADRICULA)
        .take_while(move |&p| p < comprimento)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f32, y: f32) -> Ponto {
        Ponto { x, y }
    }

    /// Risca (pressiona, arrasta, solta) com a ferramenta atual.
    fn riscar(r: &mut Rascunho, pontos: &[(f32, f32)]) {
        let (primeiro, resto) = pontos.split_first().unwrap();
        r.aplicar(Gesto::Pressionar(p(primeiro.0, primeiro.1)));
        for &(x, y) in resto {
            r.aplicar(Gesto::Arrastar(p(x, y)));
        }
        r.aplicar(Gesto::Soltar);
    }

    fn quantos(r: &Rascunho) -> usize {
        r.tracos().count()
    }

    #[test]
    fn caneta_guarda_traco_com_pontos_espacados() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (10.0, 0.0)]);
        let tracos: Vec<_> = r.tracos().collect();
        assert_eq!(tracos.len(), 1);
        assert_eq!(
            tracos[0].pontos,
            [p(0.0, 0.0), p(2.0, 0.0), p(10.0, 0.0)],
            "(1,0) está a menos de 1,5 do último ponto"
        );
    }

    #[test]
    fn toque_vira_pingo() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(5.0, 5.0)]);
        let tracos: Vec<_> = r.tracos().collect();
        assert_eq!(tracos.len(), 1);
        assert_eq!(tracos[0].pontos, [p(5.0, 5.0)]);
        assert!(r.pode_desfazer());
    }

    #[test]
    fn traco_em_curso_aparece_antes_de_soltar() {
        let mut r = Rascunho::novo();
        r.aplicar(Gesto::Pressionar(p(1.0, 1.0)));
        r.aplicar(Gesto::Arrastar(p(9.0, 1.0)));
        assert_eq!(quantos(&r), 1);
        assert!(!r.vazio());
        assert_eq!(r.total_pontos(), 2);
        assert!(!r.pode_desfazer(), "só entra no histórico ao soltar");
        r.aplicar(Gesto::Soltar);
        assert!(r.pode_desfazer());
    }

    #[test]
    fn arrastar_e_soltar_sem_pressionar_nao_fazem_nada() {
        let mut r = Rascunho::novo();
        r.aplicar(Gesto::Arrastar(p(3.0, 3.0)));
        r.aplicar(Gesto::Soltar);
        assert!(r.vazio());
        assert!(!r.pode_desfazer());
        // Com a borracha também.
        r.alternar_ferramenta();
        r.aplicar(Gesto::Arrastar(p(3.0, 3.0)));
        r.aplicar(Gesto::Soltar);
        assert!(r.vazio());
        assert!(!r.pode_desfazer());
    }

    #[test]
    fn teto_de_pontos() {
        let mut r = Rascunho::novo();
        r.aplicar(Gesto::Pressionar(p(0.0, 0.0)));
        for i in 1..MAX_PONTOS_RASCUNHO + 50 {
            r.aplicar(Gesto::Arrastar(p(i as f32 * 2.0, 0.0)));
        }
        assert_eq!(r.total_pontos(), MAX_PONTOS_RASCUNHO);
        r.aplicar(Gesto::Soltar);
        // Cheio: nem o `Pressionar` entra.
        r.aplicar(Gesto::Pressionar(p(1.0, 50.0)));
        r.aplicar(Gesto::Arrastar(p(100.0, 50.0)));
        r.aplicar(Gesto::Soltar);
        assert_eq!(quantos(&r), 1);
        assert_eq!(r.total_pontos(), MAX_PONTOS_RASCUNHO);
        // Apagar libera espaço.
        r.limpar_tudo();
        riscar(&mut r, &[(0.0, 0.0), (10.0, 0.0)]);
        assert_eq!(r.total_pontos(), 2);
    }

    #[test]
    fn borracha_apaga_traco_inteiro_pelo_segmento() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(0.0, 50.0), (200.0, 50.0)]);
        riscar(&mut r, &[(0.0, 200.0), (200.0, 200.0)]);
        r.alternar_ferramenta();
        assert_eq!(r.ferramenta(), Ferramenta::Borracha);
        // Longe demais: fica.
        let limite = RAIO_BORRACHA + ESPESSURA_TRACO / 2.0;
        riscar(&mut r, &[(100.0, 50.0 + limite + 1.0)]);
        assert_eq!(quantos(&r), 2);
        // Toca o meio do segmento (não há ponto guardado ali): o traço inteiro some, o outro fica.
        riscar(&mut r, &[(100.0, 60.0)]);
        assert_eq!(quantos(&r), 1);
        assert_eq!(r.tracos().next().unwrap().pontos[0], p(0.0, 200.0));
    }

    #[test]
    fn borracha_rapida_nao_pula_traco() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(150.0, 5.0)]);
        r.alternar_ferramenta();
        r.aplicar(Gesto::Pressionar(p(0.0, 0.0)));
        r.aplicar(Gesto::Arrastar(p(300.0, 0.0)));
        r.aplicar(Gesto::Soltar);
        assert!(r.vazio());
    }

    #[test]
    fn borracha_sem_efeito_nao_entra_no_historico() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(0.0, 0.0), (50.0, 0.0)]);
        r.alternar_ferramenta();
        riscar(&mut r, &[(0.0, 100.0), (50.0, 100.0)]);
        assert_eq!(quantos(&r), 1);
        // O historico só tem o traço desenhado: um desfazer esvazia, o segundo não tem o que desfazer.
        assert!(r.desfazer());
        assert!(r.vazio());
        assert!(!r.desfazer());
    }

    #[test]
    fn gesto_de_borracha_que_apaga_varios_vira_uma_mudanca() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(10.0, 10.0)]);
        riscar(&mut r, &[(100.0, 10.0)]);
        riscar(&mut r, &[(190.0, 10.0)]);
        r.alternar_ferramenta();
        r.aplicar(Gesto::Pressionar(p(0.0, 10.0)));
        r.aplicar(Gesto::Arrastar(p(200.0, 10.0)));
        r.aplicar(Gesto::Soltar);
        assert!(r.vazio());
        r.alternar_ferramenta();
        assert!(r.desfazer());
        assert_eq!(quantos(&r), 3, "uma passada de borracha, um desfazer");
    }

    #[test]
    fn desfazer_volta_traco_borracha_e_limpeza_em_ordem() {
        let mut r = Rascunho::novo();
        riscar(&mut r, &[(0.0, 0.0), (50.0, 0.0)]); // A
        riscar(&mut r, &[(0.0, 100.0), (50.0, 100.0)]); // B
        r.alternar_ferramenta();
        riscar(&mut r, &[(25.0, 100.0)]); // apaga B
        assert_eq!(quantos(&r), 1);
        r.alternar_ferramenta();
        r.limpar_tudo(); // apaga A
        assert!(r.vazio());
        assert!(r.desfazer()); // volta A
        assert_eq!(quantos(&r), 1);
        assert_eq!(r.tracos().next().unwrap().pontos[0], p(0.0, 0.0));
        assert!(r.desfazer()); // volta B
        assert_eq!(quantos(&r), 2);
        assert!(r.desfazer()); // tira B
        assert_eq!(quantos(&r), 1);
        assert!(r.desfazer()); // tira A
        assert!(r.vazio());
        assert!(!r.desfazer());
        assert!(!r.pode_desfazer());
    }

    #[test]
    fn historico_limitado() {
        let mut r = Rascunho::novo();
        for i in 0..HISTORICO_MAX + 5 {
            riscar(&mut r, &[(i as f32 * 4.0, 0.0)]);
        }
        let mut vezes = 0;
        while r.desfazer() {
            vezes += 1;
        }
        assert_eq!(vezes, HISTORICO_MAX);
        assert_eq!(quantos(&r), 5);
    }

    #[test]
    fn limpar_vazio_nao_faz_nada() {
        let mut r = Rascunho::novo();
        r.limpar_tudo();
        assert!(!r.pode_desfazer());
        riscar(&mut r, &[(1.0, 1.0)]);
        r.limpar_tudo();
        r.limpar_tudo();
        assert!(r.vazio());
        assert!(r.desfazer());
        assert_eq!(quantos(&r), 1);
        assert!(r.desfazer());
        assert!(r.vazio());
        assert!(!r.desfazer(), "a 2ª limpeza não entrou no histórico");
    }

    #[test]
    fn trocar_ferramenta_no_meio_encerra_o_traco() {
        let mut r = Rascunho::novo();
        r.aplicar(Gesto::Pressionar(p(0.0, 0.0)));
        r.aplicar(Gesto::Arrastar(p(20.0, 0.0)));
        r.alternar_ferramenta();
        assert_eq!(quantos(&r), 1);
        assert!(r.pode_desfazer(), "o traço foi guardado");
        // Desfazer no meio de um traço também o encerra, e depois desfaz.
        r.alternar_ferramenta();
        r.aplicar(Gesto::Pressionar(p(0.0, 50.0)));
        r.aplicar(Gesto::Arrastar(p(20.0, 50.0)));
        assert!(r.desfazer());
        assert_eq!(quantos(&r), 1);
        // Limpar no meio de um traço guarda o traço e depois limpa.
        r.aplicar(Gesto::Pressionar(p(0.0, 80.0)));
        r.limpar_tudo();
        assert!(r.vazio());
        assert!(r.desfazer());
        assert_eq!(quantos(&r), 2);
    }

    #[test]
    fn ponto_preso_na_folha_e_nao_finito_ignorado() {
        let folha = Retangulo {
            x: 100.0,
            y: 50.0,
            largura: 200.0,
            altura: 80.0,
        };
        assert_eq!(Ponto::da_tela(150.0, 70.0, &folha), Some(p(50.0, 20.0)));
        assert_eq!(Ponto::da_tela(0.0, 0.0, &folha), Some(p(0.0, 0.0)));
        assert_eq!(Ponto::da_tela(999.0, 999.0, &folha), Some(p(200.0, 80.0)));
        assert_eq!(Ponto::da_tela(f32::NAN, 70.0, &folha), None);
        assert_eq!(Ponto::da_tela(150.0, f32::INFINITY, &folha), None);
        let ponto = Ponto::da_tela(150.0, 70.0, &folha).unwrap();
        assert_eq!(ponto.na_tela(&folha), (150.0, 70.0));
    }

    #[test]
    fn rotulo_singular_plural_vazia() {
        let mut r = Rascunho::novo();
        assert_eq!(r.rotulo(), "Folha de rascunho (vazia)");
        riscar(&mut r, &[(1.0, 1.0)]);
        assert_eq!(r.rotulo(), "Folha de rascunho (1 traço)");
        riscar(&mut r, &[(50.0, 1.0)]);
        assert_eq!(r.rotulo(), "Folha de rascunho (2 traços)");
    }

    #[test]
    fn quadricula_menor_que_o_comprimento() {
        assert_eq!(posicoes_quadricula(50.0).collect::<Vec<_>>(), [24.0, 48.0]);
        assert_eq!(posicoes_quadricula(24.0).count(), 0);
        assert_eq!(posicoes_quadricula(0.0).count(), 0);
    }
}
