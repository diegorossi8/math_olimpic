//! Geometria da sala de aula: lousa (1/3 da altura), professor ao lado, a faixa da aula (estado, legenda, botão do
//! caderno e botões) logo abaixo e 24 carteiras nos 2/3 de baixo. O painel da aula (pergunta, resumo ou caderno) cobre
//! o piso sob a faixa, mas só aparece quando há o que mostrar.
//!
//! Unidades: pontos lógicos (`f32`), origem no canto superior esquerdo, y para baixo.
//! Tudo aqui é função pura do tamanho da tela; o app só desenha o resultado.

/// Folga numérica das comparações de contenção.
const EPSILON: f32 = 1e-3;

/// Altura da lousa em relação à altura da tela.
pub const PROPORCAO_LOUSA: f32 = 1.0 / 3.0;
/// Tolerância da proporção da lousa (requisito do ROADMAP).
pub const TOLERANCIA_LOUSA: f32 = 0.02;
/// Largura mínima considerada pelo layout.
pub const LARGURA_MINIMA: f32 = 320.0;
/// Altura mínima considerada pelo layout.
pub const ALTURA_MINIMA: f32 = 360.0;
/// Quantidade de carteiras da sala.
pub const TOTAL_CARTEIRAS: u8 = 24;
/// Razão largura/altura desejada para a célula de cada carteira.
pub const ASPECTO_CELULA_ALVO: f32 = 1.6;
/// Razão máxima largura/altura da lousa.
pub const ASPECTO_MAXIMO_LOUSA: f32 = 3.0;
/// Margem entre os elementos, em proporção do menor lado da tela.
pub const PROPORCAO_MARGEM: f32 = 0.02;
/// Espessura da área de espera em relação ao menor lado da área útil do piso. Com a turma cheia ([`crate::alunos::MAX_ALUNOS`])
/// os avatares ficam em grade de 2 colunas, e 0,20 mantém a altura deles em pelo menos 40 px nas resoluções de referência
/// (com 0,16 eram ~34 px em 1280×720).
pub const PROPORCAO_ESPERA: f32 = 0.20;
/// Razão largura/altura do avatar de um aluno de pé.
pub const ASPECTO_ALUNO: f32 = 0.6;
/// Largura útil da tela (sem as margens) a partir da qual o aviso ocupa uma linha só.
pub const LARGURA_AVISO_UMA_LINHA: f32 = 900.0;

/// Quantidade de botões da faixa da aula (voltar, pausar, avançar, velocidade, pular pergunta e voz).
pub const BOTOES_AULA: usize = 6;
/// Colunas da grade de botões da faixa da aula (as linhas são `BOTOES_AULA / BOTOES_AULA_COLUNAS`).
pub const BOTOES_AULA_COLUNAS: usize = 3;
/// Largura máxima de um botão da faixa da aula, em pontos.
pub(crate) const LARGURA_BOTAO_AULA_MAX: f32 = 170.0;
/// Fração da largura útil que o bloco de botões ocupa na faixa larga.
const PROPORCAO_BOTOES_AULA: f32 = 0.42;
/// Fração do bloco da legenda reservada ao texto de estado ("Etapa 2 de 6: ...").
const PROPORCAO_ESTADO_AULA: f32 = 0.3;
/// Largura da legenda (sem o botão do caderno) abaixo da qual a legenda tem 3 linhas em vez de 2.
const LARGURA_LEGENDA_TRES_LINHAS: f32 = 360.0;
/// Altura mínima do bloco da legenda (estado + legenda) com 3 linhas, na faixa estreita.
const ALTURA_FAIXA_LEGENDA_TRES_LINHAS: f32 = 66.0;

/// Rótulo da sala (acessibilidade e testes).
pub const ROTULO_SALA: &str = "Sala de aula";
/// Rótulo da lousa.
pub const ROTULO_LOUSA: &str = "Lousa";
/// Rótulo do professor.
pub const ROTULO_PROFESSOR: &str = "Professor";
/// Rótulo da área de espera, onde os alunos de pé aguardam.
pub const ROTULO_ESPERA: &str = "Área de espera";
/// Rótulo da faixa da aula (estado, legenda e botões), logo abaixo da lousa.
pub const ROTULO_FAIXA_AULA: &str = "Faixa da aula";
/// Rótulo do painel da aula (pergunta, resumo ou caderno), sobre as carteiras.
pub const ROTULO_PAINEL: &str = "Painel da aula";
/// Largura mínima de uma alternativa de múltipla escolha, em pontos.
pub const LARGURA_ALTERNATIVA_MIN: f32 = 180.0;

/// Quantas colunas de alternativas cabem numa linha do painel de `largura` pontos: 5, 3, 2 ou 1 (nunca deixa uma
/// alternativa sozinha numa linha de cinco).
pub fn colunas_alternativas(largura: f32) -> usize {
    match (largura / LARGURA_ALTERNATIVA_MIN).floor() as usize {
        5.. => 5,
        3 | 4 => 3,
        2 => 2,
        _ => 1,
    }
}

/// Disposição das carteiras em colunas × fileiras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grade {
    pub colunas: u8,
    pub fileiras: u8,
}

/// Direção de um passo na grade de carteiras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direcao {
    /// Em direção à lousa (fileira − 1).
    Cima,
    Baixo,
    Esquerda,
    Direita,
}

impl Grade {
    /// Id da carteira da `fileira` e `coluna` (ambas a partir de 1).
    pub fn id(&self, fileira: u8, coluna: u8) -> IdCarteira {
        IdCarteira((fileira - 1) * self.colunas + coluna)
    }

    /// `(fileira, coluna)` de um id; `None` fora de 1..=[`TOTAL_CARTEIRAS`].
    pub fn posicao(&self, id: IdCarteira) -> Option<(u8, u8)> {
        if !id.existe() {
            return None;
        }
        let indice = id.0 - 1;
        Some((indice / self.colunas + 1, indice % self.colunas + 1))
    }

    /// Carteira vizinha na direção `d`. Na borda (ou com id inválido) devolve o próprio `id`.
    pub fn vizinha(&self, id: IdCarteira, d: Direcao) -> IdCarteira {
        let Some((fileira, coluna)) = self.posicao(id) else {
            return id;
        };
        let (fileira, coluna) = match d {
            Direcao::Cima if fileira > 1 => (fileira - 1, coluna),
            Direcao::Baixo if fileira < self.fileiras => (fileira + 1, coluna),
            Direcao::Esquerda if coluna > 1 => (fileira, coluna - 1),
            Direcao::Direita if coluna < self.colunas => (fileira, coluna + 1),
            _ => return id,
        };
        self.id(fileira, coluna)
    }
}

/// Grades possíveis (todas com [`TOTAL_CARTEIRAS`] lugares).
pub const GRADES: [Grade; 4] = [
    Grade {
        colunas: 8,
        fileiras: 3,
    },
    Grade {
        colunas: 6,
        fileiras: 4,
    },
    Grade {
        colunas: 4,
        fileiras: 6,
    },
    Grade {
        colunas: 3,
        fileiras: 8,
    },
];

/// Tamanhos de tela (largura, altura) usados pelos testes do core e do app.
pub const RESOLUCOES_DE_REFERENCIA: [(f32, f32); 7] = [
    (1280.0, 720.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
    (2560.0, 1440.0),
    (1280.0, 1024.0),
    (3840.0, 1080.0),
    (720.0, 1280.0),
];

/// Todos os tamanhos de tela que os testes percorrem: as resoluções de referência e a mínima.
pub fn telas_testadas() -> Vec<(f32, f32)> {
    let mut v = RESOLUCOES_DE_REFERENCIA.to_vec();
    v.push((LARGURA_MINIMA, ALTURA_MINIMA));
    v
}

/// Retângulo alinhado aos eixos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Retangulo {
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

impl Retangulo {
    pub fn direita(&self) -> f32 {
        self.x + self.largura
    }

    pub fn base(&self) -> f32 {
        self.y + self.altura
    }

    pub fn centro_x(&self) -> f32 {
        self.x + self.largura / 2.0
    }

    /// O ponto está dentro do retângulo (bordas inclusas).
    pub fn contem_ponto(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.direita() && y >= self.y && y <= self.base()
    }

    /// `outro` está inteiro dentro de `self` (com folga de `EPSILON`).
    pub fn contem(&self, outro: &Retangulo) -> bool {
        outro.x >= self.x - EPSILON
            && outro.y >= self.y - EPSILON
            && outro.direita() <= self.direita() + EPSILON
            && outro.base() <= self.base() + EPSILON
    }

    /// Interseção de área positiva (bordas encostadas não contam).
    pub fn sobrepoe(&self, outro: &Retangulo) -> bool {
        self.x < outro.direita()
            && outro.x < self.direita()
            && self.y < outro.base()
            && outro.y < self.base()
    }

    /// Retângulo menor, com `margem` de cada lado.
    pub fn encolhido(&self, margem: f32) -> Retangulo {
        Retangulo {
            x: self.x + margem,
            y: self.y + margem,
            largura: self.largura - 2.0 * margem,
            altura: self.altura - 2.0 * margem,
        }
    }

    /// Menor retângulo que contém os dois.
    pub fn uniao(&self, outro: &Retangulo) -> Retangulo {
        let x = self.x.min(outro.x);
        let y = self.y.min(outro.y);
        Retangulo {
            x,
            y,
            largura: self.direita().max(outro.direita()) - x,
            altura: self.base().max(outro.base()) - y,
        }
    }
}

/// Identificador estável de uma carteira (1..=24), o mesmo em qualquer tamanho de tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdCarteira(pub u8);

impl IdCarteira {
    /// O id está em 1..=[`TOTAL_CARTEIRAS`].
    pub fn existe(&self) -> bool {
        (1..=TOTAL_CARTEIRAS).contains(&self.0)
    }

    /// Rótulo no formato `"Carteira 7"`.
    pub fn rotulo(&self) -> String {
        format!("Carteira {}", self.0)
    }
}

/// Todos os ids de carteira, em ordem.
pub fn ids_carteiras() -> impl Iterator<Item = IdCarteira> {
    (1..=TOTAL_CARTEIRAS).map(IdCarteira)
}

/// Uma carteira: mesa na frente (perto da lousa) e cadeira atrás.
#[derive(Debug, Clone, PartialEq)]
pub struct Carteira {
    pub id: IdCarteira,
    /// 1 = fileira mais perto da lousa.
    pub fileira: u8,
    /// 1 = coluna da esquerda.
    pub coluna: u8,
    pub mesa: Retangulo,
    pub cadeira: Retangulo,
}

impl Carteira {
    /// Área total ocupada (mesa + cadeira).
    pub fn area(&self) -> Retangulo {
        self.mesa.uniao(&self.cadeira)
    }

    /// Onde o aluno sentado é desenhado: sobre a cadeira, com os ombros atrás da mesa.
    pub fn lugar_aluno(&self) -> Retangulo {
        let y = self.mesa.base() - 0.25 * self.cadeira.altura;
        Retangulo {
            x: self.cadeira.x,
            y,
            largura: self.cadeira.largura,
            altura: self.cadeira.base() - y,
        }
    }
}

/// Geometria completa da sala.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutSala {
    pub tela: Retangulo,
    /// Faixa da parede (lousa e professor).
    pub frente: Retangulo,
    /// Lousa com moldura.
    pub lousa: Retangulo,
    /// Área de escrita dentro da moldura.
    pub quadro: Retangulo,
    pub professor: Retangulo,
    /// Chão onde ficam as carteiras.
    pub piso: Retangulo,
    /// Onde os alunos de pé aguardam (coluna à esquerda em paisagem, faixa no fundo em retrato).
    pub espera: Retangulo,
    /// Faixa do aviso, reservada no rodapé do piso (fora das carteiras e da espera).
    pub aviso: Retangulo,
    /// Linhas de texto que cabem na faixa do aviso (1 em telas largas, 2 nas estreitas).
    pub aviso_linhas: u8,
    /// Faixa da aula, reservada **sempre** no topo do piso (as carteiras não pulam quando a aula começa).
    pub faixa_aula: Retangulo,
    /// Linha de estado da aula: os 30% de cima do bloco da legenda.
    pub estado_aula: Retangulo,
    /// Legenda da fala do professor: o resto do bloco da legenda.
    pub legenda: Retangulo,
    /// Linhas de texto da legenda.
    pub legenda_linhas: u8,
    /// Botão do caderno de erros: recortado da direita do bloco da legenda (sempre visível).
    pub botao_caderno: Retangulo,
    /// O painel da aula: o piso entre a faixa e o aviso (espera e carteiras ficam dentro dele).
    pub painel: Retangulo,
    /// Os [`BOTOES_AULA`] botões, em grade de [`BOTOES_AULA_COLUNAS`] colunas, por linhas.
    pub botoes_aula: Vec<Retangulo>,
    pub grade: Grade,
    /// Em ordem de id.
    pub carteiras: Vec<Carteira>,
}

impl LayoutSala {
    /// Margem usada entre os elementos (fonte única: [`PROPORCAO_MARGEM`]).
    pub fn margem(&self) -> f32 {
        margem_da_tela(self.tela.largura, self.tela.altura)
    }

    /// A união dos botões de uma linha da grade da aula (`linha` conta de 0).
    fn linha_da_grade(&self, linha: usize) -> Retangulo {
        self.botoes_aula[linha * BOTOES_AULA_COLUNAS..][..BOTOES_AULA_COLUNAS]
            .iter()
            .copied()
            .reduce(|a, b| a.uniao(&b))
            .expect("a grade tem ao menos uma coluna")
    }

    /// O botão "Provas e simulados": ocupa a 1ª linha da grade de botões da aula, que fica vazia sem aula (nada da sala
    /// se move). Só existe, na tela, enquanto não há aula em andamento.
    pub fn botao_provas(&self) -> Retangulo {
        self.linha_da_grade(0)
    }

    /// O botão "Trilha de estudo": a 2ª linha da grade, vazia sem aula como a 1ª. Só existe, na tela, sem aula em
    /// andamento (e com a trilha ligada).
    pub fn botao_estudo(&self) -> Retangulo {
        self.linha_da_grade(1)
    }

    pub fn carteira(&self, id: IdCarteira) -> Option<&Carteira> {
        self.carteiras.iter().find(|c| c.id == id)
    }

    /// Vaga do aluno de pé de índice `ordem` entre `total` alunos: a espera é dividida numa grade de células iguais e o
    /// avatar fica centralizado na célula. A grade é a que dá o **avatar mais alto** entre as de `atraves` células
    /// pelo lado menor da espera e `ceil(total / atraves)` ao longo do lado maior (no empate, a de menos células
    /// atravessadas). O preenchimento é por fileira: a fileira vai de um lado ao outro do lado menor e as fileiras se
    /// empilham ao longo do lado maior. Até 3 alunos dá a fila única de sempre. `None` se `ordem ≥ total`.
    pub fn vaga_espera(&self, ordem: usize, total: usize) -> Option<Retangulo> {
        if ordem >= total {
            return None;
        }
        let e = &self.espera;
        let vertical = e.altura >= e.largura;
        let (longo, curto) = if vertical {
            (e.altura, e.largura)
        } else {
            (e.largura, e.altura)
        };
        let medidas = |atraves: usize| {
            let ao_longo = total.div_ceil(atraves);
            let (ao_longo, atraves) = (ao_longo as f32, atraves as f32);
            let (c_longo, c_curto) = (longo / ao_longo, curto / atraves);
            let (largura, altura) = if vertical {
                (c_curto, c_longo)
            } else {
                (c_longo, c_curto)
            };
            (
                largura,
                altura,
                (0.9 * altura).min(0.9 * largura / ASPECTO_ALUNO),
            )
        };
        let mut atraves = 1;
        for candidata in 2..=total {
            if medidas(candidata).2 > medidas(atraves).2 + EPSILON {
                atraves = candidata;
            }
        }
        let (c_largura, c_altura, altura) = medidas(atraves);
        let (pos_longo, pos_curto) = ((ordem / atraves) as f32, (ordem % atraves) as f32);
        let (coluna, fileira) = if vertical {
            (pos_curto, pos_longo)
        } else {
            (pos_longo, pos_curto)
        };
        let celula = Retangulo {
            x: e.x + coluna * c_largura,
            y: e.y + fileira * c_altura,
            largura: c_largura,
            altura: c_altura,
        };
        let largura = ASPECTO_ALUNO * altura;
        Some(Retangulo {
            x: celula.centro_x() - largura / 2.0,
            y: celula.y + (celula.altura - altura) / 2.0,
            largura,
            altura,
        })
    }

    /// Carteira cuja [`Carteira::area`] contém o ponto (coordenadas relativas à tela do layout).
    pub fn carteira_em(&self, x: f32, y: f32) -> Option<IdCarteira> {
        self.carteiras
            .iter()
            .find(|c| c.area().contem_ponto(x, y))
            .map(|c| c.id)
    }
}

fn margem_da_tela(largura: f32, altura: f32) -> f32 {
    PROPORCAO_MARGEM * largura.min(altura)
}

/// Peças da faixa da aula.
struct FaixaAula {
    faixa: Retangulo,
    estado: Retangulo,
    legenda: Retangulo,
    caderno: Retangulo,
    botoes: Vec<Retangulo>,
    legenda_linhas: u8,
}

/// Largura de um botão da grade de [`BOTOES_AULA_COLUNAS`] colunas num bloco de `largura_bloco`, com `vao` entre colunas.
fn largura_botao_da_grade(largura_bloco: f32, vao: f32) -> f32 {
    (largura_bloco - vaos_entre_colunas(vao)) / BOTOES_AULA_COLUNAS as f32
}

/// Soma dos vãos entre as colunas da grade de botões (uma coluna a menos que o nº de colunas).
fn vaos_entre_colunas(vao: f32) -> f32 {
    (BOTOES_AULA_COLUNAS - 1) as f32 * vao
}

/// Largura que sobra à legenda num bloco de `largura_bloco` depois de recortar o botão do caderno e o vão.
fn largura_legenda_sem_caderno(largura_bloco: f32, largura_botao: f32, vao: f32) -> f32 {
    largura_bloco - largura_botao - vao
}

/// Monta a faixa da aula no topo de `area`. Larga: legenda à esquerda e botões à direita; estreita: a legenda com a
/// largura toda e os botões abaixo dela. O botão do caderno é recortado da direita do bloco da legenda, com a largura
/// de um botão da grade.
fn faixa_da_aula(area: &Retangulo, altura_tela: f32, margem: f32, larga: bool) -> FaixaAula {
    let alt_botao = (0.045 * altura_tela).clamp(26.0, 40.0);
    let vao = margem / 2.0;
    let linhas = BOTOES_AULA / BOTOES_AULA_COLUNAS;
    let altura_botoes = linhas as f32 * alt_botao + (linhas - 1) as f32 * vao;
    let mut legenda_linhas = 2_u8;
    let (bloco_legenda, bloco_botoes, altura) = if larga {
        let largura = (PROPORCAO_BOTOES_AULA * area.largura)
            .min(BOTOES_AULA_COLUNAS as f32 * LARGURA_BOTAO_AULA_MAX + vaos_entre_colunas(vao));
        let botoes = Retangulo {
            x: area.direita() - largura,
            y: area.y,
            largura,
            altura: altura_botoes,
        };
        let legenda = Retangulo {
            x: area.x,
            y: area.y,
            largura: area.largura - largura - margem,
            altura: altura_botoes,
        };
        (legenda, botoes, altura_botoes)
    } else {
        let altura_legenda = (0.08 * altura_tela).clamp(48.0, 80.0);
        // A legenda estreita (menos de LARGURA_LEGENDA_TRES_LINHAS depois do botão do caderno) ganha uma
        // linha: as falas e as reações da aula pedem até 3 linhas nessa largura (a menor tela).
        let largura_legenda = largura_legenda_sem_caderno(
            area.largura,
            largura_botao_da_grade(area.largura, vao),
            vao,
        );
        let altura_legenda = if largura_legenda < LARGURA_LEGENDA_TRES_LINHAS {
            legenda_linhas = 3;
            altura_legenda.max(ALTURA_FAIXA_LEGENDA_TRES_LINHAS)
        } else {
            altura_legenda
        };
        let legenda = Retangulo {
            x: area.x,
            y: area.y,
            largura: area.largura,
            altura: altura_legenda,
        };
        let botoes = Retangulo {
            x: area.x,
            y: legenda.base() + vao,
            largura: area.largura,
            altura: altura_botoes,
        };
        (legenda, botoes, altura_legenda + vao + altura_botoes)
    };
    let largura_botao = largura_botao_da_grade(bloco_botoes.largura, vao);
    let botoes = (0..BOTOES_AULA)
        .map(|i| Retangulo {
            x: bloco_botoes.x + (i % BOTOES_AULA_COLUNAS) as f32 * (largura_botao + vao),
            y: bloco_botoes.y + (i / BOTOES_AULA_COLUNAS) as f32 * (alt_botao + vao),
            largura: largura_botao,
            altura: alt_botao,
        })
        .collect();
    let caderno = Retangulo {
        x: bloco_legenda.direita() - largura_botao,
        y: bloco_legenda.y,
        largura: largura_botao,
        altura: bloco_legenda.altura,
    };
    let bloco_legenda = Retangulo {
        largura: largura_legenda_sem_caderno(bloco_legenda.largura, largura_botao, vao),
        ..bloco_legenda
    };
    let altura_estado = PROPORCAO_ESTADO_AULA * bloco_legenda.altura;
    FaixaAula {
        faixa: Retangulo {
            x: area.x,
            y: area.y,
            largura: area.largura,
            altura,
        },
        estado: Retangulo {
            altura: altura_estado,
            ..bloco_legenda
        },
        legenda: Retangulo {
            y: bloco_legenda.y + altura_estado,
            altura: bloco_legenda.altura - altura_estado,
            ..bloco_legenda
        },
        caderno,
        botoes,
        legenda_linhas,
    }
}

/// Separa a área de espera do resto: uma coluna à esquerda (`coluna`) ou uma faixa no fundo.
fn dividir_espera(area: &Retangulo, coluna: bool, margem: f32) -> (Retangulo, Retangulo) {
    let espessura = PROPORCAO_ESPERA * area.largura.min(area.altura);
    if coluna {
        let espera = Retangulo {
            largura: espessura,
            ..*area
        };
        let resto = Retangulo {
            x: area.x + espessura + margem,
            largura: area.largura - espessura - margem,
            ..*area
        };
        (espera, resto)
    } else {
        let espera = Retangulo {
            y: area.base() - espessura,
            altura: espessura,
            ..*area
        };
        let resto = Retangulo {
            altura: area.altura - espessura - margem,
            ..*area
        };
        (espera, resto)
    }
}

/// Escolhe a grade cuja célula tem razão largura/altura mais próxima de [`ASPECTO_CELULA_ALVO`].
fn escolher_grade(area: &Retangulo) -> Grade {
    let distancia = |g: &Grade| {
        let celula_l = area.largura / f32::from(g.colunas);
        let celula_a = area.altura / f32::from(g.fileiras);
        (celula_l / celula_a / ASPECTO_CELULA_ALVO).ln().abs()
    };
    let mut melhor = GRADES[0];
    for g in &GRADES[1..] {
        if distancia(g) < distancia(&melhor) {
            melhor = *g;
        }
    }
    melhor
}

/// Calcula a geometria da sala para uma tela de `largura` × `altura` (tamanhos menores que o mínimo,
/// negativos ou NaN usam o mínimo).
pub fn layout_sala(largura: f32, altura: f32) -> LayoutSala {
    let w = largura.max(LARGURA_MINIMA);
    let h = altura.max(ALTURA_MINIMA);
    let tela = Retangulo {
        x: 0.0,
        y: 0.0,
        largura: w,
        altura: h,
    };
    let margem = margem_da_tela(w, h);

    let altura_lousa = h * PROPORCAO_LOUSA;
    let altura_prof = 0.9 * altura_lousa;
    let largura_prof = (0.45 * altura_prof).min(0.18 * w);
    let largura_lousa = (ASPECTO_MAXIMO_LOUSA * altura_lousa).min(w - 3.0 * margem - largura_prof);
    let bloco = largura_lousa + margem + largura_prof;
    let x0 = (w - bloco) / 2.0;

    let lousa = Retangulo {
        x: x0,
        y: margem,
        largura: largura_lousa,
        altura: altura_lousa,
    };
    let professor = Retangulo {
        x: lousa.direita() + margem,
        y: lousa.base() - altura_prof,
        largura: largura_prof,
        altura: altura_prof,
    };
    let quadro = lousa.encolhido(0.06 * altura_lousa);
    let frente = Retangulo {
        x: 0.0,
        y: 0.0,
        largura: w,
        altura: lousa.base() + margem,
    };
    let piso = Retangulo {
        x: 0.0,
        y: frente.base(),
        largura: w,
        altura: h - frente.base(),
    };

    let area = piso.encolhido(margem);
    let largura_total = w - 2.0 * margem;
    let (aviso_linhas, largura_aviso) = if largura_total >= LARGURA_AVISO_UMA_LINHA {
        (1_u8, (0.6 * w).min(largura_total))
    } else {
        (2_u8, largura_total)
    };
    let altura_aviso = if aviso_linhas == 1 {
        (0.05 * h).clamp(24.0, 44.0)
    } else {
        (0.07 * h).clamp(44.0, 64.0)
    };
    let aviso = Retangulo {
        x: (w - largura_aviso) / 2.0,
        y: area.base() - altura_aviso,
        largura: largura_aviso,
        altura: altura_aviso,
    };
    let area = Retangulo {
        altura: area.altura - altura_aviso - margem,
        ..area
    };
    let FaixaAula {
        faixa: faixa_aula,
        estado: estado_aula,
        legenda,
        caderno: botao_caderno,
        botoes: botoes_aula,
        legenda_linhas,
    } = faixa_da_aula(&area, h, margem, aviso_linhas == 1);
    // A espera (coluna ou faixa no fundo) e a grade são escolhidas pela área de antes da faixa: reservar a faixa
    // encolhe as carteiras, mas não troca a disposição da sala.
    let coluna = area.largura >= area.altura;
    let grade = escolher_grade(&dividir_espera(&area, coluna, margem).1);
    let area = Retangulo {
        y: area.y + faixa_aula.altura + margem,
        altura: area.altura - faixa_aula.altura - margem,
        ..area
    };
    let painel = Retangulo {
        x: area.x,
        y: faixa_aula.base() + margem,
        largura: area.largura,
        altura: aviso.y - margem - (faixa_aula.base() + margem),
    };
    let (espera, area) = dividir_espera(&area, coluna, margem);
    let celula_l = area.largura / f32::from(grade.colunas);
    let celula_a = area.altura / f32::from(grade.fileiras);
    let ch = 0.85 * celula_a;
    let cw = (0.8 * celula_l).min(1.6 * ch);

    let mut carteiras = Vec::with_capacity(usize::from(TOTAL_CARTEIRAS));
    for fileira in 1..=grade.fileiras {
        for coluna in 1..=grade.colunas {
            let x = area.x + f32::from(coluna - 1) * celula_l + (celula_l - cw) / 2.0;
            let y = area.y + f32::from(fileira - 1) * celula_a + (celula_a - ch) / 2.0;
            carteiras.push(Carteira {
                id: grade.id(fileira, coluna),
                fileira,
                coluna,
                mesa: Retangulo {
                    x,
                    y,
                    largura: cw,
                    altura: 0.5 * ch,
                },
                cadeira: Retangulo {
                    x: x + 0.25 * cw,
                    y: y + 0.6 * ch,
                    largura: 0.5 * cw,
                    altura: 0.4 * ch,
                },
            });
        }
    }

    LayoutSala {
        tela,
        frente,
        lousa,
        quadro,
        professor,
        piso,
        espera,
        aviso,
        aviso_linhas,
        faixa_aula,
        estado_aula,
        legenda,
        legenda_linhas,
        botao_caderno,
        painel,
        botoes_aula,
        grade,
        carteiras,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alunos::MAX_ALUNOS;

    fn r(x: f32, y: f32, largura: f32, altura: f32) -> Retangulo {
        Retangulo {
            x,
            y,
            largura,
            altura,
        }
    }

    fn dentro_da_tela(l: &LayoutSala) {
        assert!(l.tela.contem(&l.lousa));
        assert!(l.lousa.contem(&l.quadro));
        assert!(l.tela.contem(&l.professor));
        for c in &l.carteiras {
            assert!(l.tela.contem(&c.mesa), "{:?}", c.id);
            assert!(l.tela.contem(&c.cadeira), "{:?}", c.id);
        }
    }

    fn nos_dois_tercos_inferiores(l: &LayoutSala) {
        for c in &l.carteiras {
            let a = c.area();
            assert!(a.y >= l.tela.altura / 3.0, "{:?}", c.id);
            assert!(a.y >= l.lousa.base(), "{:?}", c.id);
            assert!(a.base() <= l.tela.altura + EPSILON, "{:?}", c.id);
            assert!(l.piso.contem(&a), "{:?}", c.id);
        }
    }

    fn sem_sobreposicao_entre_carteiras(l: &LayoutSala) {
        assert_eq!(l.carteiras.len(), usize::from(TOTAL_CARTEIRAS));
        for (i, a) in l.carteiras.iter().enumerate() {
            for b in &l.carteiras[i + 1..] {
                assert!(!a.area().sobrepoe(&b.area()), "{:?} x {:?}", a.id, b.id);
            }
        }
    }

    fn carteiras_longe_de_lousa_e_professor(l: &LayoutSala) {
        for c in &l.carteiras {
            assert!(!c.area().sobrepoe(&l.lousa), "{:?}", c.id);
            assert!(!c.area().sobrepoe(&l.professor), "{:?}", c.id);
        }
    }

    fn professor_ao_lado(l: &LayoutSala) {
        let p = &l.professor;
        assert!(!p.sobrepoe(&l.lousa));
        assert!(p.x >= l.lousa.direita());
        assert!(p.x - l.lousa.direita() <= 2.0 * l.margem() + EPSILON);
        let cruzamento = p.base().min(l.lousa.base()) - p.y.max(l.lousa.y);
        assert!(cruzamento >= 0.8 * p.altura);
        assert!(l.frente.contem(p));
    }

    fn virada_para_a_lousa(l: &LayoutSala) {
        for c in &l.carteiras {
            assert!(c.cadeira.y >= c.mesa.base(), "{:?}", c.id);
            assert!((c.cadeira.centro_x() - c.mesa.centro_x()).abs() < 1e-3);
        }
    }

    /// Propriedades dos testes 3 a 8 (uma vez só, para qualquer tamanho).
    fn conferir_invariantes(l: &LayoutSala) {
        dentro_da_tela(l);
        nos_dois_tercos_inferiores(l);
        sem_sobreposicao_entre_carteiras(l);
        carteiras_longe_de_lousa_e_professor(l);
        professor_ao_lado(l);
        virada_para_a_lousa(l);
        espera_livre(l);
        aviso_livre(l);
        faixa_da_aula_livre(l);
        painel_livre(l);
    }

    /// O painel da aula fica dentro do piso, entre a faixa e o aviso, sem cobrir a lousa, o professor, a faixa nem o
    /// aviso, e contém todas as carteiras e a espera (que ele cobre quando aparece).
    fn painel_livre(l: &LayoutSala) {
        let p = &l.painel;
        assert!(p.largura > 0.0 && p.altura > 0.0);
        assert!(l.piso.contem(p));
        for (nome, outro) in [
            ("lousa", &l.lousa),
            ("professor", &l.professor),
            ("faixa", &l.faixa_aula),
            ("aviso", &l.aviso),
        ] {
            assert!(!p.sobrepoe(outro), "painel x {nome}");
        }
        assert!(p.contem(&l.espera), "painel contém a espera");
        for c in &l.carteiras {
            assert!(p.contem(&c.area()), "painel contém {:?}", c.id);
        }
    }

    /// A faixa da aula fica no piso, acima de tudo que é do piso, sem cobrir nada; as peças dela ficam dentro e
    /// são disjuntas duas a duas.
    fn faixa_da_aula_livre(l: &LayoutSala) {
        let f = &l.faixa_aula;
        assert!(l.piso.contem(f));
        for (nome, outro) in [
            ("espera", &l.espera),
            ("aviso", &l.aviso),
            ("lousa", &l.lousa),
            ("professor", &l.professor),
        ] {
            assert!(!f.sobrepoe(outro), "faixa x {nome}");
        }
        for c in &l.carteiras {
            assert!(!f.sobrepoe(&c.area()), "faixa x {:?}", c.id);
            assert!(
                f.base() <= c.area().y + EPSILON,
                "faixa abaixo de {:?}",
                c.id
            );
        }
        assert!(f.base() <= l.espera.y + EPSILON);
        assert_eq!(l.botoes_aula.len(), BOTOES_AULA);
        assert!(matches!(l.legenda_linhas, 2 | 3));
        let mut pecas = vec![l.estado_aula, l.legenda, l.botao_caderno];
        pecas.extend(l.botoes_aula.iter().copied());
        for (i, a) in pecas.iter().enumerate() {
            assert!(f.contem(a), "peça {i} fora da faixa");
            assert!(a.largura > 0.0 && a.altura > 0.0, "peça {i} vazia");
            for (j, b) in pecas.iter().enumerate().skip(i + 1) {
                assert!(!a.sobrepoe(b), "peças {i} e {j} se sobrepõem");
            }
        }
    }

    /// O botão das provas fica na faixa, sem cobrir a legenda, o estado da aula nem o botão do caderno, e tem a largura
    /// das colunas da grade somadas com os vãos entre elas.
    fn botao_provas_livre(l: &LayoutSala) {
        let b = l.botao_provas();
        assert!(l.faixa_aula.contem(&b), "botão das provas na faixa");
        assert!(b.largura > 0.0 && b.altura > 0.0);
        for (nome, outro) in [
            ("legenda", &l.legenda),
            ("estado da aula", &l.estado_aula),
            ("caderno", &l.botao_caderno),
        ] {
            assert!(!b.sobrepoe(outro), "botão das provas x {nome}");
        }
        let colunas = &l.botoes_aula[..BOTOES_AULA_COLUNAS];
        let vaos: f32 = colunas.windows(2).map(|p| p[1].x - p[0].direita()).sum();
        let soma: f32 = colunas.iter().map(|c| c.largura).sum();
        assert!((b.largura - (soma + vaos)).abs() < EPSILON);
        assert!((b.x - colunas[0].x).abs() < EPSILON);
        assert!((b.altura - colunas[0].altura).abs() < EPSILON);
    }

    fn espera_livre(l: &LayoutSala) {
        assert!(l.piso.contem(&l.espera));
        assert!(!l.espera.sobrepoe(&l.lousa));
        assert!(!l.espera.sobrepoe(&l.professor));
        for c in &l.carteiras {
            assert!(!l.espera.sobrepoe(&c.area()), "{:?}", c.id);
        }
    }

    /// O aviso fica no piso e não cobre carteira nem a área de espera.
    fn aviso_livre(l: &LayoutSala) {
        assert!(l.piso.contem(&l.aviso));
        assert!(!l.aviso.sobrepoe(&l.espera));
        for c in &l.carteiras {
            assert!(!l.aviso.sobrepoe(&c.area()), "{:?}", c.id);
        }
    }

    /// Roda `f` no layout de cada tamanho de `telas_testadas()`.
    fn em_todos(f: fn(&LayoutSala)) {
        for (w, h) in telas_testadas() {
            f(&layout_sala(w, h));
        }
    }

    #[test]
    fn retangulo_sobrepoe_e_contem() {
        let a = r(0.0, 0.0, 10.0, 10.0);
        assert!(!a.sobrepoe(&r(10.0, 0.0, 5.0, 5.0)));
        assert!(!a.sobrepoe(&r(0.0, 10.0, 5.0, 5.0)));
        assert!(a.sobrepoe(&r(9.0, 9.0, 5.0, 5.0)));
        assert!(a.contem(&r(2.0, 2.0, 3.0, 3.0)));
        assert!(!a.contem(&r(8.0, 8.0, 3.0, 3.0)));
        assert_eq!(a.uniao(&r(5.0, -2.0, 10.0, 4.0)), r(0.0, -2.0, 15.0, 12.0));
        assert_eq!(a.encolhido(1.0), r(1.0, 1.0, 8.0, 8.0));
    }

    #[test]
    fn lousa_tem_um_terco_da_altura_em_varias_resolucoes() {
        for (w, h) in RESOLUCOES_DE_REFERENCIA {
            let l = layout_sala(w, h);
            let proporcao = l.lousa.altura / h;
            assert!(
                (proporcao - PROPORCAO_LOUSA).abs() <= TOLERANCIA_LOUSA,
                "{w}x{h}: {proporcao}"
            );
        }
    }

    /// O botão do estudo é a união da 2ª linha da grade, dentro da faixa, sem tocar o das provas.
    fn botao_estudo_na_segunda_linha(l: &LayoutSala) {
        let b = l.botao_estudo();
        let linha = &l.botoes_aula[BOTOES_AULA_COLUNAS..2 * BOTOES_AULA_COLUNAS];
        let esperado = linha.iter().copied().reduce(|a, c| a.uniao(&c)).unwrap();
        assert_eq!(b, esperado);
        assert!(l.faixa_aula.contem(&b), "botão do estudo na faixa");
        assert!(b.largura > 0.0 && b.altura > 0.0);
        assert!(!b.sobrepoe(&l.botao_provas()), "estudo x provas");
        for (nome, outro) in [
            ("legenda", &l.legenda),
            ("estado da aula", &l.estado_aula),
            ("caderno", &l.botao_caderno),
        ] {
            assert!(!b.sobrepoe(outro), "botão do estudo x {nome}");
        }
    }

    #[test]
    fn botao_estudo_e_a_segunda_linha() {
        em_todos(botao_estudo_na_segunda_linha);
    }

    #[test]
    fn botao_provas_na_faixa_sem_sobrepor() {
        em_todos(botao_provas_livre);
    }

    #[test]
    fn tudo_dentro_da_tela() {
        em_todos(dentro_da_tela);
    }

    #[test]
    fn carteiras_nos_dois_tercos_inferiores() {
        em_todos(nos_dois_tercos_inferiores);
    }

    #[test]
    fn carteiras_nao_se_sobrepoem() {
        em_todos(sem_sobreposicao_entre_carteiras);
    }

    #[test]
    fn carteiras_nao_sobrepoem_lousa_nem_professor() {
        em_todos(carteiras_longe_de_lousa_e_professor);
    }

    #[test]
    fn professor_ao_lado_da_lousa_sem_sobrepor() {
        em_todos(professor_ao_lado);
    }

    #[test]
    fn carteiras_viradas_para_a_lousa() {
        em_todos(virada_para_a_lousa);
    }

    #[test]
    fn ids_estaveis_em_qualquer_tamanho() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            let ids: Vec<IdCarteira> = l.carteiras.iter().map(|c| c.id).collect();
            assert_eq!(ids, ids_carteiras().collect::<Vec<_>>(), "{w}x{h}");
            for c in &l.carteiras {
                let esperado = (c.fileira - 1) * l.grade.colunas + c.coluna;
                assert_eq!(c.id.0, esperado);
                assert_eq!(l.carteira(c.id), Some(c));
            }
        }
        assert!(
            layout_sala(1280.0, 720.0)
                .carteira(IdCarteira(25))
                .is_none()
        );
    }

    #[test]
    fn grade_conforme_o_tamanho() {
        assert_eq!(
            layout_sala(1280.0, 720.0).grade,
            Grade {
                colunas: 6,
                fileiras: 4
            }
        );
        assert_eq!(
            layout_sala(720.0, 1280.0).grade,
            Grade {
                colunas: 4,
                fileiras: 6
            }
        );
        for (w, h) in telas_testadas() {
            let g = layout_sala(w, h).grade;
            assert_eq!(g.colunas * g.fileiras, TOTAL_CARTEIRAS);
        }
    }

    #[test]
    fn tamanho_invalido_usa_o_minimo() {
        let minimo = layout_sala(LARGURA_MINIMA, ALTURA_MINIMA);
        assert_eq!(minimo.tela, r(0.0, 0.0, 320.0, 360.0));
        assert_eq!(layout_sala(0.0, 0.0), minimo);
        assert_eq!(layout_sala(f32::NAN, -5.0), minimo);
        assert_eq!(layout_sala(100.0, 100.0), minimo);
        conferir_invariantes(&minimo);
        assert!((minimo.lousa.altura / 360.0 - PROPORCAO_LOUSA).abs() <= TOLERANCIA_LOUSA);
    }

    #[test]
    fn layout_deterministico() {
        assert_eq!(layout_sala(1366.0, 768.0), layout_sala(1366.0, 768.0));
    }

    #[test]
    fn rotulos_da_sala() {
        assert_eq!(IdCarteira(7).rotulo(), "Carteira 7");
        assert_eq!(ROTULO_SALA, "Sala de aula");
        assert_eq!(ROTULO_LOUSA, "Lousa");
        assert_eq!(ROTULO_PROFESSOR, "Professor");
        assert_eq!(ROTULO_ESPERA, "Área de espera");
    }

    #[test]
    fn area_de_espera_livre() {
        em_todos(espera_livre);
        let paisagem = layout_sala(1280.0, 720.0).espera;
        assert!(paisagem.altura > paisagem.largura);
        let retrato = layout_sala(720.0, 1280.0).espera;
        assert!(retrato.largura > retrato.altura);
    }

    /// Fixa a espessura da espera (0,20 do lado menor da área útil) com as medidas de referência: com a turma cheia
    /// (2 colunas) a vaga fica com 42,8 px de altura em 1280×720 (com 0,16 eram 34,3 px).
    #[test]
    fn espessura_da_espera_fixada() {
        assert_eq!(PROPORCAO_ESPERA, 0.20);
        let paisagem = layout_sala(1280.0, 720.0);
        assert!((paisagem.espera.largura - 57.12).abs() < 0.01);
        let vaga = paisagem.vaga_espera(0, MAX_ALUNOS).expect("vaga existe");
        assert!((vaga.altura - 42.84).abs() < 0.01, "{} px", vaga.altura);
        let retrato = layout_sala(720.0, 1280.0);
        assert!((retrato.espera.altura - 105.71).abs() < 0.01);
    }

    #[test]
    fn vagas_de_espera_dentro_e_disjuntas() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            for total in 1..=MAX_ALUNOS {
                let vagas: Vec<Retangulo> = (0..total)
                    .map(|i| l.vaga_espera(i, total).expect("vaga existe"))
                    .collect();
                assert!(l.vaga_espera(total, total).is_none());
                for (i, a) in vagas.iter().enumerate() {
                    assert!(l.espera.contem(a), "{w}x{h} total {total} vaga {i}");
                    assert!((a.largura / a.altura - ASPECTO_ALUNO).abs() < 1e-3);
                    for b in &vagas[i + 1..] {
                        assert!(!a.sobrepoe(b), "{w}x{h} total {total}");
                    }
                }
            }
            assert!(l.vaga_espera(0, 0).is_none());
        }
    }

    #[test]
    fn vaga_legivel_com_a_turma_cheia() {
        for (w, h) in RESOLUCOES_DE_REFERENCIA {
            let l = layout_sala(w, h);
            for i in 0..MAX_ALUNOS {
                let v = l.vaga_espera(i, MAX_ALUNOS).expect("vaga existe");
                assert!(v.altura >= 40.0, "{w}x{h} vaga {i}: {} px", v.altura);
            }
        }
    }

    #[test]
    fn vagas_ate_3_iguais_as_de_hoje() {
        let l = layout_sala(1280.0, 720.0);
        let e = l.espera;
        assert!(e.altura >= e.largura, "em 1280x720 a espera é uma coluna");
        for total in 1..=3usize {
            for i in 0..total {
                let (n, k) = (total as f32, i as f32);
                let celula = Retangulo {
                    x: e.x,
                    y: e.y + k * e.altura / n,
                    largura: e.largura,
                    altura: e.altura / n,
                };
                let altura = (0.9 * celula.altura).min(0.9 * celula.largura / ASPECTO_ALUNO);
                let largura = ASPECTO_ALUNO * altura;
                let de_hoje = Retangulo {
                    x: celula.centro_x() - largura / 2.0,
                    y: celula.y + (celula.altura - altura) / 2.0,
                    largura,
                    altura,
                };
                assert_eq!(
                    l.vaga_espera(i, total),
                    Some(de_hoje),
                    "total {total} vaga {i}"
                );
            }
        }
    }

    #[test]
    fn carteira_em_ponto() {
        let l = layout_sala(1280.0, 720.0);
        for c in &l.carteiras {
            let a = c.area();
            assert_eq!(
                l.carteira_em(a.centro_x(), a.y + a.altura / 2.0),
                Some(c.id)
            );
        }
        let e = l.espera;
        assert_eq!(l.carteira_em(e.centro_x(), e.y + e.altura / 2.0), None);
        let b = l.lousa;
        assert_eq!(l.carteira_em(b.centro_x(), b.y + b.altura / 2.0), None);
        assert_eq!(l.carteira_em(-1.0, -1.0), None);
    }

    #[test]
    fn grade_id_e_vizinha() {
        let g = Grade {
            colunas: 6,
            fileiras: 4,
        };
        assert_eq!(g.id(2, 1), IdCarteira(7));
        assert_eq!(g.posicao(IdCarteira(7)), Some((2, 1)));
        assert_eq!(g.posicao(IdCarteira(0)), None);
        assert_eq!(g.posicao(IdCarteira(25)), None);
        let v = |id: u8, d| g.vizinha(IdCarteira(id), d).0;
        assert_eq!(v(1, Direcao::Esquerda), 1);
        assert_eq!(v(1, Direcao::Direita), 2);
        assert_eq!(v(1, Direcao::Baixo), 7);
        assert_eq!(v(7, Direcao::Cima), 1);
        assert_eq!(v(6, Direcao::Direita), 6);
        assert_eq!(v(24, Direcao::Baixo), 24);
        assert_eq!(v(1, Direcao::Cima), 1);
        assert_eq!(v(0, Direcao::Baixo), 0);
        for g in GRADES {
            for id in ids_carteiras() {
                let (f, c) = g.posicao(id).expect("id válido");
                assert_eq!(g.id(f, c), id);
            }
        }
    }

    #[test]
    fn lugar_do_aluno_dentro_da_carteira() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            for c in &l.carteiras {
                let lugar = c.lugar_aluno();
                assert!(c.area().contem(&lugar), "{w}x{h} {:?}", c.id);
                for o in l.carteiras.iter().filter(|o| o.id != c.id) {
                    assert!(
                        !lugar.sobrepoe(&o.area()),
                        "{w}x{h} {:?} x {:?}",
                        c.id,
                        o.id
                    );
                }
            }
        }
    }

    #[test]
    fn aviso_nao_cobre_carteiras_nem_espera() {
        em_todos(aviso_livre);
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            let esperado = if w - 2.0 * l.margem() >= LARGURA_AVISO_UMA_LINHA {
                1
            } else {
                2
            };
            assert_eq!(l.aviso_linhas, esperado, "{w}x{h}");
        }
        assert_eq!(layout_sala(1280.0, 720.0).aviso_linhas, 1);
        assert_eq!(layout_sala(720.0, 1280.0).aviso_linhas, 2);
    }

    #[test]
    fn id_existe_so_de_1_a_24() {
        let existe = |n: u8| IdCarteira(n).existe();
        assert!(!existe(0));
        assert!(existe(1));
        assert!(existe(24));
        assert!(!existe(25));
    }

    #[test]
    fn faixa_da_aula_nao_cobre_nada() {
        em_todos(faixa_da_aula_livre);
    }

    #[test]
    fn botoes_da_aula_em_grade() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            let b = &l.botoes_aula;
            for (i, r) in b.iter().enumerate() {
                assert!(
                    (r.largura - b[0].largura).abs() < 1e-3,
                    "{w}x{h}: largura de {i}"
                );
                assert!(
                    (r.altura - b[0].altura).abs() < 1e-3,
                    "{w}x{h}: altura de {i}"
                );
                let (linha, coluna) = (i / BOTOES_AULA_COLUNAS, i % BOTOES_AULA_COLUNAS);
                assert!(
                    (r.y - b[linha * BOTOES_AULA_COLUNAS].y).abs() < 1e-3,
                    "{w}x{h}: linha de {i}"
                );
                assert!((r.x - b[coluna].x).abs() < 1e-3, "{w}x{h}: coluna de {i}");
                if i > 0 {
                    // Por linhas: o próximo fica à direita ou, ao virar de linha, abaixo e à esquerda.
                    let anterior = &b[i - 1];
                    assert!(
                        r.x > anterior.x || r.y > anterior.base() - EPSILON,
                        "{w}x{h}: ordem de {i}"
                    );
                }
            }
        }
        let larga = layout_sala(1280.0, 720.0);
        assert!(larga.legenda.direita() < larga.botoes_aula[0].x);
        assert!((larga.estado_aula.y - larga.botoes_aula[0].y).abs() < 1e-3);
        let estreita = layout_sala(720.0, 1280.0);
        assert!(estreita.legenda.base() <= estreita.botoes_aula[0].y);
        assert_eq!(ROTULO_FAIXA_AULA, "Faixa da aula");
    }

    /// A legenda tem 2 linhas nas telas de referência e 3 na menor tela, onde ela é estreita; com 3 linhas ela
    /// ganha altura para elas (cada linha da fonte mínima pede ao menos 14 px).
    #[test]
    fn legenda_estreita_ganha_linhas_e_altura() {
        for (w, h) in RESOLUCOES_DE_REFERENCIA {
            assert_eq!(layout_sala(w, h).legenda_linhas, 2, "{w}x{h}");
        }
        let minimo = layout_sala(LARGURA_MINIMA, ALTURA_MINIMA);
        assert_eq!(minimo.legenda_linhas, 3);
        assert!(
            minimo.legenda.altura >= 3.0 * 14.0,
            "{}",
            minimo.legenda.altura
        );
        conferir_invariantes(&minimo);
    }

    #[test]
    fn painel_nao_cobre_o_que_e_da_sala() {
        em_todos(painel_livre);
        assert_eq!(ROTULO_PAINEL, "Painel da aula");
    }

    #[test]
    fn botao_do_caderno_na_direita_da_legenda() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            let b = &l.botao_caderno;
            assert!(
                (b.largura - l.botoes_aula[0].largura).abs() < 1e-3,
                "{w}x{h}: largura de um botão da grade"
            );
            assert!(b.x >= l.legenda.direita(), "{w}x{h}: à direita da legenda");
            assert!(
                (b.direita() - (l.legenda.direita() + l.margem() / 2.0 + b.largura)).abs() < 1e-3,
                "{w}x{h}: encosta no fim do bloco da legenda"
            );
            assert!(
                (b.y - l.estado_aula.y).abs() < 1e-3
                    && (b.altura - (l.estado_aula.altura + l.legenda.altura)).abs() < 1e-3,
                "{w}x{h}: tem a altura do bloco da legenda"
            );
            assert!(b.altura >= 26.0, "{w}x{h}: altura {}", b.altura);
        }
    }

    #[test]
    fn colunas_alternativas_por_largura() {
        for (largura, colunas) in [
            (0.0, 1),
            (179.0, 1),
            (180.0, 1),
            (359.0, 1),
            (360.0, 2),
            (539.0, 2),
            (540.0, 3),
            (719.0, 3),
            (720.0, 3),
            (899.0, 3),
            (900.0, 5),
            (1251.0, 5),
            (3840.0, 5),
        ] {
            assert_eq!(colunas_alternativas(largura), colunas, "{largura}");
        }
    }

    #[test]
    fn faixa_de_aviso_dentro_da_tela() {
        for (w, h) in telas_testadas() {
            let l = layout_sala(w, h);
            assert!(l.tela.contem(&l.aviso), "{w}x{h}");
            assert!(l.aviso.y >= l.piso.y, "{w}x{h}");
            assert!((l.aviso.centro_x() - l.tela.largura / 2.0).abs() < 1e-3);
        }
    }
}
