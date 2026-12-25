//! What kinds of asset there are. The game's files only number them.
//!
//! Names and extensions are those of CASCExplorer; the names it lacks are D4AssetBrowser's, from d4data's snoGroups.json.

use std::borrow::Cow;

use crate::util::any_glob;

type Table = &'static [(u32, &'static str)];

#[rustfmt::skip]
const TYPES: Table = &[
    (1, "Actor"), (2, "NPCComponentSet"), (3, "AIBehavior"), (4, "AIState"), (5, "AmbientSound"), (6, "Anim"),
    (7, "Anim2D"), (8, "AnimSet"), (9, "Appearance"), (10, "Hero"), (11, "Cloth"), (12, "Conversation"),
    (13, "ConversationList"), (14, "EffectGroup"), (15, "Encounter"), (17, "Explosion"), (18, "FlagSet"),
    (19, "Font"), (20, "GameBalance"), (21, "Global"), (22, "LevelArea"), (23, "Light"), (24, "MarkerSet"),
    (26, "Observer"), (27, "Particle"), (28, "Physics"), (29, "Power"), (31, "Quest"), (32, "Rope"), (33, "Scene"),
    (35, "Script"), (36, "ShaderMap"), (37, "Shader"), (38, "Shake"), (39, "SkillKit"), (40, "Sound"),
    (42, "StringList"), (43, "Surface"), (44, "Texture"), (45, "Trail"), (46, "UI"), (47, "Weather"),
    (48, "World"), (49, "Recipe"), (51, "Condition"), (52, "TreasureClass"), (53, "Account"), (57, "Material"),
    (59, "Lore"), (60, "Reverb"), (62, "Music"), (63, "Tutorial"), (65, "ControlScheme"), (67, "AnimTree"),
    (68, "Vibration"), (71, "wWiseSoundBank"), (72, "Speaker"), (73, "Item"), (74, "PlayerClass"),
    (76, "FogVolume"), (77, "Biome"), (78, "Wall"), (79, "SoundTable"), (80, "Subzone"), (81, "MaterialValue"),
    (82, "MonsterFamily"), (83, "TileSet"), (84, "Population"), (85, "MaterialValueSet"), (86, "WorldState"),
    (87, "Schedule"), (88, "VectorField"), (89, "PvPMode"), (90, "Storyboard"), (91, "POI"), (92, "Territory"),
    (93, "AudioContext"), (94, "VOProcess"), (95, "DemonScroll"), (96, "QuestChain"), (97, "LoudnessPreset"),
    (98, "ItemType"), (99, "Achievement"), (100, "Crafter"), (101, "HoudiniParticlesSim"), (102, "Movie"),
    (103, "TiledStyle"), (104, "Affix"), (105, "Reputation"), (106, "ParagonNode"), (107, "MonsterAffix"),
    (108, "ParagonBoard"), (109, "SetItemBonus"), (110, "StoreProduct"), (111, "ParagonGlyph"),
    (112, "ParagonGlyphAffix"), (114, "Challenge"), (115, "MarkingShape"), (116, "ItemRequirement"),
    (117, "Boost"), (118, "Emote"), (119, "Jewelry"), (120, "PlayerTitle"), (121, "Emblem"), (122, "Dye"),
    (123, "FogOfWar"), (124, "ParagonThreshold"), (125, "AIAwareness"), (126, "TrackedReward"),
    (127, "CollisionSettings"), (128, "Aspect"), (129, "ABTest"), (130, "Stagger"), (131, "EyeColor"),
    (132, "Makeup"), (133, "MarkingColor"), (134, "HairColor"), (135, "DungeonAffix"), (136, "Activity"),
    (137, "Season"), (138, "HairStyle"), (139, "FacialHair"), (140, "Face"), (141, "MercenaryClass"),
    (142, "PassivePowerContainer"), (143, "MountProfile"), (144, "AICoordinator"), (145, "CrafterTab"),
    (146, "TownPortalCosmetic"), (147, "AxeTest"), (148, "Wizard"), (149, "FootstepTable"), (150, "Modal"),
    (151, "CollectiblePower"), (152, "AppearanceSet"), (153, "Preset"), (154, "PreviewComposition"),
    (155, "SpawnPool"), (156, "Raid"), (157, "BattlePassTier"), (158, "Zone"), (160, "DeathKit"), (161, "Snippet"),
    (162, "CommunityModifier"), (163, "GenericNodeGraph"), (164, "UserDefinedData"), (165, "DataStore"),
    (166, "BehaviorContainer"), (167, "ActorService"), (168, "DamageRemap"), (169, "Vendor"),
    (170, "GenericSkillTree"), (172, "Crowd"), (173, "CrowdTemplates"), (174, "CrowdPlacements"),
    (175, "VisualRemap"), (176, "PowerModifier"), (177, "UIDesignerNotification"), (178, "HoudiniDigitalAsset"),
    (179, "HoudiniDigitalAssetPreset"), (180, "Indicator"), (181, "Pip"),
];

#[rustfmt::skip]
const EXTENSIONS: Table = &[
    (1, "acr"), (2, "npc"), (3, "aib"), (4, "ais"), (5, "ams"), (6, "ani"), (7, "an2"), (8, "ans"), (9, "app"),
    (10, "hro"), (11, "clt"), (12, "cnv"), (13, "cnl"), (14, "efg"), (15, "enc"), (17, "xpl"), (18, "flg"),
    (19, "fnt"), (20, "gam"), (21, "glo"), (22, "lvl"), (23, "lit"), (24, "mrk"), (26, "obs"), (27, "prt"),
    (28, "phy"), (29, "pow"), (31, "qst"), (32, "rop"), (33, "scn"), (35, "scr"), (36, "shm"), (37, "shd"),
    (38, "shk"), (39, "skl"), (40, "snd"), (42, "stl"), (43, "srf"), (44, "tex"), (45, "trl"), (46, "ui"),
    (47, "wth"), (48, "wrl"), (49, "rcp"), (51, "cnd"), (52, "trs"), (53, "acc"), (57, "mat"), (59, "lor"),
    (60, "rev"), (62, "mus"), (63, "tut"), (67, "ant"), (68, "vib"), (71, "wsb"), (72, "spk"), (73, "itm"),
    (74, "pcl"), (76, "fog"), (77, "bio"), (78, "wal"), (79, "sdt"), (80, "sbz"), (81, "mtv"), (82, "mfm"),
    (83, "tst"), (84, "pop"), (85, "mvs"), (86, "wst"), (87, "sch"), (88, "vfd"), (90, "stb"), (92, "ter"),
    (93, "auc"), (94, "vop"), (95, "dss"), (96, "qc"), (97, "lou"), (98, "itt"), (99, "ach"), (100, "crf"),
    (101, "hps"), (102, "vid"), (103, "tsl"), (104, "aff"), (105, "rep"), (106, "pgn"), (107, "maf"), (108, "pbd"),
    (109, "set"), (110, "prd"), (111, "gph"), (112, "gaf"), (114, "cha"), (115, "msh"), (116, "irq"), (117, "bst"),
    (118, "emo"), (119, "jwl"), (120, "pt"), (121, "emb"), (122, "dye"), (123, "fow"), (124, "pth"), (125, "aia"),
    (126, "trd"), (127, "col"), (128, "asp"), (129, "abt"), (130, "stg"), (131, "eye"), (132, "mak"), (133, "mcl"),
    (134, "hcl"), (135, "dax"), (136, "act"), (137, "sea"), (138, "har"), (139, "fhr"), (140, "fac"), (141, "mrc"),
    (142, "ppc"), (143, "mpp"), (144, "aic"), (145, "ctb"), (146, "tpc"), (147, "axe"), (148, "wiz"), (149, "fst"),
    (150, "mdl"), (151, "cpw"), (152, "aps"), (153, "pst"), (154, "pvc"), (155, "spn"), (156, "rdx"), (157, "bpt"),
    (158, "zon"), (159, "ggu"), (160, "dtk"), (161, "snp"), (162, "cmo"), (163, "gng"), (164, "udd"), (165, "fds"),
    (166, "bvr"), (167, "asv"), (168, "dmg"),
];

/// A type of asset, by its number.
#[derive(Clone, Copy, Debug)]
pub struct AssetType {
    group: u32,
}

impl AssetType {
    pub fn new(group: u32) -> Self {
        Self { group }
    }

    /// Its name, or its number when no name is known.
    pub fn name(self) -> Cow<'static, str> {
        let known = Self::find(TYPES, self.group);
        match known {
            Some(name) => name.into(),
            None => self.group.to_string().into(),
        }
    }

    /// Its extension, or its number in three digits when none is known.
    pub fn extension(self) -> Cow<'static, str> {
        let known = Self::find(EXTENSIONS, self.group);
        match known {
            Some(extension) => extension.into(),
            None => format!("{:03}", self.group).into(),
        }
    }

    /// Whether any pattern matches the name or the number of the type; with no patterns, everything does.
    pub fn is_wanted(group: Option<u32>, wanted: &[String]) -> bool {
        if wanted.is_empty() {
            return true;
        }
        let Some(group) = group else {
            return false;
        };
        let name = Self::new(group).name();
        let number = group.to_string();
        any_glob(wanted, &name) || any_glob(wanted, &number)
    }

    fn find(table: Table, group: u32) -> Option<&'static str> {
        let at = table.binary_search_by_key(&group, |entry| entry.0).ok()?;
        let (_, text) = table[at];
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_have_a_name_or_a_number() {
        assert!([TYPES, EXTENSIONS].iter().all(|t| t.is_sorted_by(|a, b| a.0 < b.0)));
        let name = |group| AssetType::new(group).name();
        let extension = |group| AssetType::new(group).extension();
        assert_eq!(
            (name(44), name(181), name(9999)),
            ("Texture".into(), "Pip".into(), "9999".into())
        );
        assert_eq!(
            (extension(44), extension(181), extension(7000)),
            ("tex".into(), "181".into(), "7000".into())
        );
        for wanted in ["texture", "44", "tex*"] {
            assert!(AssetType::is_wanted(Some(44), &[wanted.into()]), "{wanted}");
        }
        assert!(
            !AssetType::is_wanted(Some(4), &["44".into()])
                && !AssetType::is_wanted(None, &["*".into()])
                && AssetType::is_wanted(None, &[])
        );
    }
}
