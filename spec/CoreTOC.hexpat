#pragma description Diablo IV CoreTOC.dat (SNO ID -> type, name)
#pragma magic [ 11 66 DE BC ] @ 0x00
#pragma endian little
#pragma array_limit 0x10000

import std.core;
import std.io;
import std.math;

// Assets shown per type. The file has about 890,000: raising this makes ImHex slow.
const u32 SHOW = 20;

// Not in the file: names from src/types.rs
enum Type : u32 {
    Actor = 1, NPCComponentSet = 2, AIBehavior = 3, AIState = 4, AmbientSound = 5, Anim = 6,
    Anim2D = 7, AnimSet = 8, Appearance = 9, Hero = 10, Cloth = 11, Conversation = 12,
    ConversationList = 13, EffectGroup = 14, Encounter = 15, Explosion = 17, FlagSet = 18,
    Font = 19, GameBalance = 20, Global = 21, LevelArea = 22, Light = 23, MarkerSet = 24,
    Observer = 26, Particle = 27, Physics = 28, Power = 29, Quest = 31, Rope = 32, Scene = 33,
    Script = 35, ShaderMap = 36, Shader = 37, Shake = 38, SkillKit = 39, Sound = 40,
    StringList = 42, Surface = 43, Texture = 44, Trail = 45, UI = 46, Weather = 47,
    World = 48, Recipe = 49, Condition = 51, TreasureClass = 52, Account = 53, Material = 57,
    Lore = 59, Reverb = 60, Music = 62, Tutorial = 63, ControlScheme = 65, AnimTree = 67,
    Vibration = 68, wWiseSoundBank = 71, Speaker = 72, Item = 73, PlayerClass = 74,
    FogVolume = 76, Biome = 77, Wall = 78, SoundTable = 79, Subzone = 80, MaterialValue = 81,
    MonsterFamily = 82, TileSet = 83, Population = 84, MaterialValueSet = 85, WorldState = 86,
    Schedule = 87, VectorField = 88, PvPMode = 89, Storyboard = 90, POI = 91, Territory = 92,
    AudioContext = 93, VOProcess = 94, DemonScroll = 95, QuestChain = 96, LoudnessPreset = 97,
    ItemType = 98, Achievement = 99, Crafter = 100, HoudiniParticlesSim = 101, Movie = 102,
    TiledStyle = 103, Affix = 104, Reputation = 105, ParagonNode = 106, MonsterAffix = 107,
    ParagonBoard = 108, SetItemBonus = 109, StoreProduct = 110, ParagonGlyph = 111,
    ParagonGlyphAffix = 112, Challenge = 114, MarkingShape = 115, ItemRequirement = 116,
    Boost = 117, Emote = 118, Jewelry = 119, PlayerTitle = 120, Emblem = 121, Dye = 122,
    FogOfWar = 123, ParagonThreshold = 124, AIAwareness = 125, TrackedReward = 126,
    CollisionSettings = 127, Aspect = 128, ABTest = 129, Stagger = 130, EyeColor = 131,
    Makeup = 132, MarkingColor = 133, HairColor = 134, DungeonAffix = 135, Activity = 136,
    Season = 137, HairStyle = 138, FacialHair = 139, Face = 140, MercenaryClass = 141,
    PassivePowerContainer = 142, MountProfile = 143, AICoordinator = 144, CrafterTab = 145,
    TownPortalCosmetic = 146, AxeTest = 147, Wizard = 148, FootstepTable = 149, Modal = 150,
    CollectiblePower = 151, AppearanceSet = 152, Preset = 153, PreviewComposition = 154,
    SpawnPool = 155, Raid = 156, BattlePassTier = 157, Zone = 158, DeathKit = 160, Snippet = 161,
    CommunityModifier = 162, GenericNodeGraph = 163, UserDefinedData = 164, DataStore = 165,
    BehaviorContainer = 166, ActorService = 167, DamageRemap = 168, Vendor = 169,
    GenericSkillTree = 170, Crowd = 172, CrowdTemplates = 173, CrowdPlacements = 174,
    VisualRemap = 175, PowerModifier = 176, UIDesignerNotification = 177, HoudiniDigitalAsset = 178,
    HoudiniDigitalAssetPreset = 179, Indicator = 180, Pip = 181,
};

struct Header {
    u32 magic;
    u32 types;
    u32 count[types];      // assets of each type
    u32 offset[types];     // of each type's data, from the end of the header
    u32 count2[types];     // same as count in build 3.3.1.74542
    u32 hash[types];       // unknown: looks like a hash
    u32 unknown;
};

struct Asset {
    Type type;
    u32 id;                // SNO ID: base/meta/<id>, base/payload/<id>, ...
    u32 name_offset;       // from the end of the type's asset array
    char name[] @ parent.names + name_offset;
} [[format("format_asset")]];

fn format_asset(ref Asset a) {
    return std::format("{} {}", a.id, a.name);
};

struct Group {
    u32 index = std::core::array_index();
    u32 count = header.count[index];
    u32 start = sizeof(header) + header.offset[index];
    u32 names = start + 12 * count;
    Type type = index;
    Asset assets[std::math::min(count, SHOW)] @ start;
} [[format("format_group")]];

fn format_group(ref Group g) {
    return std::format("{}: {}", g.type, g.count);
};

Header header @ 0x00;
Group groups[header.types] @ sizeof(header);
