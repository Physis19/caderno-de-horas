//! Percebe quando a pessoa saiu e deixou o cronômetro ligado. Só faz contas:
//! recebe a hora e o tempo sem uso, e por isso pode ser testado sem esperar.

/// Uma pausa deste tamanho entre duas observações indica PC suspenso ou app fechado.
const SALTO_MS: i64 = 120_000;

#[derive(Default)]
pub struct Vigia {
    ultimo: i64,
    fora_desde: Option<i64>,
    /// Ausência à espera de resposta: (início, fim).
    pub pendente: Option<(i64, i64)>,
}

impl Vigia {
    pub fn reiniciar(&mut self, agora: i64) {
        *self = Vigia { ultimo: agora, ..Default::default() };
    }

    /// Início da ausência atual, respondida ou não. É o que fica gravado, para que
    /// a pergunta sobreviva se o PC desligar com a pessoa fora.
    pub fn ausente_desde(&self) -> Option<i64> {
        self.pendente.map(|(i, _)| i).or(self.fora_desde)
    }

    /// Devolve `true` quando a pessoa acabou de voltar e é hora de perguntar.
    /// `limite` é `None` quando ela desligou o aviso; a suspensão continua valendo.
    pub fn observar(&mut self, agora: i64, ocioso: i64, limite: Option<i64>) -> bool {
        let anterior = std::mem::replace(&mut self.ultimo, agora);
        if self.pendente.is_some() {
            return false;
        }
        let parado = limite.is_some_and(|l| ocioso >= l);
        if agora - anterior > SALTO_MS {
            self.fora_desde.get_or_insert(anterior);
        }
        if parado {
            self.fora_desde.get_or_insert(agora - ocioso);
            return false;
        }
        if let Some(inicio) = self.fora_desde.take() {
            self.pendente = Some((inicio, agora));
            return true;
        }
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const MIN: i64 = 60_000;
    const LIMITE: Option<i64> = Some(15 * MIN);

    fn vigia() -> Vigia {
        let mut v = Vigia::default();
        v.reiniciar(0);
        v
    }

    #[test]
    fn uso_normal_nao_pergunta() {
        let mut v = vigia();
        for i in 1..100 {
            assert!(!v.observar(i * MIN, 5_000, LIMITE));
        }
    }

    #[test]
    fn pergunta_so_na_volta_e_conta_desde_o_ultimo_uso() {
        let mut v = vigia();
        // último toque aos 10 min, volta aos 50
        for i in 1..50 {
            assert!(!v.observar(i * MIN, (i - 10).max(0) * MIN, LIMITE));
        }
        assert!(v.observar(50 * MIN, 1_000, LIMITE));
        assert_eq!(v.pendente, Some((10 * MIN, 50 * MIN)));
        assert!(!v.observar(51 * MIN, 0, LIMITE));
    }

    #[test]
    fn suspensao_pergunta_mesmo_com_aviso_desligado() {
        let mut v = vigia();
        v.observar(MIN, 0, None);
        assert!(v.observar(90 * MIN, 0, None));
        assert_eq!(v.pendente, Some((MIN, 90 * MIN)));
    }

    #[test]
    fn aviso_desligado_ignora_inatividade() {
        let mut v = vigia();
        for i in 1..200 {
            assert!(!v.observar(i * MIN, i * MIN, None));
        }
    }

    #[test]
    fn ausencia_sobrevive_ao_fechamento_do_app() {
        let mut v = vigia();
        for i in 1..=30 {
            v.observar(i * MIN, (i - 10).max(0) * MIN, LIMITE);
        }
        let gravado = v.ausente_desde().unwrap();
        assert_eq!(gravado, 10 * MIN);
        // o PC desligou; o app reabre aos 90 min
        let mut v = Vigia::default();
        v.reiniciar(gravado);
        assert!(v.observar(90 * MIN, 0, LIMITE));
        assert_eq!(v.pendente, Some((10 * MIN, 90 * MIN)));
        assert_eq!(v.ausente_desde(), Some(10 * MIN));
    }
}
