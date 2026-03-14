#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Acier,
    Combat,
    Dragon,
    Eau,
    Electrik,
    Fee,
    Feu,
    Glace,
    Insecte,
    Normal,
    Plante,
    Poison,
    Psy,
    Roche,
    Sol,
    Spectre,
    Tenebres,
    Vol,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effectiveness {
    NoEffect,
    NotVeryEffective,
    Normal,
    SuperEffective,
}

impl Effectiveness {
    pub const fn multiplier(self) -> f32 {
        match self {
            Effectiveness::NoEffect => 0.0,
            Effectiveness::NotVeryEffective => 0.5,
            Effectiveness::Normal => 1.0,
            Effectiveness::SuperEffective => 2.0,
        }
    }

    pub fn color(multiplier: f32) -> egui::Color32 {
        let hex_string = match multiplier {
            0.0 => "#35393B",
            0.25 => "#0BA63C",
            0.5 => "#1A6600",
            1.0 => "#4D4D00",
            2.0 => "#660000",
            4.0 => "#9E0F00",
            _ => "#FFFFFF",
        };
        egui::Color32::from_hex(hex_string).unwrap_or(egui::Color32::WHITE)
    }
}

impl Type {
    pub const COUNT: usize = 18;

    pub const ALL: [Type; Self::COUNT] = [
        Type::Acier,
        Type::Combat,
        Type::Dragon,
        Type::Eau,
        Type::Electrik,
        Type::Fee,
        Type::Feu,
        Type::Glace,
        Type::Insecte,
        Type::Normal,
        Type::Plante,
        Type::Poison,
        Type::Psy,
        Type::Roche,
        Type::Sol,
        Type::Spectre,
        Type::Tenebres,
        Type::Vol,
    ];

    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_french_name(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "acier" => Some(Type::Acier),
            "combat" => Some(Type::Combat),
            "dragon" => Some(Type::Dragon),
            "eau" => Some(Type::Eau),
            "electrik" | "electrique" | "\u{00E9}lectrik" | "\u{00E9}lectrique" => {
                Some(Type::Electrik)
            }
            "fee" | "f\u{00E9}e" => Some(Type::Fee),
            "feu" => Some(Type::Feu),
            "glace" => Some(Type::Glace),
            "insecte" => Some(Type::Insecte),
            "normal" => Some(Type::Normal),
            "plante" => Some(Type::Plante),
            "poison" => Some(Type::Poison),
            "psy" => Some(Type::Psy),
            "roche" => Some(Type::Roche),
            "sol" => Some(Type::Sol),
            "spectre" => Some(Type::Spectre),
            "tenebres" | "t\u{00E9}n\u{00E8}bres" => Some(Type::Tenebres),
            "vol" => Some(Type::Vol),
            _ => None,
        }
    }

    pub fn type_image_source(&self) -> egui::ImageSource<'static> {
        match self {
            Type::Acier => egui::include_image!("../assets/types/acier.png"),
            Type::Combat => egui::include_image!("../assets/types/combat.png"),
            Type::Dragon => egui::include_image!("../assets/types/dragon.png"),
            Type::Eau => egui::include_image!("../assets/types/eau.png"),
            Type::Electrik => egui::include_image!("../assets/types/\u{00E9}lectrik.png"),
            Type::Fee => egui::include_image!("../assets/types/f\u{00E9}e.png"),
            Type::Feu => egui::include_image!("../assets/types/feu.png"),
            Type::Glace => egui::include_image!("../assets/types/glace.png"),
            Type::Insecte => egui::include_image!("../assets/types/insecte.png"),
            Type::Normal => egui::include_image!("../assets/types/normal.png"),
            Type::Plante => egui::include_image!("../assets/types/plante.png"),
            Type::Poison => egui::include_image!("../assets/types/poison.png"),
            Type::Psy => egui::include_image!("../assets/types/psy.png"),
            Type::Roche => egui::include_image!("../assets/types/roche.png"),
            Type::Sol => egui::include_image!("../assets/types/sol.png"),
            Type::Spectre => egui::include_image!("../assets/types/spectre.png"),
            Type::Tenebres => egui::include_image!("../assets/types/t\u{00E9}n\u{00E8}bres.png"),
            Type::Vol => egui::include_image!("../assets/types/vol.png"),
        }
    }
}

pub struct TypeTable {
    pub table: [[Effectiveness; Type::COUNT]; Type::COUNT],
}

impl TypeTable {
    pub fn new() -> Self {
        let mut table = [[Effectiveness::Normal; Type::COUNT]; Type::COUNT];
        Self::fill_table(&mut table);
        Self { table }
    }

    pub fn fill_table(table: &mut [[Effectiveness; Type::COUNT]; Type::COUNT]) {
        use Effectiveness::{NoEffect, NotVeryEffective, SuperEffective};
        use Type::*;

        let mut set = |atk: Type, def: Type, eff: Effectiveness| {
            table[atk.idx()][def.idx()] = eff;
        };

        // Acier
        for def in [Glace, Roche, Fee] {
            set(Acier, def, SuperEffective);
        }
        for def in [Acier, Feu, Eau, Electrik] {
            set(Acier, def, NotVeryEffective);
        }

        // Combat
        for def in [Normal, Glace, Roche, Tenebres, Acier] {
            set(Combat, def, SuperEffective);
        }
        for def in [Poison, Vol, Psy, Insecte, Fee] {
            set(Combat, def, NotVeryEffective);
        }
        set(Combat, Spectre, NoEffect);

        // Dragon
        set(Dragon, Dragon, SuperEffective);
        set(Dragon, Acier, NotVeryEffective);
        set(Dragon, Fee, NoEffect);

        // Eau
        for def in [Feu, Sol, Roche] {
            set(Eau, def, SuperEffective);
        }
        for def in [Eau, Plante, Dragon] {
            set(Eau, def, NotVeryEffective);
        }

        // Electrik
        for def in [Eau, Vol] {
            set(Electrik, def, SuperEffective);
        }
        for def in [Electrik, Plante, Dragon] {
            set(Electrik, def, NotVeryEffective);
        }
        set(Electrik, Sol, NoEffect);

        // Fee
        for def in [Combat, Dragon, Tenebres] {
            set(Fee, def, SuperEffective);
        }
        for def in [Feu, Poison, Acier] {
            set(Fee, def, NotVeryEffective);
        }

        // Feu
        for def in [Plante, Glace, Insecte, Acier] {
            set(Feu, def, SuperEffective);
        }
        for def in [Feu, Eau, Roche, Dragon] {
            set(Feu, def, NotVeryEffective);
        }

        // Glace
        for def in [Plante, Sol, Vol, Dragon] {
            set(Glace, def, SuperEffective);
        }
        for def in [Feu, Eau, Glace, Acier] {
            set(Glace, def, NotVeryEffective);
        }

        // Insecte
        for def in [Plante, Psy, Tenebres] {
            set(Insecte, def, SuperEffective);
        }
        for def in [Feu, Combat, Poison, Vol, Spectre, Acier, Fee] {
            set(Insecte, def, NotVeryEffective);
        }

        // Normal
        for def in [Roche, Acier] {
            set(Normal, def, NotVeryEffective);
        }
        set(Normal, Spectre, NoEffect);

        // Plante
        for def in [Eau, Sol, Roche] {
            set(Plante, def, SuperEffective);
        }
        for def in [Feu, Plante, Poison, Vol, Insecte, Dragon, Acier] {
            set(Plante, def, NotVeryEffective);
        }

        // Poison
        for def in [Plante, Fee] {
            set(Poison, def, SuperEffective);
        }
        for def in [Poison, Sol, Roche, Spectre] {
            set(Poison, def, NotVeryEffective);
        }
        set(Poison, Acier, NoEffect);

        // Psy
        for def in [Combat, Poison] {
            set(Psy, def, SuperEffective);
        }
        for def in [Psy, Acier] {
            set(Psy, def, NotVeryEffective);
        }
        set(Psy, Tenebres, NoEffect);

        // Roche
        for def in [Feu, Glace, Vol, Insecte] {
            set(Roche, def, SuperEffective);
        }
        for def in [Combat, Sol, Acier] {
            set(Roche, def, NotVeryEffective);
        }

        // Sol
        for def in [Feu, Electrik, Poison, Roche, Acier] {
            set(Sol, def, SuperEffective);
        }
        for def in [Plante, Insecte] {
            set(Sol, def, NotVeryEffective);
        }
        set(Sol, Vol, NoEffect);

        // Spectre
        for def in [Psy, Spectre] {
            set(Spectre, def, SuperEffective);
        }
        set(Spectre, Tenebres, NotVeryEffective);
        set(Spectre, Normal, NoEffect);

        // Tenebres
        for def in [Psy, Spectre] {
            set(Tenebres, def, SuperEffective);
        }
        for def in [Combat, Tenebres, Fee] {
            set(Tenebres, def, NotVeryEffective);
        }

        // Vol
        for def in [Plante, Combat, Insecte] {
            set(Vol, def, SuperEffective);
        }
        for def in [Electrik, Roche, Acier] {
            set(Vol, def, NotVeryEffective);
        }
    }

    pub fn attack(&self, atk: Type, def1: Type, def2: Option<Type>) -> f32 {
        let eff1 = self.table[atk.idx()][def1.idx()].multiplier();
        let eff2 = def2.map_or(1.0, |d| self.table[atk.idx()][d.idx()].multiplier());
        eff1 * eff2
    }
}
