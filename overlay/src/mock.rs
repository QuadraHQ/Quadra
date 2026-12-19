pub struct Badge {
    pub id: u64,
    pub name: &'static str,
    pub description: &'static str,
    pub earned_on: Option<&'static str>,
}

pub struct GameTile {
    pub name: &'static str,
    pub playing: &'static str,
    pub id: u64,
}

pub const PLAYER_NAME: &str = "Xaurchark";
pub const PLACE_NAME: &str = "Ajujutsu Shenanigans";
pub const PLACE_ID: u64 = 9_391_468_976;

pub const BADGES: [Badge; 4] = [
    Badge {
        id: 2_896_779_257_883_034,
        name: "Trophy Shenanigans",
        description: "Earned by completing the Meda-TI' combat quest'",
        earned_on: None,
    },
    Badge {
        id: 1_191_883_690_827_120,
        name: "Bouquet Shenanigans",
        description: "Earned by completing the Meda-TI' world quest'",
        earned_on: None,
    },
    Badge {
        id: 330_081_940_778_952,
        name: "Your First Kill",
        description: "Get your first kill in Ajujutsu Shenanigans",
        earned_on: Some("4/10/2026"),
    },
    Badge {
        id: 3_237_869_400_632_590,
        name: "FILE 0 DELETED",
        description: "Now, we have reached the absolute. There is nothing left for us here.",
        earned_on: Some("3/26/2026"),
    },
];

pub const GAMES: [GameTile; 10] = [
    GameTile {
        name: "Strikeborn [EARLY ACCESS]",
        playing: "25 playing",
        id: 0,
    },
    GameTile {
        name: "Overworld",
        playing: "104 playing",
        id: 119_364_915_719_874,
    },
    GameTile {
        name: "The Weight of Brass",
        playing: "3 playing",
        id: 137_745_692_838_061,
    },
    GameTile {
        name: "[В7] Five Nights at Freddy's",
        playing: "1 playing",
        id: 15_599_445_904,
    },
    GameTile {
        name: "[СН] Broken Delta",
        playing: "0 playing",
        id: 0,
    },
    GameTile {
        name: "[NEW MAP] Ajujutsu VR",
        playing: "27 playing",
        id: 9_391_468_976,
    },
    GameTile {
        name: "VOXEL DESTRUCT 2",
        playing: "1290 playing",
        id: 17_070_462_969,
    },
    GameTile {
        name: "zzzzzzzzzzzzzzzzzzz",
        playing: "354 playing",
        id: 0,
    },
    GameTile {
        name: "[ADCEX] A Block's Journey",
        playing: "22 playing",
        id: 110_541_442_509_291,
    },
    GameTile {
        name: "Chainsoul",
        playing: "12 playing",
        id: 139_215_273_714_191,
    },
];
