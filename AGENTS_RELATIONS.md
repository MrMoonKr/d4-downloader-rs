# 디아블로 IV 에셋 관계도

에셋 종류끼리 어떻게 이어지는지 정리한 문서입니다. `base/DependencyTable.dat`의 연결 6,421,438개를 종류별로 집계했습니다.
같은 의존 목록을 여러 에셋이 함께 가리키기도 해서, 표에 적힌 개수(5,625,452)보다 많습니다.
빌드 `3.3.1.74542` 기준입니다. 표의 구조와 씬별 목록은 [AGENTS_ASSETS.md](AGENTS_ASSETS.md)에, 모델 파일의 내부 구조는 [AGENTS_MODEL.md](AGENTS_MODEL.md)에 있습니다.

## 읽는 법

- **에셋 하나 = SNO ID 하나**입니다. `meta`, `payload`, `paylow`, `child`는 그 에셋을 나눠 담은 파일이므로 관계도에서는 하나로 봅니다.
- `A → B`는 A가 B를 쓴다는 뜻입니다.
- 조합인지 참조인지는 게임 파일에 적혀 있지 않습니다. 이 문서는 **전용 비율**로 나눴습니다.
  전용 비율은 A가 쓰는 B 가운데, 종류를 통틀어 쓰는 에셋이 하나뿐인 B의 비율입니다.

| 구분 | 전용 비율 | 선 | 뜻 |
|---|---|---|---|
| 조합 | 90% 이상 | 굵은 선 `==>` | B는 사실상 A의 일부 |
| 대부분 전용 | 50~90% | 실선 `-->` | A의 것이 많지만 공용도 섞여 있음 |
| 참조 | 50% 미만 | 점선 `-.->` | 여럿이 함께 쓰는 공용 에셋 |

비율은 종류 전체의 경향입니다. 특정 에셋이 전용인지는 그 에셋을 쓰는 쪽을 직접 세어야 합니다.

## 에셋 하나를 이루는 파일

`base` 폴더 기준입니다.

| 구성 | 종류 (에셋 수) |
|---|---|
| `meta` + `payload` | Anim (46,544), Appearance (69,177, 이 중 `payload` 있음 69,116), Scene (4,044), Shader (3,638), Font (8), HoudiniParticlesSim (106, 이 중 105) |
| `meta`, 일부만 `payload` | MarkerSet (69,437, 이 중 18,509) |
| `meta` + `child` | Movie (36, 이 중 `child` 있음 35) |
| `payload` + `paylow` | Texture (149,335, 이 중 `paylow` 있음 126,093). 정의는 `base/Texture-*.dat`에 모여 있음 |
| `payload`, 일부는 `child` | wWiseSoundBank (24,849, 이 중 590) |
| `meta`만 | 나머지 전부 (Actor, Material, AnimSet, EffectGroup, Particle 등) |
| 낱개 파일 없음 | StringList(`base/StringList-Text-*.dat`), TileSet, Population, TreasureClass, AIBehavior, AIState, Script 등. 이름과 의존 목록에만 나옴 |

## 월드와 씬

```mermaid
flowchart LR
    World ==> Scene
    World -.-> TileSet
    World ==> LevelArea
    World -.-> Weather
    TileSet --> Scene
    Scene ==> MarkerSet
    Scene ==> Appearance
    Scene ==> Texture
    Scene -.-> LevelArea
    MarkerSet -.-> Appearance
    MarkerSet -.-> Material
    MarkerSet -.-> Actor
    MarkerSet -.-> EffectGroup
    MarkerSet -.-> Light
    MarkerSet -.-> Biome
    Biome -.-> Actor
```

- 씬의 `MarkerSet`(전용 98%, 평균 9.7개), 외형, 미니맵 텍스처는 그 씬만의 것입니다.
- 반대로 `MarkerSet`이 배치하는 외형, 재질, 액터는 대부분 여러 씬이 함께 쓰는 부품입니다.

## 모델과 애니메이션

```mermaid
flowchart LR
    Actor --> Appearance
    Actor --> AnimSet
    Actor -.-> AnimTree
    Actor -.-> Physics
    Actor --> EffectGroup
    Actor -.-> NPCComponentSet
    Actor ==> MarkerSet
    NPCComponentSet --> Appearance
    AnimSet --> Anim
    Anim --> EffectGroup
    Appearance -.-> Material
    Appearance --> Cloth
    Material --> Texture
    Material -.-> ShaderMap
    Material -.-> MaterialValue
    Material -.-> MaterialValueSet
    Material -.-> Surface
    ShaderMap --> Shader
    MaterialValueSet -.-> MaterialValue
```

- 재질 값(`MaterialValue`), 셰이더 묶음(`ShaderMap`), 표면(`Surface`)은 거의 모두 공용입니다. 모델을 옮길 때 따로 챙겨야 합니다.
- `Anim`이 기준으로 삼는 `Appearance`는 `Anim`의 `meta` 안에만 있고 의존 목록에는 없습니다.

## 효과

```mermaid
flowchart LR
    EffectGroup --> Particle
    EffectGroup --> Light
    EffectGroup --> Trail
    EffectGroup --> Rope
    EffectGroup --> Actor
    EffectGroup --> Sound
    EffectGroup --> Weather
    Particle --> Material
    Particle --> Actor
    Particle -.-> VectorField
    Particle -.-> Physics
    Trail --> Material
    Rope --> Material
    Rope --> Particle
```

## 소리와 대화

```mermaid
flowchart LR
    Actor -.-> SoundTable
    Actor -.-> Sound
    EffectGroup --> Sound
    AudioContext --> AmbientSound
    AudioContext --> Music
    AudioContext -.-> Reverb
    AmbientSound --> Sound
    Music -.-> Sound
    SoundTable --> Sound
    Sound -.-> wWiseSoundBank
    Conversation ==> wWiseSoundBank
    Conversation -.-> Speaker
    Conversation ==> StringList
    wWiseSoundBank -.-> Speaker
```

## 게임플레이

```mermaid
flowchart LR
    Quest ==> StringList
    Quest -.-> Conversation
    Quest --> Actor
    Quest --> Condition
    Quest --> TreasureClass
    Encounter --> Actor
    Population -.-> Encounter
    Population --> MarkerSet
    Population --> Actor
    Actor --> AIBehavior
    Actor ==> StringList
    Actor -.-> TreasureClass
    Actor -.-> Power
    AIBehavior --> AIState
    AIState --> Power
    Power --> EffectGroup
    Power --> Actor
    Power ==> StringList
    Item --> Actor
    Item ==> StringList
    Item -.-> Appearance
    Item -.-> Texture
    Item -.-> Affix
    Affix --> Power
    Affix ==> StringList
    TreasureClass -.-> Item
    StoreProduct ==> Item
    StoreProduct ==> StringList
    StoreProduct --> Texture
```

- `StringList`(이름, 설명 글)는 거의 항상 에셋 하나에 하나씩 딸려 있습니다.

## 종류별 전체 표

숫자는 전용 비율(소수점 버림)이고, 연결이 많은 순서입니다. 연결이 200개 이상이거나, 의존 목록에 있는 그 종류 에셋의 절반 이상이 쓰는 관계(20개 이상)만 적었습니다.

| 종류 | 조합 | 대부분 전용 | 참조 |
|---|---|---|---|
| `AIBehavior` |  | AIState 85% |  |
| `AIState` |  | Power 54% | GameBalance 0% |
| `Achievement` | Texture 90%, StringList 100%, PlayerTitle 98% | Item 69%, TrackedReward 70% | StoreProduct 6%, GameBalance 0% |
| `Actor` | StringList 99%, MarkerSet 90%, Conversation 98% | EffectGroup 52%, Appearance 66%, AnimSet 59%, Stagger 53%, AIBehavior 56%, Particle 72%, ConversationList 88%, Condition 57%, Trail 88% | Sound 33%, SoundTable 16%, Physics 22%, Power 45%, CollisionSettings 7%, Observer 35%, MonsterFamily 17%, TreasureClass 47%, AnimTree 7%, Actor 45%, GameBalance 14%, Speaker 4%, Texture 10%, NPCComponentSet 27%, ItemType 0%, MonsterAffix 1%, Explosion 23%, Dye 3%, Script 44%, Item 10%, Light 45%, AmbientSound 25%, Encounter 49%, Population 24%, ActorService 35%, Anim 28% |
| `ActorService` | StringList 98% |  | Texture 0%, Condition 25% |
| `Affix` | StringList 99% | Power 87% | GameBalance 0%, Condition 0% |
| `AmbientSound` |  | Sound 67% |  |
| `Anim` |  | EffectGroup 67% |  |
| `AnimSet` |  | Anim 78% | GameBalance 0% |
| `AnimTree` |  |  | Power 12% |
| `Appearance` | EffectGroup 93% | Cloth 83% | Material 49%, MarkerSet 49%, Sound 0%, AmbientSound 0% |
| `AppearanceSet` |  |  | Appearance 10% |
| `Aspect` |  |  | Texture 4%, Affix 35% |
| `AudioContext` |  | AmbientSound 55%, Music 57% | Reverb 40%, Surface 0% |
| `Biome` |  |  | Actor 29%, Appearance 2%, MarkerSet 0% |
| `Challenge` | Achievement 94%, StringList 96% |  |  |
| `CollectiblePower` | StringList 100% | Power 85% | Texture 0%, GameBalance 0% |
| `Condition` |  |  | GameBalance 7% |
| `Conversation` | StringList 100%, wWiseSoundBank 100%, EffectGroup 100% |  | Speaker 0%, Sound 43%, VOProcess 33%, Conversation 27%, Power 9% |
| `ConversationList` |  | Condition 79% | Conversation 38% |
| `Crafter` | CrafterTab 100% |  | Recipe 25% |
| `CrafterTab` | StringList 96% | UI 72% | ItemType 1%, Texture 0% |
| `Crowd` | CrowdPlacements 90%, CrowdTemplates 94% |  |  |
| `CrowdTemplates` |  |  | Actor 15%, Power 18%, AnimSet 0% |
| `DungeonAffix` | StringList 100% | Power 80% | GameBalance 0% |
| `Dye` | StringList 100% |  |  |
| `EffectGroup` |  | Particle 80%, Sound 64%, EffectGroup 73%, Actor 67%, Light 74%, Weather 72%, Power 76%, Anim 86%, Trail 81%, MarkerSet 86%, Rope 84%, AmbientSound 51% | Conversation 0%, Observer 37%, Explosion 37%, Shake 45%, MaterialValue 0% |
| `Emblem` | StringList 100% | Texture 51% |  |
| `Emote` | StringList 100%, Power 94% |  | Anim 0%, Texture 0% |
| `Encounter` |  | Actor 51% | Condition 32% |
| `FootstepTable` | EffectGroup 91% |  | Surface 0% |
| `GameBalance` |  | Power 66%, Item 86% | MonsterAffix 13% |
| `Global` | SoundTable 98% | Affix 55%, Quest 78% | WorldState 10%, FogOfWar 0% |
| `HairColor` | StringList 100% |  |  |
| `HairStyle` | StringList 100% |  | Texture 0% |
| `Item` | StringList 99%, Recipe 99% | Actor 89%, TreasureClass 65%, Power 83%, Lore 87% | Appearance 0%, ItemType 12%, Texture 25%, Affix 18%, Item 3%, GameBalance 0%, Dye 0%, SetItemBonus 0% |
| `ItemType` | StringList 100% |  |  |
| `Jewelry` | StringList 100% |  | Texture 0% |
| `LevelArea` | StringList 99% | Population 79% | AudioContext 37%, Condition 31%, FogOfWar 6%, Weather 15%, ActorService 16% |
| `Light` |  |  | Texture 11% |
| `Lore` | Conversation 90% |  |  |
| `Makeup` | Texture 95%, StringList 100% |  |  |
| `MarkerSet` |  | Condition 86%, Script 55%, Quest 84%, ConversationList 86% | Material 1%, Appearance 12%, Actor 37%, MarkerSet 34%, Biome 6%, EffectGroup 15%, GameBalance 14%, Light 16%, Texture 15%, AmbientSound 20%, Sound 15%, MaterialValue 1%, AnimSet 24%, FogVolume 7%, Power 18%, Weather 32%, Encounter 41%, Particle 35%, Wall 29%, TreasureClass 27%, Dye 0%, LevelArea 16%, StringList 0%, Surface 0%, AudioContext 38% |
| `MarkingColor` | StringList 100% |  |  |
| `MarkingShape` | StringList 100% | Texture 69%, MarkingColor 60% |  |
| `Material` |  | Texture 55%, Biome 56% | MaterialValue 0%, ShaderMap 18%, Surface 0%, MaterialValueSet 8%, Material 6% |
| `MaterialValueSet` |  |  | MaterialValue 0% |
| `MercenaryClass` |  |  | Power 7% |
| `MonsterAffix` | StringList 100% | Power 81% | Texture 0% |
| `MonsterFamily` |  | AIAwareness 58% | Power 37%, GameBalance 0% |
| `Movie` | StringList 100%, wWiseSoundBank 100% |  |  |
| `Music` |  |  | Sound 0% |
| `NPCComponentSet` |  | Appearance 83% | Dye 8% |
| `ParagonBoard` | StringList 100% | ParagonNode 77% |  |
| `ParagonGlyph` | ParagonGlyphAffix 91%, StringList 100% |  | Texture 0%, Recipe 0% |
| `ParagonGlyphAffix` |  | Power 86% | GameBalance 0%, ParagonThreshold 0% |
| `ParagonNode` | StringList 100% |  | GameBalance 0%, Texture 0%, ParagonThreshold 4% |
| `Particle` |  | Material 77%, Actor 69% | Physics 44%, VectorField 34% |
| `PlayerClass` | EffectGroup 100%, ParagonBoard 100%, Actor 91% | Power 66% | HairStyle 0%, Jewelry 0%, EyeColor 0%, HairColor 0%, Makeup 0%, FacialHair 0%, MarkingColor 0%, MarkingShape 0%, Face 0% |
| `PlayerTitle` | StringList 100% |  |  |
| `Population` |  | MarkerSet 66%, Actor 60%, Condition 73% | Population 21%, GameBalance 0%, Encounter 27% |
| `Power` | StringList 99% | EffectGroup 53%, Actor 52%, Conversation 63%, VisualRemap 57% | GameBalance 0%, Power 28%, Texture 2%, Sound 41%, ItemRequirement 5%, CollisionSettings 18% |
| `Quest` | StringList 99% | Actor 52%, TreasureClass 80%, Condition 68%, Music 62% | Conversation 39%, GameBalance 0%, Power 38%, EffectGroup 31%, AnimSet 21%, Item 20%, Sound 44%, Quest 20% |
| `QuestChain` | StringList 100% | Quest 82% | Subzone 0%, QuestChain 0% |
| `Recipe` | Affix 94%, StringList 99%, TreasureClass 96% |  | GameBalance 0%, Condition 14%, Recipe 0%, Item 34% |
| `Reputation` | StringList 100% | Item 56%, TreasureClass 78% | Actor 0%, Texture 0% |
| `Rope` |  | Material 86%, Particle 75% |  |
| `Scene` | MarkerSet 98%, Texture 100%, Appearance 100% |  | LevelArea 0%, AudioContext 2% |
| `Schedule` |  |  | WorldState 8% |
| `Script` |  |  | Power 46%, Actor 46%, EffectGroup 19% |
| `Season` | StoreProduct 100%, Challenge 100% | StringList 86% | GameBalance 0%, Texture 25%, Condition 44% |
| `SetItemBonus` | Affix 100%, StringList 100% |  |  |
| `Shader` |  |  | MaterialValue 3%, Shader 3%, Texture 11% |
| `ShaderMap` |  | Shader 81% |  |
| `SkillKit` |  |  | Power 0%, GameBalance 0% |
| `Sound` | Sound 97% |  | wWiseSoundBank 44% |
| `SoundTable` |  | Sound 77% | SoundTable 0% |
| `SpawnPool` |  |  | GameBalance 0%, Population 26% |
| `Speaker` |  |  | LoudnessPreset 0%, GameBalance 0% |
| `StoreProduct` | StringList 99%, Item 99%, MarkingShape 95% | StoreProduct 76%, Texture 79% | UI 0% |
| `Storyboard` |  | Sound 64% |  |
| `StringList` |  |  | Texture 3% |
| `Subzone` | MarkerSet 98% |  | LevelArea 1%, Quest 14% |
| `Surface` |  | EffectGroup 73% |  |
| `Territory` | StringList 99% |  |  |
| `TileSet` |  | Scene 64% | TileSet 4% |
| `TiledStyle` |  |  | Texture 24% |
| `TownPortalCosmetic` | StringList 100% | EffectGroup 83% | Texture 3% |
| `TrackedReward` | Aspect 100% |  |  |
| `Trail` |  | Material 86% |  |
| `TreasureClass` |  | Condition 55% | Item 40%, TreasureClass 49%, GameBalance 0%, Affix 0%, DungeonAffix 14% |
| `Tutorial` | StringList 100% |  |  |
| `UI` |  | Storyboard 64%, Sound 54%, Material 81% | TiledStyle 31%, Texture 23%, UI 32%, StringList 30%, Font 0%, EffectGroup 44% |
| `UIDesignerNotification` |  | Condition 62% |  |
| `VOProcess` | Sound 100% |  |  |
| `Vendor` | TreasureClass 95% |  | Conversation 35%, WorldState 0%, World 25% |
| `VisualRemap` |  | Texture 61% |  |
| `Wall` |  |  | MarkerSet 0% |
| `Weather` |  |  | Texture 14%, Particle 38%, Material 17%, Actor 34%, Weather 2%, Sound 17% |
| `World` | LevelArea 90%, Scene 99%, StringList 100% | Subzone 88%, Quest 87% | GameBalance 0%, TileSet 46%, Population 49%, Weather 27%, Material 0%, SpawnPool 37%, Territory 0% |
| `wWiseSoundBank` |  |  | Speaker 0% |

## 주의할 점

- 서로를 쓰는 관계도 있습니다. 예: `Conversation`과 `EffectGroup`. 끝까지 따라갈 때는 이미 지나온 에셋을 건너뛰어야 합니다.
- 의존 목록에 빠진 연결이 드물게 있습니다. 그래서 전용으로 센 에셋이 실제로는 공용일 수 있습니다.
- 전용 비율은 종류를 가리지 않고 셉니다. 예를 들어 `Appearance`가 쓰는 재질을 `MarkerSet`도 직접 가리키면 전용이 아닌 것으로 셉니다.
