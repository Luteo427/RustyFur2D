# Записи 1310001–1311000

[По модулям](README.md) · [Предыдущий том](symbols-1310.md) · [Следующий том](symbols-1312.md)

<a id="sym-1310001"></a>

## USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 38 · prototype

```
void USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352717)

<a id="sym-1310002"></a>

## USoundNodeQualityLevel::LoadChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 39 · prototype

```
void USoundNodeQualityLevel::LoadChildWavePlayers(bool bAddToRoot,bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352719)

<a id="sym-1310003"></a>

## USoundNodeQualityLevel::GetInputPinName

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 42 · prototype

```
FText USoundNodeQualityLevel::GetInputPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352711)

<a id="sym-1310004"></a>

## USoundNodeQualityLevel::ReconcileNode

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 51 · prototype

```
void USoundNodeQualityLevel::ReconcileNode(bool bReconstructNode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352710)

<a id="sym-1310005"></a>

## USoundNodeQualityLevel::ForCurrentQualityLevel

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 58 · prototype

```
void USoundNodeQualityLevel::ForCurrentQualityLevel(TFunction<void (USoundNode *)> && Lambda)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352725)

<a id="sym-1310006"></a>

## USoundNodeRandom::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 77 · prototype

```
void USoundNodeRandom::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352729)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1310007"></a>

## USoundNodeRandom::PostEditImport

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 78 · prototype

```
void USoundNodeRandom::PostEditImport()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352730)

<a id="sym-1310008"></a>

## USoundNodeRandom::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 82 · prototype

```
void USoundNodeRandom::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352733)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1310009"></a>

## USoundNodeRandom::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 83 · prototype

```
int32 USoundNodeRandom::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352734)

<a id="sym-1310010"></a>

## USoundNodeRandom::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 84 · function

```
int32 USoundNodeRandom::GetMaxChildNodes() const
```

AST · строки 84–87

```
86 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1310011"></a>

## USoundNodeRandom::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 88 · prototype

```
void USoundNodeRandom::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352736)

<a id="sym-1310012"></a>

## USoundNodeRandom::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 89 · prototype

```
void USoundNodeRandom::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352737)

<a id="sym-1310013"></a>

## USoundNodeRandom::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 92 · prototype

```
void USoundNodeRandom::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352738)

Комментарий исходника

```
Ensure Random weights and usage array matches new amount of children
```

<a id="sym-1310014"></a>

## USoundNodeRandom::OnBeginPIE

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 93 · prototype

```
void USoundNodeRandom::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352739)

<a id="sym-1310015"></a>

## USoundNodeRandom::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 95 · prototype

```
void USoundNodeRandom::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310016"></a>

## USoundNodeRandom::FixWeightsArray

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 99 · prototype

```
void USoundNodeRandom::FixWeightsArray(void)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1310017"></a>

## USoundNodeRandom::FixHasBeenUsedArray

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 102 · prototype

```
void USoundNodeRandom::FixHasBeenUsedArray(void)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1310018"></a>

## USoundNodeRandom::UpdatePIEHiddenNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 105 · prototype

```
void USoundNodeRandom::UpdatePIEHiddenNodes()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352740)

<a id="sym-1310019"></a>

## USoundNodeRandom::ChooseNodeIndex

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 108 · prototype

```
int32 USoundNodeRandom::ChooseNodeIndex(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352731)

<a id="sym-1310020"></a>

## USoundNodeRandom::DetermineAmountOfBranchesToPreselect

Source/Runtime/Engine/Classes/Sound/SoundNodeRandom.h, строка 118 · prototype

```
int32 USoundNodeRandom::DetermineAmountOfBranchesToPreselect()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352732)

Комментарий исходника

```
Determines the amount of branches to use on this random node, so that we can cull the rest.
Based on the au.MaxRandomBranches CVar, the MaxNumRandomBranches project setting
available for some platforms, and this node's PreselectAtLevelLoad FProperty.
@return 0 if we do not want cull any branches.
```

<a id="sym-1310021"></a>

## USoundNodeSoundClass::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeSoundClass.h, строка 29 · prototype

```
void USoundNodeSoundClass::ParseNodes(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352742)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1310022"></a>

## USoundNodeSoundClass::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundNodeSoundClass.h, строка 32 · prototype

```
void USoundNodeSoundClass::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352743)

<a id="sym-1310023"></a>

## USoundNodeSoundClass::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundNodeSoundClass.h, строка 33 · prototype

```
void USoundNodeSoundClass::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352744)

<a id="sym-1310024"></a>

## USoundNodeSwitch::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 29 · prototype

```
void USoundNodeSwitch::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352746)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1310025"></a>

## USoundNodeSwitch::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 30 · function

```
int32 USoundNodeSwitch::GetMaxChildNodes(void) const
```

AST · строки 30–33

```
32 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1310026"></a>

## USoundNodeSwitch::GetMinChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 34 · function

```
int32 USoundNodeSwitch::GetMinChildNodes() const
```

AST · строки 34–37

```
36 Возвращает 1
```

<a id="sym-1310027"></a>

## USoundNodeSwitch::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 38 · prototype

```
void USoundNodeSwitch::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310028"></a>

## USoundNodeSwitch::RenamePins

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 41 · prototype

```
void USoundNodeSwitch::RenamePins()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352748)

<a id="sym-1310029"></a>

## USoundNodeSwitch::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 43 · function

```
void USoundNodeSwitch::InsertChildNode(int32 Index)
```

AST · строки 43–48

```
45 Вызывает Super::InsertChildNode(Index)
47 Вызывает RenamePins()
```

<a id="sym-1310030"></a>

## USoundNodeSwitch::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 50 · function

```
void USoundNodeSwitch::RemoveChildNode(int32 Index)
```

AST · строки 50–55

```
52 Вызывает Super::RemoveChildNode(Index)
54 Вызывает RenamePins()
```

<a id="sym-1310031"></a>

## USoundNodeSwitch::GetInputPinName

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 57 · prototype

```
FText USoundNodeSwitch::GetInputPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352749)

<a id="sym-1310032"></a>

## USoundNodeSwitch::GetTitle

Source/Runtime/Engine/Classes/Sound/SoundNodeSwitch.h, строка 58 · prototype

```
FText USoundNodeSwitch::GetTitle() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352750)

<a id="sym-1310033"></a>

## USoundNodeWaveParam::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeWaveParam.h, строка 30 · prototype

```
float USoundNodeWaveParam::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352752)

Комментарий исходника

```
~ Begin USoundNode Interface
```

<a id="sym-1310034"></a>

## USoundNodeWaveParam::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeWaveParam.h, строка 31 · prototype

```
void USoundNodeWaveParam::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352753)

<a id="sym-1310035"></a>

## USoundNodeWavePlayer::OnSoundWaveLoaded

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 34 · prototype

```
void USoundNodeWavePlayer::OnSoundWaveLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result,bool bAddToRoot)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352758)

<a id="sym-1310036"></a>

## USoundNodeWavePlayer::GetSoundWave

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 52 · function

```
USoundWave * USoundNodeWavePlayer::GetSoundWave() const
```

AST · строки 52–52

```
52 Возвращает SoundWave
```

<a id="sym-1310037"></a>

## USoundNodeWavePlayer::SetSoundWave

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 53 · prototype

```
void USoundNodeWavePlayer::SetSoundWave(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352759)

<a id="sym-1310038"></a>

## USoundNodeWavePlayer::Serialize

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 56 · prototype

```
void USoundNodeWavePlayer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352754)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1310039"></a>

## USoundNodeWavePlayer::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 58 · prototype

```
void USoundNodeWavePlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352760)

<a id="sym-1310040"></a>

## USoundNodeWavePlayer::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 63 · prototype

```
int32 USoundNodeWavePlayer::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352766)

Комментарий исходника

```
~ Begin USoundNode Interface
```

<a id="sym-1310041"></a>

## USoundNodeWavePlayer::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 64 · prototype

```
float USoundNodeWavePlayer::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352763)

<a id="sym-1310042"></a>

## USoundNodeWavePlayer::IsPlayWhenSilent

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 65 · prototype

```
bool USoundNodeWavePlayer::IsPlayWhenSilent() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352764)

<a id="sym-1310043"></a>

## USoundNodeWavePlayer::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 66 · function

```
int32 USoundNodeWavePlayer::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 66–66

```
66 Возвращает 1
```

<a id="sym-1310044"></a>

## USoundNodeWavePlayer::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 67 · prototype

```
void USoundNodeWavePlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352761)

<a id="sym-1310045"></a>

## USoundNodeWavePlayer::GetTitle

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 69 · prototype

```
FText USoundNodeWavePlayer::GetTitle() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352765)

<a id="sym-1310046"></a>

## USoundNodeWavePlayer::LoadAsset

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 74 · prototype

```
void USoundNodeWavePlayer::LoadAsset(bool bAddToRoot=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352756)

Комментарий исходника

```
~ Begin USoundNodeAssetReferencer Interface
```

<a id="sym-1310047"></a>

## USoundNodeWavePlayer::ClearAssetReferences

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 75 · prototype

```
void USoundNodeWavePlayer::ClearAssetReferences()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352757)

<a id="sym-1310048"></a>

## USoundNodeWavePlayer::ContainsProceduralSoundReference

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 76 · prototype

```
bool USoundNodeWavePlayer::ContainsProceduralSoundReference() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352755)

<a id="sym-1310049"></a>

## USoundNodeWavePlayer::IsCurrentlyAsyncLoadingAsset

Source/Runtime/Engine/Classes/Sound/SoundNodeWavePlayer.h, строка 80 · function

```
bool USoundNodeWavePlayer::IsCurrentlyAsyncLoadingAsset() const
```

AST · строки 80–80

```
80 Возвращает bAsyncLoading
```

<a id="sym-1310050"></a>

## USoundSourceBus::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 49 · prototype

```
void USoundSourceBus::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352769)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310051"></a>

## USoundSourceBus::CanVisualizeAsset

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 51 · function

```
bool USoundSourceBus::CanVisualizeAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1310052"></a>

## USoundSourceBus::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 56 · prototype

```
void USoundSourceBus::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352771)

<a id="sym-1310053"></a>

## USoundSourceBus::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 59 · function

```
void USoundSourceBus::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1310054"></a>

## USoundSourceBus::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 60 · function

```
bool USoundSourceBus::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1310055"></a>

## USoundSourceBus::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 61 · function

```
void USoundSourceBus::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1310056"></a>

## USoundSourceBus::CachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 68 · function

```
void USoundSourceBus::CachePlatformData(bool bAsyncCache=false)
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1310057"></a>

## USoundSourceBus::BeginCachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 69 · function

```
void USoundSourceBus::BeginCachePlatformData()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1310058"></a>

## USoundSourceBus::FinishCachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 70 · function

```
void USoundSourceBus::FinishCachePlatformData()
```

Границы Ctags · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1310059"></a>

## USoundSourceBus::Serialize

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 72 · prototype

```
void USoundSourceBus::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352772)

<a id="sym-1310060"></a>

## USoundSourceBus::SerializeCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 73 · function

```
void USoundSourceBus::SerializeCookedPlatformData(FArchive & Ar)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1310061"></a>

## USoundSourceBus::IsSeekable

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 74 · function

```
bool USoundSourceBus::IsSeekable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1310062"></a>

## USoundSourceBus::IsPlayable

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 78 · prototype

```
bool USoundSourceBus::IsPlayable() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352773)

Комментарий исходника

```
~ Begin USoundBase Interface.
```

<a id="sym-1310063"></a>

## USoundSourceBus::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 79 · prototype

```
float USoundSourceBus::GetDuration() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352774)

<a id="sym-1310064"></a>

## USoundSourceBus::Init

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 83 · prototype

```
void USoundSourceBus::Init()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352770)

<a id="sym-1310065"></a>

## USoundSourceBus::SerializeCuePoints

Source/Runtime/Engine/Classes/Sound/SoundSourceBus.h, строка 86 · function

```
void USoundSourceBus::SerializeCuePoints(FArchive & Ar,const bool bIsLoadingFromCookedArchive)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1310066"></a>

## FSoundSourceBusSendInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 29 · prototype

```
FSoundSourceBusSendInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310067"></a>

## FSoundSourceBusSendInfo::FSoundSourceBusSendInfo

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 96 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSoundSourceBusSendInfo::FSoundSourceBusSendInfo()
```

AST · строки 96–110

```
97 Инициализирует — : SourceBusSendLevelControlMethod(ESourceBusSendLevelControlMethod::Manual) , SoundSourceBus(nullptr) , AudioBus(nullptr) , SendLevel(1.0f) , MinSendLevel(0.0f) , MaxSendLevel(1.0f) , MinSendDistance(100.0f) , MaxSendDistance(1000.0f) , bEnableLPFCutoff(0) , LPFCutoff(20000.0f) , bEnableHPFCutoff(0) , HPFCutoff(20.0f)
109 Пустое тело функции.
```

<a id="sym-1310068"></a>

## FSoundSourceBusSendInfo::FSoundSourceBusSendInfo

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 115 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSoundSourceBusSendInfo::FSoundSourceBusSendInfo(const FSoundSourceBusSendInfo &)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310069"></a>

## FSoundSourceBusSendInfo::FSoundSourceBusSendInfo

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 116 · prototype

```
FSoundSourceBusSendInfo::FSoundSourceBusSendInfo(FSoundSourceBusSendInfo &&)
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310070"></a>

## FSoundSourceBusSendInfo::operator =

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 117 · prototype

```
FSoundSourceBusSendInfo & FSoundSourceBusSendInfo::operator =(const FSoundSourceBusSendInfo &)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1310071"></a>

## FSoundSourceBusSendInfo::operator =

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 118 · prototype

```
FSoundSourceBusSendInfo & FSoundSourceBusSendInfo::operator =(FSoundSourceBusSendInfo &&)
```

Явное объявление · строки 118–118

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1310072"></a>

## FSoundSourceBusSendInfo::~FSoundSourceBusSendInfo

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 119 · prototype

```
FSoundSourceBusSendInfo::~FSoundSourceBusSendInfo()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310073"></a>

## FSoundSourceBusSendInfo::PostSerialize

Source/Runtime/Engine/Classes/Sound/SoundSourceBusSend.h, строка 123 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSoundSourceBusSendInfo::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352767)

<a id="sym-1310074"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSubmixRecordedFileDone,const USoundWave *,ResultingSoundWave)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubmixRecordedFileDone,const USoundWave *,ResultingSoundWave). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1310075"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 39 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSubmixEnvelope,const TArray<float> &,Envelope)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubmixEnvelope,const TArray<float> &,Envelope). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1310076"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 41 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSubmixSpectralAnalysis,const TArray<float> &,Magnitudes)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubmixSpectralAnalysis,const TArray<float> &,Magnitudes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1310077"></a>

## ISoundSubmixAudioEditor::~ISoundSubmixAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 156 · prototype

```
ISoundSubmixAudioEditor::~ISoundSubmixAudioEditor()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310078"></a>

## ISoundSubmixAudioEditor::RefreshGraphLinks

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 159 · prototype

```
void ISoundSubmixAudioEditor::RefreshGraphLinks(UEdGraph * SoundClassGraph)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310079"></a>

## FDynamicChildSubmix::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 166 · prototype

```
FDynamicChildSubmix::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310080"></a>

## USoundSubmixBase::DynamicConnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 204 · function

```
bool USoundSubmixBase::DynamicConnect(const UObject * WorldContextObject,USoundSubmixBase * InParent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–209

```
208 Возвращает false
```

<a id="sym-1310081"></a>

## USoundSubmixBase::DynamicDisconnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 215 · function

```
bool USoundSubmixBase::DynamicDisconnect(const UObject * WorldContextObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-1310082"></a>

## USoundSubmixBase::FindDynamicAncestor

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 224 · function

```
USoundSubmixBase * USoundSubmixBase::FindDynamicAncestor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–227

```
226 Возвращает nullptr
```

<a id="sym-1310083"></a>

## USoundSubmixBase::IsDynamic

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 232 · function

```
bool USoundSubmixBase::IsDynamic(const bool bIncludeAncestors) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 232–235

```
234 Возвращает false
```

<a id="sym-1310084"></a>

## USoundSubmixBase::IncrementLoadRefCount

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 237 · prototype

```
void USoundSubmixBase::IncrementLoadRefCount()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352815)

<a id="sym-1310085"></a>

## USoundSubmixBase::DecrementLoadRefCount

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 238 · prototype

```
void USoundSubmixBase::DecrementLoadRefCount()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352816)

<a id="sym-1310086"></a>

## USoundSubmixBase::GetDesc

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 242 · prototype

```
FString USoundSubmixBase::GetDesc()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352817)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310087"></a>

## USoundSubmixBase::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 243 · prototype

```
void USoundSubmixBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352818)

<a id="sym-1310088"></a>

## USoundSubmixBase::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 244 · prototype

```
void USoundSubmixBase::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352819)

<a id="sym-1310089"></a>

## USoundSubmixBase::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 260 · prototype

```
void USoundSubmixBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352836)

Комментарий исходника

```
Add Referenced objects

@param	InThis SoundSubmix we are adding references from.
@param	Collector Reference Collector
```

<a id="sym-1310090"></a>

## USoundSubmixBase::PostDuplicate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 264 · prototype

```
void USoundSubmixBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352830)

<a id="sym-1310091"></a>

## USoundSubmixBase::PreEditChange

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 265 · prototype

```
void USoundSubmixBase::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352831)

<a id="sym-1310092"></a>

## USoundSubmixBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 266 · prototype

```
void USoundSubmixBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352832)

<a id="sym-1310093"></a>

## USoundSubmixWithParentBase::GetParent

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 292 · prototype

```
TObjectPtr<USoundSubmixBase> USoundSubmixWithParentBase::GetParent(Audio::FDeviceId InDeviceId) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352820)

<a id="sym-1310094"></a>

## USoundSubmixWithParentBase::SetParentSubmix

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 303 · prototype

```
void USoundSubmixWithParentBase::SetParentSubmix(USoundSubmixBase * InParentSubmix,bool bModifyAssets=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352833)

Комментарий исходника

```
Set the parent submix of this SoundSubmix, removing it as a child from its previous owner

@param	InParentSubmix	The New Parent Submix of this submix
@param	bModifyAssets	Whether or not to mark the UObjects as modified.
```

<a id="sym-1310095"></a>

## USoundSubmixWithParentBase::DynamicConnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 305 · prototype

```
bool USoundSubmixWithParentBase::DynamicConnect(const UObject * WorldContextObject,USoundSubmixBase * Parent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352821)

<a id="sym-1310096"></a>

## USoundSubmixWithParentBase::DynamicConnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 306 · prototype

```
bool USoundSubmixWithParentBase::DynamicConnect(FAudioDeviceHandle Handle,USoundSubmixBase * Parent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352822)

<a id="sym-1310097"></a>

## USoundSubmixWithParentBase::DynamicDisconnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 307 · prototype

```
bool USoundSubmixWithParentBase::DynamicDisconnect(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352824)

<a id="sym-1310098"></a>

## USoundSubmixWithParentBase::DynamicDisconnect

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 308 · prototype

```
bool USoundSubmixWithParentBase::DynamicDisconnect(FAudioDeviceHandle Handle)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352825)

<a id="sym-1310099"></a>

## USoundSubmixWithParentBase::IsDynamic

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 309 · prototype

```
bool USoundSubmixWithParentBase::IsDynamic(const bool bIncludeAncestors) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352827)

<a id="sym-1310100"></a>

## USoundSubmixWithParentBase::FindDynamicAncestor

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 310 · prototype

```
USoundSubmixBase * USoundSubmixWithParentBase::FindDynamicAncestor()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352828)

<a id="sym-1310101"></a>

## USoundSubmixWithParentBase::FindDynamicAncestor

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 319 · prototype

```
const USoundSubmixBase * USoundSubmixWithParentBase::FindDynamicAncestor() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352829)

Комментарий исходника

```
Const version.
```

<a id="sym-1310102"></a>

## USoundSubmixWithParentBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 322 · prototype

```
void USoundSubmixWithParentBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352834)

<a id="sym-1310103"></a>

## USoundSubmixWithParentBase::PostDuplicate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 323 · prototype

```
void USoundSubmixWithParentBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352835)

<a id="sym-1310104"></a>

## USoundSubmix::StartRecordingOutput

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 390 · prototype

```
void USoundSubmix::StartRecordingOutput(const UObject * WorldContextObject,float ExpectedDuration)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352783)

Комментарий исходника

```
Start recording the audio from this submix.
```

<a id="sym-1310105"></a>

## USoundSubmix::StartRecordingOutput

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 392 · prototype

```
void USoundSubmix::StartRecordingOutput(FAudioDevice * InDevice,float ExpectedDuration)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352784)

<a id="sym-1310106"></a>

## USoundSubmix::StopRecordingOutput

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 396 · prototype

```
void USoundSubmix::StopRecordingOutput(const UObject * WorldContextObject,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundWave * ExistingSoundWaveToOverwrite=nullptr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352785)

Комментарий исходника

```
Finish recording the audio from this submix and export it as a wav file or a USoundWave.
```

<a id="sym-1310107"></a>

## USoundSubmix::StopRecordingOutput

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 398 · prototype

```
void USoundSubmix::StopRecordingOutput(FAudioDevice * InDevice,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundWave * ExistingSoundWaveToOverwrite=nullptr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352786)

<a id="sym-1310108"></a>

## USoundSubmix::StartEnvelopeFollowing

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 402 · prototype

```
void USoundSubmix::StartEnvelopeFollowing(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352790)

Комментарий исходника

```
Start envelope following the submix output. Register with OnSubmixEnvelope to receive envelope follower data in BP.
```

<a id="sym-1310109"></a>

## USoundSubmix::StartEnvelopeFollowing

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 404 · prototype

```
void USoundSubmix::StartEnvelopeFollowing(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352791)

<a id="sym-1310110"></a>

## USoundSubmix::StopEnvelopeFollowing

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 408 · prototype

```
void USoundSubmix::StopEnvelopeFollowing(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352792)

Комментарий исходника

```
Start envelope following the submix output. Register with OnSubmixEnvelope to receive envelope follower data in BP.
```

<a id="sym-1310111"></a>

## USoundSubmix::StopEnvelopeFollowing

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 410 · prototype

```
void USoundSubmix::StopEnvelopeFollowing(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352793)

<a id="sym-1310112"></a>

## USoundSubmix::AddEnvelopeFollowerDelegate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 417 · prototype

```
void USoundSubmix::AddEnvelopeFollowerDelegate(const UObject * WorldContextObject,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352794)

Комментарий исходника

```
Adds an envelope follower delegate to the submix when envelope following is enabled on this submix.
@param	OnSubmixEnvelopeBP	Event to fire when new envelope data is available.
```

<a id="sym-1310113"></a>

## USoundSubmix::RemoveEnvelopeFollowerDelegate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 424 · prototype

```
void USoundSubmix::RemoveEnvelopeFollowerDelegate(const UObject * WorldContextObject,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352795)

Комментарий исходника

```
Remove an envelope follower delegate.
@param	OnSubmixEnvelopeBP	The event delegate to remove.
```

<a id="sym-1310114"></a>

## USoundSubmix::AddSpectralAnalysisDelegate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 440 · prototype

```
void USoundSubmix::AddSpectralAnalysisDelegate(const UObject * WorldContextObject,const TArray<FSoundSubmixSpectralAnalysisBandSettings> & InBandSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP,float UpdateRate=10.f,float DecibelNoiseFloor=-40.f,bool bDoNormalize=true,bool bDoAutoRange=false,float AutoRangeAttackTime=0.1f,float AutoRangeReleaseTime=60.f)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352796)

Комментарий исходника

```
Adds a spectral analysis delegate to receive notifications when this submix has spectrum analysis enabled.
@param	InBandsettings					The frequency bands to analyze and their envelope-following settings.
 @param  OnSubmixSpectralAnalysisBP		Event to fire when new spectral data is available.
@param	UpdateRate						How often to retrieve the data from the spectral analyzer and broadcast the event. Max is 30 times per second.
@param  InterpMethod                    Method to used for band peak calculation.
@param  SpectrumType                    Metric to use when returning spectrum values.
@param  DecibelNoiseFloor               Decibel Noise Floor to consider as silence when using a Decibel Spectrum Type.
@param  bDoNormalize                    If true, output band values will be normalized between zero and one.
@param  bDoAutoRange                    If true, output band values will have their ranges automatically adjusted to the minimum and maximum values in the audio. Output band values will be normalized between zero and one.
@param  AutoRangeAttackTime             The time (in seconds) it takes for the range to expand to 90% of a larger range.
@param  AutoRangeReleaseTime            The time (in seconds) it takes for the range to shrink to 90% of a smaller range.
```

<a id="sym-1310115"></a>

## USoundSubmix::RemoveSpectralAnalysisDelegate

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 447 · prototype

```
void USoundSubmix::RemoveSpectralAnalysisDelegate(const UObject * WorldContextObject,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352797)

Комментарий исходника

```
Remove a spectral analysis delegate.
 @param  OnSubmixSpectralAnalysisBP		The event delegate to remove.
```

<a id="sym-1310116"></a>

## USoundSubmix::StartSpectralAnalysis

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 451 · prototype

```
void USoundSubmix::StartSpectralAnalysis(const UObject * WorldContextObject,EFFTSize FFTSize=EFFTSize::DefaultSize,EFFTPeakInterpolationMethod InterpolationMethod=EFFTPeakInterpolationMethod::Linear,EFFTWindowType WindowType=EFFTWindowType::Hann,float HopSize=0,EAudioSpectrumType SpectrumType=EAudioSpectrumType::MagnitudeSpectrum)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352798)

Комментарий исходника

```
Start spectrum analysis of the audio output.
```

<a id="sym-1310117"></a>

## USoundSubmix::StartSpectralAnalysis

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 453 · prototype

```
void USoundSubmix::StartSpectralAnalysis(FAudioDevice * InDevice,EFFTSize FFTSize=EFFTSize::DefaultSize,EFFTPeakInterpolationMethod InterpolationMethod=EFFTPeakInterpolationMethod::Linear,EFFTWindowType WindowType=EFFTWindowType::Hann,float HopSize=0,EAudioSpectrumType SpectrumType=EAudioSpectrumType::MagnitudeSpectrum)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352799)

<a id="sym-1310118"></a>

## USoundSubmix::StopSpectralAnalysis

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 457 · prototype

```
void USoundSubmix::StopSpectralAnalysis(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352800)

Комментарий исходника

```
Stop spectrum analysis of the audio output.
```

<a id="sym-1310119"></a>

## USoundSubmix::StopSpectralAnalysis

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 459 · prototype

```
void USoundSubmix::StopSpectralAnalysis(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352801)

<a id="sym-1310120"></a>

## USoundSubmix::SetSubmixOutputVolume

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 463 · prototype

```
void USoundSubmix::SetSubmixOutputVolume(const UObject * WorldContextObject,float InOutputVolume)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352802)

Комментарий исходника

```
Sets the output volume of the submix in linear gain. This dynamic volume acts as a multiplier on the OutputVolume property of this submix.
```

<a id="sym-1310121"></a>

## USoundSubmix::SetSubmixWetLevel

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 467 · prototype

```
void USoundSubmix::SetSubmixWetLevel(const UObject * WorldContextObject,float InWetLevel)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352803)

Комментарий исходника

```
Sets the output volume of the submix in linear gain. This dynamic level acts as a multiplier on the WetLevel property of this submix.
```

<a id="sym-1310122"></a>

## USoundSubmix::SetSubmixDryLevel

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 471 · prototype

```
void USoundSubmix::SetSubmixDryLevel(const UObject * WorldContextObject,float InDryLevel)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352804)

Комментарий исходника

```
Sets the output volume of the submix in linear gain. This dynamic level acts as a multiplier on the DryLevel property of this submix.
```

<a id="sym-1310123"></a>

## USoundSubmix::GetSpectrumAnalyzerSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 473 · prototype

```
FSoundSpectrumAnalyzerSettings USoundSubmix::GetSpectrumAnalyzerSettings(EFFTSize FFTSize,EFFTPeakInterpolationMethod InterpolationMethod,EFFTWindowType WindowType,float HopSize,EAudioSpectrumType SpectrumType)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352853)

<a id="sym-1310124"></a>

## USoundSubmix::GetSpectrumAnalysisDelegateSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 475 · prototype

```
FSoundSpectrumAnalyzerDelegateSettings USoundSubmix::GetSpectrumAnalysisDelegateSettings(const TArray<FSoundSubmixSpectralAnalysisBandSettings> & InBandSettings,float UpdateRate,float DecibelNoiseFloor,bool bDoNormalize,bool bDoAutoRange,float AutoRangeAttackTime,float AutoRangeReleaseTime)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352854)

<a id="sym-1310125"></a>

## USoundSubmix::Serialize

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 478 · prototype

```
void USoundSubmix::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352778)

<a id="sym-1310126"></a>

## USoundSubmix::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 479 · prototype

```
void USoundSubmix::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352779)

<a id="sym-1310127"></a>

## USoundSubmix::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 482 · prototype

```
void USoundSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352805)

<a id="sym-1310128"></a>

## USoundSubmix::SetOutputVolumeModulation

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 487 · prototype

```
void USoundSubmix::SetOutputVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352809)

Комментарий исходника

```
Custom settors for Modulation Destinations
```

<a id="sym-1310129"></a>

## USoundSubmix::SetWetVolumeModulation

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 490 · prototype

```
void USoundSubmix::SetWetVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352810)

<a id="sym-1310130"></a>

## USoundSubmix::SetDryVolumeModulation

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 493 · prototype

```
void USoundSubmix::SetDryVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352811)

<a id="sym-1310131"></a>

## USoundSubmix::PushModulationChanges

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 496 · prototype

```
void USoundSubmix::PushModulationChanges()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352812)

Комментарий исходника

```
Send submix modulation changes to audio devices
```

<a id="sym-1310132"></a>

## USoundSubmix::GetAudioDeviceFrom

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 499 · prototype

```
FAudioDevice * USoundSubmix::GetAudioDeviceFrom(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352814)

Комментарий исходника

```
Return the audio device that corresponds to the provided world context object.
```

<a id="sym-1310133"></a>

## USoundSubmix::InitDeprecatedDefaults

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 515 · prototype

```
void USoundSubmix::InitDeprecatedDefaults()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352864)

<a id="sym-1310134"></a>

## USoundSubmix::HandleVersionMigration

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 516 · prototype

```
void USoundSubmix::HandleVersionMigration(const int32 Version)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352865)

<a id="sym-1310135"></a>

## USoundfieldSubmix::GetSoundfieldFactoryForSubmix

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 531 · prototype

```
ISoundfieldFactory * USoundfieldSubmix::GetSoundfieldFactoryForSubmix() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352837)

<a id="sym-1310136"></a>

## USoundfieldSubmix::GetSoundfieldEncodingSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 532 · prototype

```
const USoundfieldEncodingSettingsBase * USoundfieldSubmix::GetSoundfieldEncodingSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352838)

<a id="sym-1310137"></a>

## USoundfieldSubmix::GetSoundfieldProcessors

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 533 · prototype

```
TArray<USoundfieldEffectBase * > USoundfieldSubmix::GetSoundfieldProcessors() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352839)

<a id="sym-1310138"></a>

## USoundfieldSubmix::GetSubmixFormat

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 549 · prototype

```
FName USoundfieldSubmix::GetSubmixFormat() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352840)

Комментарий исходника

```
Traverses parent submixes until we find a submix that doesn't inherit its soundfield format.
```

<a id="sym-1310139"></a>

## USoundfieldSubmix::GetEncodingSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 555 · prototype

```
const USoundfieldEncodingSettingsBase * USoundfieldSubmix::GetEncodingSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352841)

Комментарий исходника

```
Traverses parent submixes until we find a submix that specifies encoding settings.
```

<a id="sym-1310140"></a>

## USoundfieldSubmix::SanitizeLinks

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 558 · prototype

```
void USoundfieldSubmix::SanitizeLinks()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352842)

Комментарий исходника

```
This function goes through every child submix and the parent submix to ensure that they have a compatible format with this submix's format.
```

<a id="sym-1310141"></a>

## USoundfieldSubmix::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 561 · prototype

```
void USoundfieldSubmix::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352846)

<a id="sym-1310142"></a>

## USoundfieldSubmix::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 564 · prototype

```
void USoundfieldSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352843)

<a id="sym-1310143"></a>

## UEndpointSubmix::GetAudioEndpointForSubmix

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 578 · prototype

```
IAudioEndpointFactory * UEndpointSubmix::GetAudioEndpointForSubmix() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352847)

<a id="sym-1310144"></a>

## UEndpointSubmix::GetEndpointSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 579 · prototype

```
const UAudioEndpointSettingsBase * UEndpointSubmix::GetEndpointSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352848)

<a id="sym-1310145"></a>

## UEndpointSubmix::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 593 · prototype

```
void UEndpointSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352844)

<a id="sym-1310146"></a>

## UEndpointSubmix::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 597 · prototype

```
void UEndpointSubmix::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352845)

<a id="sym-1310147"></a>

## USoundfieldEndpointSubmix::GetSoundfieldEndpointForSubmix

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 609 · prototype

```
ISoundfieldEndpointFactory * USoundfieldEndpointSubmix::GetSoundfieldEndpointForSubmix() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352849)

<a id="sym-1310148"></a>

## USoundfieldEndpointSubmix::GetEndpointSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 610 · prototype

```
const USoundfieldEndpointSettingsBase * USoundfieldEndpointSubmix::GetEndpointSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352850)

<a id="sym-1310149"></a>

## USoundfieldEndpointSubmix::GetEncodingSettings

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 611 · prototype

```
const USoundfieldEncodingSettingsBase * USoundfieldEndpointSubmix::GetEncodingSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352851)

<a id="sym-1310150"></a>

## USoundfieldEndpointSubmix::GetSoundfieldProcessors

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 612 · prototype

```
TArray<USoundfieldEffectBase * > USoundfieldEndpointSubmix::GetSoundfieldProcessors() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352852)

<a id="sym-1310151"></a>

## USoundfieldEndpointSubmix::RecurseCheckChild

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 624 · prototype

```
bool USoundfieldEndpointSubmix::RecurseCheckChild(const USoundSubmix * ChildSoundSubmix) const
```

Комментарий исходника

```
@return true if the child sound class exists in the tree
```

<a id="sym-1310152"></a>

## USoundfieldEndpointSubmix::SanitizeLinks

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 627 · prototype

```
void USoundfieldEndpointSubmix::SanitizeLinks()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352855)

Комментарий исходника

```
This function goes through every child submix and the parent submix to ensure that they have a compatible format.
```

<a id="sym-1310153"></a>

## USoundfieldEndpointSubmix::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 642 · prototype

```
void USoundfieldEndpointSubmix::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352856)

<a id="sym-1310154"></a>

## USoundfieldEndpointSubmix::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 644 · prototype

```
void USoundfieldEndpointSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352857)

<a id="sym-1310155"></a>

## SubmixUtils::ForEachStaticChildRecursive

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 650 · prototype

```
void SubmixUtils::ForEachStaticChildRecursive(USoundSubmixBase * StartingPoint,const TFunction<void (USoundSubmixBase *)> & Op)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352860)

<a id="sym-1310156"></a>

## SubmixUtils::AreSubmixFormatsCompatible

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 652 · prototype

```
bool SubmixUtils::AreSubmixFormatsCompatible(const USoundSubmixBase * ChildSubmix,const USoundSubmixBase * ParentSubmix)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352858)

<a id="sym-1310157"></a>

## SubmixUtils::FindInGraph

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 654 · prototype

```
bool SubmixUtils::FindInGraph(const USoundSubmixBase * InEntryPoint,const USoundSubmixBase * InToMatch,bool bShouldAcsend,FAudioDeviceHandle InDevice={})
```

[Разбор связанной реализации](symbols-1353.md#sym-1352859)

<a id="sym-1310158"></a>

## SubmixUtils::FindRoot

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 655 · prototype

```
const USoundSubmixBase * SubmixUtils::FindRoot(const USoundSubmixBase * InStartingPoint,FAudioDeviceHandle InDevice)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352861)

<a id="sym-1310159"></a>

## SubmixUtils::RefreshEditorForSubmix

Source/Runtime/Engine/Classes/Sound/SoundSubmix.h, строка 658 · prototype

```
void SubmixUtils::RefreshEditorForSubmix(const USoundSubmixBase * InSubmix)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352862)

<a id="sym-1310160"></a>

## FSoundSubmixSpectralAnalysisBandSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 35 · prototype

```
FSoundSubmixSpectralAnalysisBandSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310161"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 54 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnSubmixEnvelopeBP,const TArray<float> &,Envelope)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubmixEnvelopeBP,const TArray<float> &,Envelope). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1310162"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 56 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnSubmixSpectralAnalysisBP,const TArray<float> &,Magnitude)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubmixSpectralAnalysisBP,const TArray<float> &,Magnitude). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1310163"></a>

## FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 87 · prototype

```
GENERATED_USTRUCT_BODY () FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310164"></a>

## FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 92 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase(const FSoundSubmixSendInfoBase &)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310165"></a>

## FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 93 · prototype

```
FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase(FSoundSubmixSendInfoBase &&)
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310166"></a>

## FSoundSubmixSendInfoBase::operator =

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 94 · prototype

```
FSoundSubmixSendInfoBase & FSoundSubmixSendInfoBase::operator =(const FSoundSubmixSendInfoBase &)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1310167"></a>

## FSoundSubmixSendInfoBase::operator =

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 95 · prototype

```
FSoundSubmixSendInfoBase & FSoundSubmixSendInfoBase::operator =(FSoundSubmixSendInfoBase &&)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1310168"></a>

## FSoundSubmixSendInfoBase::~FSoundSubmixSendInfoBase

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 96 · prototype

```
FSoundSubmixSendInfoBase::~FSoundSubmixSendInfoBase()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310169"></a>

## FSoundSubmixSendInfoBase::PostSerialize

Source/Runtime/Engine/Classes/Sound/SoundSubmixSend.h, строка 100 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSoundSubmixSendInfoBase::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352870)

<a id="sym-1310170"></a>

## FSoundTimecodeOffset::operator ==

Source/Runtime/Engine/Classes/Sound/SoundTimecodeOffset.h, строка 14 · function

```
bool FSoundTimecodeOffset::operator ==(const FSoundTimecodeOffset & InRhs) const
```

Результат определяет оператор == для левого операнда NumOfSecondsSinceMidnight и правого операнда InRhs.NumOfSecondsSinceMidnight.

AST · строки 14–18

```
17 Возвращает NumOfSecondsSinceMidnight == InRhs.NumOfSecondsSinceMidnight
```

<a id="sym-1310171"></a>

## LexToString

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 60 · function

```
const TCHAR * LexToString(const EDecompressionType InType)
```

AST · строки 60–70

```
62 Операция — #define CASE_TO_STRING(X) case X: return TEXT(#X);
63 Выбор ветви — switch(InType)
65   Вызывает FOREACH_ENUM_EDECOMPRESSIONTYPE(CASE_TO_STRING)
66   Ветка default
66     Выходит из ближайшего цикла или switch — break;
68 Возвращает TEXT("Unknown")
69 Операция — #undef CASE_TO_STRING
```

<a id="sym-1310172"></a>

## FStreamedAudioChunk::Serialize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 99 · prototype

```
void FStreamedAudioChunk::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352920)

Комментарий исходника

```
Serialization.
```

<a id="sym-1310173"></a>

## FStreamedAudioChunk::GetCopy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 102 · prototype

```
bool FStreamedAudioChunk::GetCopy(void ** OutChunkData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352921)

Комментарий исходника

```
returns false if data retrieval failed
```

<a id="sym-1310174"></a>

## FStreamedAudioChunk::MoveOutAsBuffer

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 105 · prototype

```
FBulkDataBuffer<uint8> FStreamedAudioChunk::MoveOutAsBuffer()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352922)

Комментарий исходника

```
Moves the memory out of the byte bulk-data. (Does copy with Discard original)
```

<a id="sym-1310175"></a>

## FStreamedAudioChunk::StoreInDerivedDataCache

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 138 · prototype

```
uint32 FStreamedAudioChunk::StoreInDerivedDataCache(const FString & InDerivedDataKey,const FStringView & SoundWaveName)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352923)

Комментарий исходника

```
Place chunk data in the derived data cache associated with the provided
key.
```

<a id="sym-1310176"></a>

## FStreamedAudioPlatformData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 148 · prototype

```
FStreamedAudioPlatformData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310177"></a>

## FStreamedAudioPlatformData::FStreamedAudioPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 165 · prototype

```
FStreamedAudioPlatformData::FStreamedAudioPlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317379)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1310178"></a>

## FStreamedAudioPlatformData::~FStreamedAudioPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 168 · prototype

```
FStreamedAudioPlatformData::~FStreamedAudioPlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317380)

Комментарий исходника

```
Destructor.
```

<a id="sym-1310179"></a>

## FStreamedAudioPlatformData::GetChunkFromDDC

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 177 · prototype

```
int32 FStreamedAudioPlatformData::GetChunkFromDDC(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded=false)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317382)

Комментарий исходника

```
Try to load audio chunk from the derived data cache or build it if it isn't there.
@param ChunkIndex	The Chunk index to load.
@param OutChunkData	Address of pointer that will store chunk data - should
					either be NULL or have enough space for the chunk
@returns if > 0, the size of the chunk in bytes. If 0, the chunk failed to load.
```

<a id="sym-1310180"></a>

## FStreamedAudioPlatformData::GetChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 180 · prototype

```
TIndirectArray<struct FStreamedAudioChunk> & FStreamedAudioPlatformData::GetChunks() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317340)

Комментарий исходника

```
Get the chunks while making sure any async task are finished before returning.
```

<a id="sym-1310181"></a>

## FStreamedAudioPlatformData::GetNumChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 183 · prototype

```
int32 FStreamedAudioPlatformData::GetNumChunks() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317341)

Комментарий исходника

```
Get the number of chunks while making sure any async task are finished before returning.
```

<a id="sym-1310182"></a>

## FStreamedAudioPlatformData::GetAudioFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 186 · prototype

```
FName FStreamedAudioPlatformData::GetAudioFormat() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317342)

Комментарий исходника

```
Get the audio format making sure any async task are finished before returning.
```

<a id="sym-1310183"></a>

## FStreamedAudioPlatformData::Serialize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 189 · prototype

```
void FStreamedAudioPlatformData::Serialize(FArchive & Ar,class USoundWave * Owner)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317386)

Комментарий исходника

```
Serialization.
```

<a id="sym-1310184"></a>

## FStreamedAudioPlatformData::Cache

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 192 · prototype

```
void FStreamedAudioPlatformData::Cache(class USoundWave & InSoundWave,const FPlatformAudioCookOverrides * CompressionOverrides,FName AudioFormatName,uint32 InFlags,const ITargetPlatform * InTargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317369)

<a id="sym-1310185"></a>

## FStreamedAudioPlatformData::FinishCache

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 193 · prototype

```
void FStreamedAudioPlatformData::FinishCache()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317374)

<a id="sym-1310186"></a>

## FStreamedAudioPlatformData::IsFinishedCache

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 194 · prototype

```
bool FStreamedAudioPlatformData::IsFinishedCache() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317373)

<a id="sym-1310187"></a>

## FStreamedAudioPlatformData::IsAsyncWorkComplete

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 195 · prototype

```
bool FStreamedAudioPlatformData::IsAsyncWorkComplete() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317372)

<a id="sym-1310188"></a>

## FStreamedAudioPlatformData::IsCompiling

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 196 · prototype

```
bool FStreamedAudioPlatformData::IsCompiling() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317371)

<a id="sym-1310189"></a>

## FStreamedAudioPlatformData::TryInlineChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 197 · prototype

```
bool FStreamedAudioPlatformData::TryInlineChunkData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317378)

<a id="sym-1310190"></a>

## FStreamedAudioPlatformData::AreDerivedChunksAvailable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 200 · prototype

```
bool FStreamedAudioPlatformData::AreDerivedChunksAvailable() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317385)

<a id="sym-1310191"></a>

## FStreamedAudioPlatformData::AreDerivedChunksAvailable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 202 · prototype

```
bool FStreamedAudioPlatformData::AreDerivedChunksAvailable(FStringView Context) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317383)

<a id="sym-1310192"></a>

## FStreamedAudioPlatformData::RescheduleAsyncTask

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 209 · prototype

```
bool FStreamedAudioPlatformData::RescheduleAsyncTask(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317375)

Комментарий исходника

```
Utility function used internally to change task priority while maintaining thread-safety.
```

<a id="sym-1310193"></a>

## FStreamedAudioPlatformData::WaitAsyncTaskWithTimeout

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 211 · prototype

```
bool FStreamedAudioPlatformData::WaitAsyncTaskWithTimeout(float InTimeoutInSeconds)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317376)

Комментарий исходника

```
Utility function used internally to wait or poll a task while maintaining thread-safety.
```

<a id="sym-1310194"></a>

## FStreamedAudioPlatformData::DeserializeChunkFromDDC

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 222 · prototype

```
int32 FStreamedAudioPlatformData::DeserializeChunkFromDDC(TArray<uint8> SerializedData,FStreamedAudioChunk & ChunkToDeserializeInto,int32 ChunkIndex,uint8 ** & OutChunkData)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317381)

Комментарий исходника

```
Takes the results of a DDC operation and deserializes it into an FStreamedAudioChunk struct.
@param SerializedData Serialized data resulting from DDC.GetAsynchronousResults or DDC.GetSynchronous.
@param ChunkToDeserializeInto is the chunk to fill with the deserialized data.
@param ChunkIndex is the index of the chunk in this instance of FStreamedAudioPlatformData.
@param OutChunkData is a pointer to a pointer to populate with the chunk itself, or if pointing to nullptr, returns an allocated buffer.
@returns the size of the chunk loaded in bytes, or zero if the chunk didn't load.
```

<a id="sym-1310195"></a>

## FSoundWaveSpectralData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 228 · prototype

```
FSoundWaveSpectralData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310196"></a>

## FSoundWaveSpectralDataPerSound::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 246 · prototype

```
FSoundWaveSpectralDataPerSound::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310197"></a>

## FSoundWaveEnvelopeDataPerSound::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 264 · prototype

```
FSoundWaveEnvelopeDataPerSound::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310198"></a>

## FCompareSpectralDataByFrequencyHz::operator ()

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 282 · function

```
bool FCompareSpectralDataByFrequencyHz::operator ()(const FSoundWaveSpectralData & A,const FSoundWaveSpectralData & B) const
```

Результат определяет оператор < для левого операнда A.FrequencyHz и правого операнда B.FrequencyHz.

AST · строки 282–285

```
284 Возвращает A.FrequencyHz < B.FrequencyHz
```

<a id="sym-1310199"></a>

## FSoundWaveSpectralDataEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 293 · prototype

```
FSoundWaveSpectralDataEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310200"></a>

## FSoundWaveSpectralTimeData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 309 · prototype

```
FSoundWaveSpectralTimeData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310201"></a>

## FSoundWaveEnvelopeTimeData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 324 · prototype

```
FSoundWaveEnvelopeTimeData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310202"></a>

## Audio::ToName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 375 · function

```
FName Audio::ToName(ESoundAssetCompressionType InDecoderType)
```

AST · строки 375–390

```
377 Выбор ветви — switch (InDecoderType)
379   Ветка ESoundAssetCompressionType::RADAudio
379     Возвращает NAME_RADA
380   Ветка ESoundAssetCompressionType::BinkAudio
380     Возвращает NAME_BINKA
381   Ветка ESoundAssetCompressionType::ADPCM
381     Возвращает NAME_ADPCM
382   Ветка ESoundAssetCompressionType::PCM
382     Возвращает NAME_PCM
383   Ветка ESoundAssetCompressionType::Opus
383     Возвращает NAME_OPUS
384   Ветка ESoundAssetCompressionType::PlatformSpecific
384     Возвращает NAME_PLATFORM_SPECIFIC
385   Ветка ESoundAssetCompressionType::ProjectDefined
385     Возвращает NAME_PROJECT_DEFINED
386   Ветка default
387     Вызывает ensure(false)
388     Возвращает TEXT("UNKNOWN")
```

<a id="sym-1310203"></a>

## Audio::ToSoundAssetCompressionType

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 392 · function

```
ESoundAssetCompressionType Audio::ToSoundAssetCompressionType(EDefaultAudioCompressionType InDefaultCompressionType)
```

AST · строки 392–406

```
394 Выбор ветви — switch (InDefaultCompressionType)
396   Ветка EDefaultAudioCompressionType::RADAudio
396     Возвращает ESoundAssetCompressionType::RADAudio
397   Ветка EDefaultAudioCompressionType::BinkAudio
397     Возвращает ESoundAssetCompressionType::BinkAudio
398   Ветка EDefaultAudioCompressionType::ADPCM
398     Возвращает ESoundAssetCompressionType::ADPCM
399   Ветка EDefaultAudioCompressionType::PCM
399     Возвращает ESoundAssetCompressionType::PCM
400   Ветка EDefaultAudioCompressionType::Opus
400     Возвращает ESoundAssetCompressionType::Opus
401   Ветка EDefaultAudioCompressionType::PlatformSpecific
401     Возвращает ESoundAssetCompressionType::PlatformSpecific
402   Ветка default
403     Вызывает ensure(false)
404     Возвращает ESoundAssetCompressionType::PlatformSpecific
```

<a id="sym-1310204"></a>

## ISoundWaveClient::ISoundWaveClient

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 411 · function

```
ISoundWaveClient::ISoundWaveClient()
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-1310205"></a>

## ISoundWaveClient::~ISoundWaveClient

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 412 · prototype

```
ISoundWaveClient::~ISoundWaveClient()
```

Явное объявление · строки 412–412

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310206"></a>

## ISoundWaveClient::OnBeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 415 · prototype

```
bool ISoundWaveClient::OnBeginDestroy(class USoundWave * Wave)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310207"></a>

## ISoundWaveClient::OnIsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 416 · prototype

```
bool ISoundWaveClient::OnIsReadyForFinishDestroy(class USoundWave * Wave) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310208"></a>

## ISoundWaveClient::OnFinishDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 417 · prototype

```
void ISoundWaveClient::OnFinishDestroy(class USoundWave * Wave)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310209"></a>

## USoundWave::AddPlayingSource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 471 · function

```
void USoundWave::AddPlayingSource()
```

Передаёт управление NumSourcesPlaying.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает NumSourcesPlaying.Increment()
```

<a id="sym-1310210"></a>

## USoundWave::RemovePlayingSource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 476 · function

```
void USoundWave::RemovePlayingSource()
```

AST · строки 476–480

```
478 Вызывает check(NumSourcesPlaying.GetValue() > 0)
479 Вызывает NumSourcesPlaying.Decrement()
```

<a id="sym-1310211"></a>

## USoundWave::GetSoundAssetCompressionType

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 484 · prototype

```
ESoundAssetCompressionType USoundWave::GetSoundAssetCompressionType() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352938)

Комментарий исходника

```
Returns the sound's asset compression type.
```

<a id="sym-1310212"></a>

## USoundWave::GetSoundAssetCompressionTypeEnum

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 487 · prototype

```
ESoundAssetCompressionType USoundWave::GetSoundAssetCompressionTypeEnum() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352939)

Комментарий исходника

```
will return the raw value, (i.e. does not resolve options such as "Project Defined" to the correct codec)
```

<a id="sym-1310213"></a>

## USoundWave::SetSoundAssetCompressionType

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 491 · prototype

```
void USoundWave::SetSoundAssetCompressionType(ESoundAssetCompressionType InSoundAssetCompressionType,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352940)

Комментарий исходника

```
Procedurally set the compression type.
```

<a id="sym-1310214"></a>

## USoundWave::GetCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 495 · prototype

```
TArray<FSoundWaveCuePoint> USoundWave::GetCuePoints() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352941)

Комментарий исходника

```
Filters for the cue points that are _not_ loop regions and returns those as a new array
```

<a id="sym-1310215"></a>

## USoundWave::SetAllCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 496 · prototype

```
void USoundWave::SetAllCuePoints(TArray<FSoundWaveCuePoint> InCuePoints) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352942)

<a id="sym-1310216"></a>

## USoundWave::GetSoundWaveCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 499 · prototype

```
TArray<FSoundWaveCuePoint> USoundWave::GetSoundWaveCuePoints() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352943)

<a id="sym-1310217"></a>

## USoundWave::SetSoundWaveCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 500 · prototype

```
void USoundWave::SetSoundWaveCuePoints(const TArray<FSoundWaveCuePoint> & InCuePoints)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352944)

<a id="sym-1310218"></a>

## USoundWave::GetCuePointOrigin

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 502 · prototype

```
const ESoundWaveCuePointOrigin USoundWave::GetCuePointOrigin() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352945)

<a id="sym-1310219"></a>

## USoundWave::SetCuePointOrigin

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 503 · prototype

```
void USoundWave::SetCuePointOrigin(const ESoundWaveCuePointOrigin InCuePointOrigin)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352946)

<a id="sym-1310220"></a>

## USoundWave::GetCuePointOriginPropertyName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 505 · function

```
FName USoundWave::GetCuePointOriginPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USoundWave, CuePointOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–505

```
505 Возвращает GET_MEMBER_NAME_CHECKED(USoundWave, CuePointOrigin)
```

<a id="sym-1310221"></a>

## USoundWave::SetLoudnessValues

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 508 · prototype

```
void USoundWave::SetLoudnessValues(const float InLUFS,const float InSamplePeakDB)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352947)

Комментарий исходника

```
Set gated LUFS and SamplePeakDB values
```

<a id="sym-1310222"></a>

## USoundWave::GetLoopRegions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 513 · prototype

```
TArray<FSoundWaveCuePoint> USoundWave::GetLoopRegions() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352948)

Комментарий исходника

```
Filters for the cue points that _are_ loop regions and returns those as a new array
```

<a id="sym-1310223"></a>

## USoundWave::GetRuntimeFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 516 · prototype

```
FName USoundWave::GetRuntimeFormat() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352949)

Комментарий исходника

```
Returns the Runtime format of the wave
```

<a id="sym-1310224"></a>

## USoundWave::ResetInvalidTemplateArguments

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 523 · prototype

```
void USoundWave::ResetInvalidTemplateArguments()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352950)

Комментарий исходника

```
For use when creating a new soundwave with another soundwave used as a template
We do not want to inherit these values from the template, as the data may be incorrect
rather we re-parse them from the incoming file.
```

<a id="sym-1310225"></a>

## USoundWave::GetWorkingSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 532 · prototype

```
const TSharedRef<FSoundWaveData> & USoundWave::GetWorkingSoundWaveData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352951)

Комментарий исходника

```
if UE_USOUNDWAVE_HOT_RELOADING_ENABLED is true, the sound wave will have
its own, un-published copy of sound wave data (TSharedRef<FSoundWaveData> WorkingSoundWaveData)
Otherwise, we use and make changes to the Proxy->PublishedSoundWaveData directly.

This getter will return the correct one.
```

<a id="sym-1310226"></a>

## USoundWave::GetInterpolatedCookedFFTDataForTime

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 610 · prototype

```
bool USoundWave::GetInterpolatedCookedFFTDataForTime(float InTime,uint32 & InOutLastIndex,TArray<FSoundWaveSpectralData> & OutData,bool bLoop)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353028)

Комментарий исходника

```
Helper function to get interpolated cooked FFT data for a given time value.
```

<a id="sym-1310227"></a>

## USoundWave::GetInterpolatedCookedEnvelopeDataForTime

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 611 · prototype

```
bool USoundWave::GetInterpolatedCookedEnvelopeDataForTime(float InTime,uint32 & InOutLastIndex,float & OutAmplitude,bool bLoop)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353030)

<a id="sym-1310228"></a>

## USoundWave::GetHandleForChunkOfAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 616 · prototype

```
void USoundWave::GetHandleForChunkOfAudio(TFunction<void (FAudioChunkHandle &&)> OnLoadCompleted,bool bForceSync=false,int32 ChunkIndex=1,ENamedThreads::Type CallbackThread=ENamedThreads::GameThread)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353031)

Комментарий исходника

```
If stream caching is enabled, allows the user to retain a strong handle to the first chunk of audio in the cache.
 Please note that this USoundWave is NOT guaranteed to be still alive when OnLoadCompleted is called.
```

<a id="sym-1310229"></a>

## USoundWave::RetainCompressedAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 621 · prototype

```
void USoundWave::RetainCompressedAudio(bool bForceSync=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353035)

Комментарий исходника

```
If stream caching is enabled, set this sound wave to retain a strong handle to its first chunk.
 If not called on the game thread, bForceSync must be true.
```

<a id="sym-1310230"></a>

## USoundWave::ReleaseCompressedAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 624 · prototype

```
void USoundWave::ReleaseCompressedAudio()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353038)

Комментарий исходника

```
If stream caching is enabled and au.streamcache.KeepFirstChunkInMemory is 1, this will release this USoundWave's first chunk, allowing it to be deleted.
```

<a id="sym-1310231"></a>

## USoundWave::IsRetainingAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 626 · prototype

```
bool USoundWave::IsRetainingAudio()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353039)

<a id="sym-1310232"></a>

## USoundWave::OverrideLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 632 · prototype

```
void USoundWave::OverrideLoadingBehavior(ESoundWaveLoadingBehavior InLoadingBehavior)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353040)

Комментарий исходника

```
If Stream Caching is enabled, this can be used to override the default loading behavior of this USoundWave.
This can even be called on USoundWaves that still have the RF_NeedLoad flag, and won't be stomped by serialization.
NOTE: The new behavior will be ignored if it is less memory-aggressive than existing (even inherited) behavior
```

<a id="sym-1310233"></a>

## USoundWave::GetLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 638 · prototype

```
ESoundWaveLoadingBehavior USoundWave::GetLoadingBehavior(bool bCheckSoundClasses=true) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353053)

Комментарий исходника

```
Returns the loading behavior we should use for this sound wave.
 If this is called within Serialize(), this should be called with bCheckSoundClasses = false,
 Since there is no guarantee that the deserialized USoundClasses have been resolved yet.
```

<a id="sym-1310234"></a>

## USoundWave::GetTransformationChainConfig

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 647 · prototype

```
const FWaveTransformUObjectConfiguration & USoundWave::GetTransformationChainConfig() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353042)

<a id="sym-1310235"></a>

## USoundWave::UpdateTransformations

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 648 · prototype

```
const FWaveTransformUObjectConfiguration & USoundWave::UpdateTransformations()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353043)

<a id="sym-1310236"></a>

## USoundWave::OverwriteSoundWaveDataWithTransformationData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 650 · prototype

```
void USoundWave::OverwriteSoundWaveDataWithTransformationData(const TArrayView<TObjectPtr<UWaveformTransformationBase>> InTransformations={})
```

[Разбор связанной реализации](symbols-1354.md#sym-1353044)

Комментарий исходника

```
Pass in a Transformations array to overwrite this soundwave with another soundwaves transformation data
```

<a id="sym-1310237"></a>

## USoundWave::GetWaveformTransformationInfo

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 651 · prototype

```
FWaveformTransformationInfo USoundWave::GetWaveformTransformationInfo() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353047)

<a id="sym-1310238"></a>

## USoundWave::GetInterpolatedCookedFFTDataForTimeInternal

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 658 · prototype

```
uint32 USoundWave::GetInterpolatedCookedFFTDataForTimeInternal(float InTime,uint32 StartingIndex,TArray<FSoundWaveSpectralData> & OutData,bool bLoop)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353027)

Комментарий исходника

```
Helper functions to search analysis data. Takes starting index to start query. Returns which data index the result was found at. Returns INDEX_NONE if not found.
```

<a id="sym-1310239"></a>

## USoundWave::GetInterpolatedCookedEnvelopeDataForTimeInternal

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 659 · prototype

```
uint32 USoundWave::GetInterpolatedCookedEnvelopeDataForTimeInternal(float InTime,uint32 StartingIndex,float & OutAmplitude,bool bLoop)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353029)

<a id="sym-1310240"></a>

## USoundWave::CacheInheritedLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 677 · prototype

```
void USoundWave::CacheInheritedLoadingBehavior() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353048)

Комментарий исходника

```
We cache a soundwave's loading behavior on the first call to USoundWave::GetLoadingBehaviorForWave(true);
Caches resolved loading behavior from the SoundClass graph. Must be called on the game thread.
```

<a id="sym-1310241"></a>

## USoundWave::UpdateAsset

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 681 · prototype

```
void USoundWave::UpdateAsset(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353041)

<a id="sym-1310242"></a>

## USoundWave::SerializeCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 835 · prototype

```
void USoundWave::SerializeCuePoints(FArchive & Ar,const bool bIsLoadingFromCookedArchive)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353049)

<a id="sym-1310243"></a>

## USoundWave::GetCompressionQuality

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 840 · prototype

```
int32 USoundWave::GetCompressionQuality() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353016)

Комментарий исходника

```
Returns the compression quality of the sound asset.
```

<a id="sym-1310244"></a>

## USoundWave::GetResourceSize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 845 · prototype

```
int32 USoundWave::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352912)

<a id="sym-1310245"></a>

## USoundWave::GetCloudStreamingEnabledPropertyName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 902 · function

```
FName USoundWave::GetCloudStreamingEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USoundWave, bEnableCloudStreaming. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–902

```
902 Возвращает GET_MEMBER_NAME_CHECKED(USoundWave, bEnableCloudStreaming)
```

<a id="sym-1310246"></a>

## USoundWave::SetCloudStreamingEnabled

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 903 · prototype

```
void USoundWave::SetCloudStreamingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352914)

<a id="sym-1310247"></a>

## USoundWave::IsCloudStreamingEnabled

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 904 · prototype

```
bool USoundWave::IsCloudStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352915)

<a id="sym-1310248"></a>

## USoundWave::TriggerRecookForCloudStreaming

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 905 · prototype

```
void USoundWave::TriggerRecookForCloudStreaming()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352916)

<a id="sym-1310249"></a>

## USoundWave::GetCloudStreamingPlatformSettingsPropertyName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 906 · function

```
FName USoundWave::GetCloudStreamingPlatformSettingsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USoundWave, PlatformSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает GET_MEMBER_NAME_CHECKED(USoundWave, PlatformSettings)
```

<a id="sym-1310250"></a>

## USoundWave::GetCloudStreamingPlatformSettings

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 907 · function

```
TMap<FGuid,FSoundWaveCloudStreamingPlatformSettings> & USoundWave::GetCloudStreamingPlatformSettings()
```

Границы Ctags · строки 907–907

```
907 Возвращает PlatformSettings
```

<a id="sym-1310251"></a>

## USoundWave::GetCloudStreamingPlatformSettings

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 908 · function

```
const TMap<FGuid,FSoundWaveCloudStreamingPlatformSettings> & USoundWave::GetCloudStreamingPlatformSettings() const
```

Границы Ctags · строки 908–908

```
908 Возвращает PlatformSettings
```

<a id="sym-1310252"></a>

## USoundWave::GetRunningPlatform

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 915 · prototype

```
ITargetPlatform * USoundWave::GetRunningPlatform()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352917)

Комментарий исходника

```
helper function for getting the cached name of the current platform.
```

<a id="sym-1310253"></a>

## USoundWave::GetDefaultLoadingBehaviorCVarName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 918 · prototype

```
const TCHAR * USoundWave::GetDefaultLoadingBehaviorCVarName()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352918)

Комментарий исходника

```
Used to ensure that we recook USoundWaves if the default loading behavior has changed
```

<a id="sym-1310254"></a>

## USoundWave::GetDefaultLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 920 · prototype

```
ESoundWaveLoadingBehavior USoundWave::GetDefaultLoadingBehavior()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352919)

<a id="sym-1310255"></a>

## USoundWave::GetResourceData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 941 · prototype

```
const uint8 * USoundWave::GetResourceData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352913)

<a id="sym-1310256"></a>

## USoundWave::FEditorAudioBulkData::FEditorAudioBulkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 971 · function

```
USoundWave::FEditorAudioBulkData::FEditorAudioBulkData()
```

AST · строки 971–975

```
972 Инициализирует — : RawData() , SoundWave()
974 Пустое тело функции.
```

<a id="sym-1310257"></a>

## USoundWave::FEditorAudioBulkData::FEditorAudioBulkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 977 · function

```
USoundWave::FEditorAudioBulkData::FEditorAudioBulkData(USoundWave * Owner)
```

Выполняет присваивание SoundWave из Owner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 977–980

```
979 Записывает в SoundWave значение Owner
```

<a id="sym-1310258"></a>

## USoundWave::FEditorAudioBulkData::CreateFromBulkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 982 · prototype

```
void USoundWave::FEditorAudioBulkData::CreateFromBulkData(FBulkData & InBulkData,const FGuid & InGuid,UObject * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353106)

<a id="sym-1310259"></a>

## USoundWave::FEditorAudioBulkData::Serialize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 983 · prototype

```
void USoundWave::FEditorAudioBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bAllowRegister=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353105)

<a id="sym-1310260"></a>

## USoundWave::FEditorAudioBulkData::GetPayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 984 · prototype

```
TFuture<FSharedBuffer> USoundWave::FEditorAudioBulkData::GetPayload(const EPayloadFlags Flags=EPayloadFlags::None) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353102)

<a id="sym-1310261"></a>

## USoundWave::FEditorAudioBulkData::HasPayloadData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 985 · prototype

```
bool USoundWave::FEditorAudioBulkData::HasPayloadData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353104)

<a id="sym-1310262"></a>

## USoundWave::FEditorAudioBulkData::UpdatePayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 986 · prototype

```
void USoundWave::FEditorAudioBulkData::UpdatePayload(FSharedBuffer InPayload,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353103)

<a id="sym-1310263"></a>

## USoundWave::FEditorAudioBulkData::CreateLegacyUniqueIdentifier

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 994 · function

```
void USoundWave::FEditorAudioBulkData::CreateLegacyUniqueIdentifier(UObject * Owner)
```

Передаёт управление RawData.CreateLegacyUniqueIdentifier с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 994–997

```
996 Вызывает RawData.CreateLegacyUniqueIdentifier(Owner)
```

<a id="sym-1310264"></a>

## USoundWave::FEditorAudioBulkData::Reset

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 999 · function

```
void USoundWave::FEditorAudioBulkData::Reset()
```

Передаёт управление RawData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 999–1002

```
1001 Вызывает RawData.Reset()
```

<a id="sym-1310265"></a>

## USoundWave::FEditorAudioBulkData::UnloadData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1004 · function

```
void USoundWave::FEditorAudioBulkData::UnloadData()
```

Передаёт управление RawData.UnloadData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1004–1007

```
1006 Вызывает RawData.UnloadData()
```

<a id="sym-1310266"></a>

## USoundWave::FEditorAudioBulkData::DetachFromDisk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1009 · function

```
void USoundWave::FEditorAudioBulkData::DetachFromDisk(FArchive * Ar,bool bEnsurePayloadIsLoaded)
```

Передаёт управление RawData.DetachFromDisk с аргументами Ar, bEnsurePayloadIsLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 1009–1012

```
1011 Вызывает RawData.DetachFromDisk(Ar, bEnsurePayloadIsLoaded)
```

<a id="sym-1310267"></a>

## USoundWave::FEditorAudioBulkData::GetIdentifier

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1014 · function

```
FGuid USoundWave::FEditorAudioBulkData::GetIdentifier() const
```

Возвращает результат RawData.GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1017

```
1016 Возвращает RawData.GetIdentifier()
```

<a id="sym-1310268"></a>

## USoundWave::FEditorAudioBulkData::GetPayloadId

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1019 · function

```
const FIoHash & USoundWave::FEditorAudioBulkData::GetPayloadId() const
```

Возвращает результат RawData.GetPayloadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1019–1022

```
1021 Возвращает RawData.GetPayloadId()
```

<a id="sym-1310269"></a>

## USoundWave::FEditorAudioBulkData::GetPayloadSize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1023 · function

```
int64 USoundWave::FEditorAudioBulkData::GetPayloadSize() const
```

Возвращает результат RawData.GetPayloadSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1026

```
1025 Возвращает RawData.GetPayloadSize()
```

<a id="sym-1310270"></a>

## USoundWave::FEditorAudioBulkData::DoesPayloadNeedLoading

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1028 · function

```
bool USoundWave::FEditorAudioBulkData::DoesPayloadNeedLoading() const
```

Возвращает результат RawData.DoesPayloadNeedLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает RawData.DoesPayloadNeedLoading()
```

<a id="sym-1310271"></a>

## USoundWave::FEditorAudioBulkData::GetCompressedPayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1033 · function

```
TFuture<FCompressedBuffer> USoundWave::FEditorAudioBulkData::GetCompressedPayload() const
```

Возвращает результат RawData.GetCompressedPayload без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1036

```
1035 Возвращает RawData.GetCompressedPayload()
```

<a id="sym-1310272"></a>

## USoundWave::FEditorAudioBulkData::UpdatePayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1038 · function

```
void USoundWave::FEditorAudioBulkData::UpdatePayload(FCompressedBuffer InPayload,UObject * Owner=nullptr)
```

Передаёт управление RawData.UpdatePayload с аргументами InPayload, Owner. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1041

```
1040 Вызывает RawData.UpdatePayload(InPayload, Owner)
```

<a id="sym-1310273"></a>

## USoundWave::FEditorAudioBulkData::UpdatePayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1043 · function

```
void USoundWave::FEditorAudioBulkData::UpdatePayload(UE::Serialization::FEditorBulkData::FSharedBufferWithID InPayload,UObject * Owner=nullptr)
```

AST · строки 1043–1046

```
1045 Вызывает RawData.UpdatePayload(MoveTemp(InPayload), Owner)
```

<a id="sym-1310274"></a>

## USoundWave::FEditorAudioBulkData::SetCompressionOptions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1048 · function

```
void USoundWave::FEditorAudioBulkData::SetCompressionOptions(UE::Serialization::ECompressionOptions Option)
```

Передаёт управление RawData.SetCompressionOptions с аргументами Option. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1051

```
1050 Вызывает RawData.SetCompressionOptions(Option)
```

<a id="sym-1310275"></a>

## USoundWave::FEditorAudioBulkData::SetCompressionOptions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1053 · function

```
void USoundWave::FEditorAudioBulkData::SetCompressionOptions(ECompressedBufferCompressor Compressor,ECompressedBufferCompressionLevel CompressionLevel)
```

Передаёт управление RawData.SetCompressionOptions с аргументами Compressor, CompressionLevel. Сам вызов записан как отдельная инструкция.

AST · строки 1053–1056

```
1055 Вызывает RawData.SetCompressionOptions(Compressor, CompressionLevel)
```

<a id="sym-1310276"></a>

## USoundWave::FEditorAudioBulkData::GetBulkDataVersions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1058 · function

```
void USoundWave::FEditorAudioBulkData::GetBulkDataVersions(FArchive & InlineArchive,FPackageFileVersion & OutUEVersion,int32 & OutLicenseeUEVersion,FCustomVersionContainer & OutCustomVersions) const
```

Передаёт управление RawData.GetBulkDataVersions с аргументами InlineArchive, OutUEVersion, OutLicenseeUEVersion, OutCustomVersions. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает RawData.GetBulkDataVersions(InlineArchive, OutUEVersion, OutLicenseeUEVersion, OutCustomVersions)
```

<a id="sym-1310277"></a>

## USoundWave::FEditorAudioBulkData::TearOff

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1063 · function

```
void USoundWave::FEditorAudioBulkData::TearOff()
```

Передаёт управление RawData.TearOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1063–1066

```
1065 Вызывает RawData.TearOff()
```

<a id="sym-1310278"></a>

## USoundWave::FEditorAudioBulkData::CopyTornOff

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1068 · function

```
UE::Serialization::FEditorBulkData USoundWave::FEditorAudioBulkData::CopyTornOff() const
```

Возвращает результат RawData.CopyTornOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1071

```
1070 Возвращает RawData.CopyTornOff()
```

<a id="sym-1310279"></a>

## USoundWave::FEditorAudioBulkData::SerializeForRegistry

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1073 · function

```
void USoundWave::FEditorAudioBulkData::SerializeForRegistry(FArchive & Ar)
```

Передаёт управление RawData.SerializeForRegistry с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1073–1076

```
1075 Вызывает RawData.SerializeForRegistry(Ar)
```

<a id="sym-1310280"></a>

## USoundWave::FEditorAudioBulkData::CanSaveForRegistry

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1078 · function

```
bool USoundWave::FEditorAudioBulkData::CanSaveForRegistry() const
```

Возвращает результат RawData.CanSaveForRegistry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает RawData.CanSaveForRegistry()
```

<a id="sym-1310281"></a>

## USoundWave::FEditorAudioBulkData::HasPlaceholderPayloadId

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1083 · function

```
bool USoundWave::FEditorAudioBulkData::HasPlaceholderPayloadId() const
```

Возвращает результат RawData.HasPlaceholderPayloadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1086

```
1085 Возвращает RawData.HasPlaceholderPayloadId()
```

<a id="sym-1310282"></a>

## USoundWave::FEditorAudioBulkData::IsMemoryOnlyPayload

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1088 · function

```
bool USoundWave::FEditorAudioBulkData::IsMemoryOnlyPayload() const
```

Возвращает результат RawData.IsMemoryOnlyPayload без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает RawData.IsMemoryOnlyPayload()
```

<a id="sym-1310283"></a>

## USoundWave::FEditorAudioBulkData::UpdatePayloadId

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1093 · function

```
void USoundWave::FEditorAudioBulkData::UpdatePayloadId()
```

Возвращает результат RawData.UpdatePayloadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает RawData.UpdatePayloadId()
```

<a id="sym-1310284"></a>

## USoundWave::FEditorAudioBulkData::LocationMatches

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1098 · function

```
bool USoundWave::FEditorAudioBulkData::LocationMatches(const UE::Serialization::FEditorBulkData & Other) const
```

Возвращает результат RawData.LocationMatches с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1101

```
1100 Возвращает RawData.LocationMatches(Other)
```

<a id="sym-1310285"></a>

## USoundWave::FEditorAudioBulkData::UpdateRegistrationOwner

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1103 · function

```
void USoundWave::FEditorAudioBulkData::UpdateRegistrationOwner(UObject * Owner)
```

Передаёт управление RawData.UpdateRegistrationOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1106

```
1105 Вызывает RawData.UpdateRegistrationOwner(Owner)
```

<a id="sym-1310286"></a>

## USoundWave::Serialize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1132 · prototype

```
void USoundWave::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352937)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310287"></a>

## USoundWave::PostInitProperties

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1133 · prototype

```
void USoundWave::PostInitProperties()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352954)

<a id="sym-1310288"></a>

## USoundWave::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1134 · prototype

```
bool USoundWave::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1353000)

<a id="sym-1310289"></a>

## USoundWave::FinishDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1135 · prototype

```
void USoundWave::FinishDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353002)

<a id="sym-1310290"></a>

## USoundWave::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1136 · prototype

```
void USoundWave::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352970)

<a id="sym-1310291"></a>

## USoundWave::LoadZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1141 · prototype

```
bool USoundWave::LoadZerothChunk()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352972)

Комментарий исходника

```
Returns true if the zeroth chunk is loaded, or attempts to load it if not already loaded,
returning true if the load was successful. Can return false if either an error was encountered
in attempting to load the chunk or if stream caching is not enabled for the given sound.
```

<a id="sym-1310292"></a>

## USoundWave::GetNumChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1145 · prototype

```
uint32 USoundWave::GetNumChunks() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352973)

Комментарий исходника

```
Returns the amount of chunks this soundwave contains if it's streaming,
or zero if it is not a streaming source.
```

<a id="sym-1310293"></a>

## USoundWave::GetSizeOfChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1147 · prototype

```
uint32 USoundWave::GetSizeOfChunk(uint32 ChunkIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352974)

<a id="sym-1310294"></a>

## USoundWave::GetChunkSizeStats

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1152 · prototype

```
void USoundWave::GetChunkSizeStats(uint32 & OutTotalBytesOfAudioData,uint32 & OutMaxChunkBytesOfAudioData) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352975)

Комментарий исходника

```
Calculates audio streaming cache usage for this sound wave.
@param OutTotalBytesOfAudioData - The accumulated number of bytes of all audio data of all chunks for this sound wave.
@param OutMaxChunkBytesOfAudioData - The maximum number of bytes of audio data for all audio chunks for this sound wave.
```

<a id="sym-1310295"></a>

## USoundWave::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1154 · prototype

```
void USoundWave::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352976)

<a id="sym-1310296"></a>

## USoundWave::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1156 · prototype

```
void USoundWave::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352994)

<a id="sym-1310297"></a>

## USoundWave::CanEditChange

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1157 · prototype

```
bool USoundWave::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352995)

<a id="sym-1310298"></a>

## USoundWave::IsCompiling

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1160 · prototype

```
bool USoundWave::IsCompiling() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352907)

Комментарий исходника

```
IInterface_AsyncCompilation begin
```

<a id="sym-1310299"></a>

## USoundWave::IsAsyncWorkComplete

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1163 · prototype

```
bool USoundWave::IsAsyncWorkComplete() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352908)

<a id="sym-1310300"></a>

## USoundWave::PostImport

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1165 · prototype

```
void USoundWave::PostImport()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352909)

<a id="sym-1310301"></a>

## USoundWave::PreSave

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1167 · prototype

```
void USoundWave::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352981)

<a id="sym-1310302"></a>

## USoundWave::OnCookEvent

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1168 · prototype

```
void USoundWave::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352982)

<a id="sym-1310303"></a>

## USoundWave::RescheduleAsyncTask

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1173 · prototype

```
bool USoundWave::RescheduleAsyncTask(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352910)

Комментарий исходника

```
Utility function used internally to change task priority while maintaining thread-safety.
```

<a id="sym-1310304"></a>

## USoundWave::WaitAsyncTaskWithTimeout

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1175 · prototype

```
bool USoundWave::WaitAsyncTaskWithTimeout(float InTimeoutInSeconds)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352911)

Комментарий исходника

```
Utility function used internally to wait or poll a task while maintaining thread-safety.
```

<a id="sym-1310305"></a>

## USoundWave::CreateTransformations

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1181 · prototype

```
TArray<Audio::FTransformationPtr> USoundWave::CreateTransformations() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352996)

<a id="sym-1310306"></a>

## USoundWave::GetResourceSizeEx

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1184 · prototype

```
void USoundWave::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352925)

<a id="sym-1310307"></a>

## USoundWave::GetExporterName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1185 · prototype

```
FName USoundWave::GetExporterName()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352930)

<a id="sym-1310308"></a>

## USoundWave::GetDesc

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1186 · prototype

```
FString USoundWave::GetDesc()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352931)

<a id="sym-1310309"></a>

## USoundWave::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1187 · prototype

```
void USoundWave::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352933)

<a id="sym-1310310"></a>

## USoundWave::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1189 · prototype

```
void USoundWave::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352932)

<a id="sym-1310311"></a>

## USoundWave::IsPlayable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1193 · prototype

```
bool USoundWave::IsPlayable() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353005)

Комментарий исходника

```
~ Begin USoundBase Interface.
```

<a id="sym-1310312"></a>

## USoundWave::Parse

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1194 · prototype

```
void USoundWave::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353003)

<a id="sym-1310313"></a>

## USoundWave::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1195 · prototype

```
float USoundWave::GetDuration() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353006)

<a id="sym-1310314"></a>

## USoundWave::GetSubtitlePriority

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1196 · prototype

```
float USoundWave::GetSubtitlePriority() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352952)

<a id="sym-1310315"></a>

## USoundWave::SupportsSubtitles

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1197 · prototype

```
bool USoundWave::SupportsSubtitles() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352953)

<a id="sym-1310316"></a>

## USoundWave::GetSoundWavesWithCookedAnalysisData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1198 · prototype

```
bool USoundWave::GetSoundWavesWithCookedAnalysisData(TArray<USoundWave * > & OutSoundWaves)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353013)

<a id="sym-1310317"></a>

## USoundWave::HasCookedFFTData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1199 · prototype

```
bool USoundWave::HasCookedFFTData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353014)

<a id="sym-1310318"></a>

## USoundWave::HasCookedAmplitudeEnvelopeData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1200 · prototype

```
bool USoundWave::HasCookedAmplitudeEnvelopeData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353015)

<a id="sym-1310319"></a>

## USoundWave::IsProcedurallyGenerated

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1201 · function

```
bool USoundWave::IsProcedurallyGenerated() const
```

AST · строки 1201–1201

```
1201 Возвращает bProcedural
```

<a id="sym-1310320"></a>

## USoundWave::CreateSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1205 · prototype

```
FSoundWaveProxyPtr USoundWave::CreateSoundWaveProxy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353018)

<a id="sym-1310321"></a>

## USoundWave::GetSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1207 · prototype

```
TSharedRef<const FSoundWaveProxy> USoundWave::GetSoundWaveProxy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353017)

<a id="sym-1310322"></a>

## USoundWave::CreateProxyData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1210 · prototype

```
TSharedPtr<Audio::IProxyData> USoundWave::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353019)

Комментарий исходника

```
~Begin IAudioProxyDataFactory Interface.
```

<a id="sym-1310323"></a>

## USoundWave::OnBeginGenerate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1214 · function

```
void USoundWave::OnBeginGenerate()
```

AST · строки 1214–1214

```
1214 Пустое тело функции.
```

<a id="sym-1310324"></a>

## USoundWave::OnEndGenerate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1217 · function

```
void USoundWave::OnEndGenerate()
```

Границы Ctags · строки 1217–1217

```
1217 Пустое тело функции.
```

<a id="sym-1310325"></a>

## USoundWave::OnEndGenerate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1218 · function

```
void USoundWave::OnEndGenerate(ISoundGeneratorPtr Generator)
```

Границы Ctags · строки 1218–1218

```
1218 Пустое тело функции.
```

<a id="sym-1310326"></a>

## USoundWave::AddPlayingSource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1220 · prototype

```
void USoundWave::AddPlayingSource(const FSoundWaveClientPtr & Source)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353020)

<a id="sym-1310327"></a>

## USoundWave::RemovePlayingSource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1221 · prototype

```
void USoundWave::RemovePlayingSource(const FSoundWaveClientPtr & Source)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353021)

<a id="sym-1310328"></a>

## USoundWave::IsGeneratingAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1223 · function

```
bool USoundWave::IsGeneratingAudio() const
```

AST · строки 1223–1230

```
1225 Объявляет — bool bIsGeneratingAudio = false;
1226 Объявляет — UE::TUniqueLock Lock(SourcesPlayingCs);
1227 Записывает в bIsGeneratingAudio значение SourcesPlaying.Num() > 0
1229 Возвращает bIsGeneratingAudio
```

<a id="sym-1310329"></a>

## USoundWave::SetImportedSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1232 · function

```
void USoundWave::SetImportedSampleRate(uint32 InImportedSampleRate)
```

AST · строки 1232–1237

```
1234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1235   Записывает в ImportedSampleRate значение InImportedSampleRate
```

<a id="sym-1310330"></a>

## USoundWave::GetImportedSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1239 · function

```
uint32 USoundWave::GetImportedSampleRate() const
```

AST · строки 1239–1246

```
1241 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1242   Возвращает ImportedSampleRate
1243   Ветка препроцессора — #else
1244     Возвращает 0
```

<a id="sym-1310331"></a>

## USoundWave::SetTimecodeInfo

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1249 · prototype

```
void USoundWave::SetTimecodeInfo(const FSoundWaveTimecodeInfo & InTimecode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352926)

<a id="sym-1310332"></a>

## USoundWave::GetTimecodeInfo

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1250 · prototype

```
TOptional<FSoundWaveTimecodeInfo> USoundWave::GetTimecodeInfo() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352927)

<a id="sym-1310333"></a>

## USoundWave::FixTimeCodeInfo

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1253 · prototype

```
bool USoundWave::FixTimeCodeInfo()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352928)

Комментарий исходника

```
Returns true if the TimecodeInfo needed to be fixed
```

<a id="sym-1310334"></a>

## USoundWave::SetSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1260 · prototype

```
void USoundWave::SetSampleRate(uint32 InSampleRate,const bool bFromDecoders=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352934)

Комментарий исходника

```
Overwrite sample rate. Used for procedural soundwaves, as well as sound waves that are resampled on compress/decompress.
```

<a id="sym-1310335"></a>

## USoundWave::SetNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1265 · prototype

```
void USoundWave::SetNumFrames(uint32 InNumFrames)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352935)

Комментарий исходника

```
Overwrite number of frames. Used for procedural soundwaves, as well as sound waves that are resampled on compress/decompress.
```

<a id="sym-1310336"></a>

## USoundWave::GetNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1270 · prototype

```
uint32 USoundWave::GetNumFrames() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352936)

Комментарий исходника

```
Return the number of frames. (can change after decoders read the headers).
```

<a id="sym-1310337"></a>

## USoundWave::GetResourceSizeForFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1277 · prototype

```
int32 USoundWave::GetResourceSizeForFormat(FName Format)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352929)

Комментарий исходника

```
@param		Format		Format to check

@return		Sum of the size of waves referenced by this cue for the given platform.
```

<a id="sym-1310338"></a>

## USoundWave::FreeResources

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1284 · prototype

```
void USoundWave::FreeResources(bool bStopSoundsUsingThisResource=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352997)

Комментарий исходника

```
Frees up all the resources allocated in this class.
@param bStopSoundsUsingThisResource if false, will leave any playing audio alive.
       This occurs when we force a re-cook of audio while starting to play a sound.
```

<a id="sym-1310339"></a>

## USoundWave::CleanupDecompressor

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1287 · prototype

```
bool USoundWave::CleanupDecompressor(bool bForceCleanup=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352998)

Комментарий исходника

```
Will clean up the decompressor task if the task has finished or force it finish. Returns true if the decompressor is cleaned up.
```

<a id="sym-1310340"></a>

## USoundWave::InitAudioResource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1292 · prototype

```
void USoundWave::InitAudioResource(FByteBulkData & CompressedData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352977)

Комментарий исходника

```
Copy the compressed audio data from the bulk data
```

<a id="sym-1310341"></a>

## USoundWave::InitAudioResource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1300 · prototype

```
bool USoundWave::InitAudioResource(FName Format)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352978)

Комментарий исходника

```
Copy the compressed audio data from derived data cache

@param Format to get the compressed audio in
@return true if the resource has been successfully initialized or it was already initialized.
```

<a id="sym-1310342"></a>

## USoundWave::RemoveAudioResource

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1305 · prototype

```
void USoundWave::RemoveAudioResource()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352979)

Комментарий исходника

```
Remove the compressed audio data associated with the passed in wave
```

<a id="sym-1310343"></a>

## USoundWave::HandleStart

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1310 · prototype

```
FWaveInstance & USoundWave::HandleStart(FActiveSound & ActiveSound,const UPTRINT WaveInstanceHash) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352999)

Комментарий исходника

```
Handle any special requirements when the sound starts (e.g. subtitles)
```

<a id="sym-1310344"></a>

## USoundWave::GeneratePCMData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1318 · function

```
int32 USoundWave::GeneratePCMData(uint8 * PCMData,const int32 SamplesNeeded)
```

AST · строки 1318–1318

```
1318 Вызывает ensure(false)
1318 Возвращает 0
```

<a id="sym-1310345"></a>

## USoundWave::GetGeneratedPCMDataFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1326 · function

```
Audio::EAudioMixerStreamDataFormat::Type USoundWave::GetGeneratedPCMDataFormat() const
```

AST · строки 1326–1326

```
1326 Возвращает Audio::EAudioMixerStreamDataFormat::Int16
```

<a id="sym-1310346"></a>

## USoundWave::GetCompressedDataSize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1335 · function

```
SIZE_T USoundWave::GetCompressedDataSize(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides=GetPlatformCompressionOverridesForCurrentPlatform ())
```

AST · строки 1335–1339

```
1337 Объявляет — FByteBulkData* Data = GetCompressedData(Format, CompressionOverrides);
1338 Возвращает Data ? Data->GetBulkDataSize() : 0
```

<a id="sym-1310347"></a>

## USoundWave::HasCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1341 · prototype

```
bool USoundWave::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform=GetRunningPlatform ()) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352955)

<a id="sym-1310348"></a>

## USoundWave::GetImportedSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1345 · prototype

```
bool USoundWave::GetImportedSoundWaveData(TArray<uint8> & OutRawPCMData,uint32 & OutSampleRate,uint16 & OutNumChannels) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352957)

Комментарий исходника

```
Utility which returns imported PCM data and the parsed header for the file. Returns true if there was data, false if there wasn't.
```

<a id="sym-1310349"></a>

## USoundWave::GetImportedSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1348 · prototype

```
bool USoundWave::GetImportedSoundWaveData(TArray<uint8> & OutRawPCMData,uint32 & OutSampleRate,TArray<EAudioSpeakers> & OutChannelOrder) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352958)

Комментарий исходника

```
Utility which returns imported PCM data and the parsed header for the file. Returns true if there was data, false if there wasn't.
```

<a id="sym-1310350"></a>

## USoundWave::InvalidateSoundWaveIfNeccessary

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1353 · prototype

```
void USoundWave::InvalidateSoundWaveIfNeccessary()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352980)

Комментарий исходника

```
This function can be called before playing or using a SoundWave to check if any cook settings have been modified since this SoundWave was last cooked.
```

<a id="sym-1310351"></a>

## USoundWave::GetPlatformSpecificFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1358 · prototype

```
FName USoundWave::GetPlatformSpecificFormat(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352960)

<a id="sym-1310352"></a>

## USoundWave::FlushAsyncLoadingDataFormats

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1363 · prototype

```
void USoundWave::FlushAsyncLoadingDataFormats()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352966)

Комментарий исходника

```
Removes any in-progress async loading data formats.
```

<a id="sym-1310353"></a>

## USoundWave::FlushAudioRenderingCommands

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1366 · prototype

```
void USoundWave::FlushAudioRenderingCommands() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352967)

Комментарий исходника

```
Waits for audio rendering commands to execute
```

<a id="sym-1310354"></a>

## USoundWave::BakeFFTAnalysis

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1368 · prototype

```
void USoundWave::BakeFFTAnalysis()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352991)

<a id="sym-1310355"></a>

## USoundWave::BakeEnvelopeAnalysis

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1369 · prototype

```
void USoundWave::BakeEnvelopeAnalysis()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352993)

<a id="sym-1310356"></a>

## USoundWave::LogBakedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1377 · prototype

```
void USoundWave::LogBakedData()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352988)

<a id="sym-1310357"></a>

## USoundWave::IsCompressedDataReady

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1380 · prototype

```
bool USoundWave::IsCompressedDataReady(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352962)

Комментарий исходника

```
Returns if an async task for a certain platform has finished.
```

<a id="sym-1310358"></a>

## USoundWave::IsLoadedFromCookedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1382 · prototype

```
bool USoundWave::IsLoadedFromCookedData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352963)

<a id="sym-1310359"></a>

## USoundWave::BeginGetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1385 · prototype

```
void USoundWave::BeginGetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352961)

<a id="sym-1310360"></a>

## USoundWave::GetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1395 · prototype

```
FByteBulkData * USoundWave::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides=GetPlatformCompressionOverridesForCurrentPlatform (),const ITargetPlatform * InTargetPlatform=GetRunningPlatform ())
```

[Разбор связанной реализации](symbols-1353.md#sym-1352964)

Комментарий исходника

```
Gets the compressed data from derived data cache for the specified platform
Warning, the returned pointer isn't valid after we add new formats

@param Format	format of compressed data
@param CompressionOverrides optional platform compression overrides
@return	compressed data, if it could be obtained
```

<a id="sym-1310361"></a>

## USoundWave::InvalidateCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1402 · prototype

```
void USoundWave::InvalidateCompressedData(bool bFreeResources=false,bool bRebuildStreamingChunks=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352965)

Комментарий исходника

```
Change the guid and flush all compressed data
@param bFreeResources if true, will delete any precached compressed data as well.
```

<a id="sym-1310362"></a>

## USoundWave::GetCurveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1405 · function

```
class:UCurveTable * USoundWave::GetCurveData() const
```

AST · строки 1405–1405

```
1405 Возвращает Curves
```

<a id="sym-1310363"></a>

## USoundWave::HasStreamingChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1408 · prototype

```
bool USoundWave::HasStreamingChunks() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352969)

Комментарий исходника

```
This function returns true if there are streamable chunks in this asset.
```

<a id="sym-1310364"></a>

## USoundWave::GetInternalCurveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1414 · function

```
class:UCurveTable * USoundWave::GetInternalCurveData() const
```

AST · строки 1414–1414

```
1414 Возвращает InternalCurves
```

<a id="sym-1310365"></a>

## USoundWave::HasInternalCurves

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1417 · function

```
bool USoundWave::HasInternalCurves() const
```

Результат определяет оператор != для левого операнда InternalCurves и правого операнда nullptr.

AST · строки 1417–1417

```
1417 Возвращает InternalCurves != nullptr
```

<a id="sym-1310366"></a>

## USoundWave::SetCurveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1420 · function

```
void USoundWave::SetCurveData(UCurveTable * InCurves)
```

Выполняет присваивание Curves из InCurves. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1420–1420

```
1420 Записывает в Curves значение InCurves
```

<a id="sym-1310367"></a>

## USoundWave::SetInternalCurveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1423 · function

```
void USoundWave::SetInternalCurveData(UCurveTable * InCurves)
```

Выполняет присваивание InternalCurves из InCurves. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1423–1423

```
1423 Записывает в InternalCurves значение InCurves
```

<a id="sym-1310368"></a>

## USoundWave::GetCurvePropertyName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1426 · function

```
FName USoundWave::GetCurvePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USoundWave, Curves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1426

```
1426 Возвращает GET_MEMBER_NAME_CHECKED(USoundWave, Curves)
```

<a id="sym-1310369"></a>

## USoundWave::IsStreaming

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1431 · prototype

```
bool USoundWave::IsStreaming(const TCHAR * PlatformName=nullptr) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353007)

<a id="sym-1310370"></a>

## USoundWave::IsStreaming

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1432 · prototype

```
bool USoundWave::IsStreaming(const FPlatformAudioCookOverrides & Overrides) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353008)

<a id="sym-1310371"></a>

## USoundWave::IsSeekable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1438 · prototype

```
bool USoundWave::IsSeekable() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353012)

Комментарий исходника

```
Queries if Seeking is supported by the Decoder for this Wave.
@return true if Seeking is supported, false otherwise.
```

<a id="sym-1310372"></a>

## USoundWave::ShouldUseStreamCaching

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1443 · prototype

```
bool USoundWave::ShouldUseStreamCaching() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353009)

Комментарий исходника

```
Checks whether we should use the load on demand cache.
```

<a id="sym-1310373"></a>

## USoundWave::GetZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1448 · prototype

```
TArrayView<const uint8> USoundWave::GetZerothChunk(bool bForImmediatePlayback=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353010)

Комментарий исходника

```
This returns the initial chunk of compressed data for streaming data sources.
```

<a id="sym-1310374"></a>

## USoundWave::UpdatePlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1453 · prototype

```
void USoundWave::UpdatePlatformData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353022)

Комментарий исходника

```
Attempts to update the cached platform data after any changes that might affect it
```

<a id="sym-1310375"></a>

## USoundWave::CleanupCachedRunningPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1455 · prototype

```
void USoundWave::CleanupCachedRunningPlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317402)

<a id="sym-1310376"></a>

## USoundWave::SerializeCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1460 · prototype

```
void USoundWave::SerializeCookedPlatformData(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317403)

Комментарий исходника

```
Serializes cooked platform data.
```

<a id="sym-1310377"></a>

## USoundWave::GetSampleRateForCurrentPlatform

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1465 · prototype

```
float USoundWave::GetSampleRateForCurrentPlatform() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353023)

Комментарий исходника

```
Returns a sample rate if there is a specific sample rate override for this platform, -1.0 otherwise.
```

<a id="sym-1310378"></a>

## USoundWave::GetPlatformCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1470 · prototype

```
const FPlatformAudioCookOverrides * USoundWave::GetPlatformCompressionOverridesForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352956)

Комментарий исходника

```
Return the platform compression overrides set for the current platform.
```

<a id="sym-1310379"></a>

## USoundWave::GetSampleRateForCompressionOverrides

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1475 · prototype

```
float USoundWave::GetSampleRateForCompressionOverrides(const FPlatformAudioCookOverrides * CompressionOverrides) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353024)

Комментарий исходника

```
Returns a sample rate if there is a specific sample rate override for this platform, -1.0 otherwise.
```

<a id="sym-1310380"></a>

## USoundWave::SetError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1477 · prototype

```
void USoundWave::SetError(const TCHAR * InErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353099)

<a id="sym-1310381"></a>

## USoundWave::ResetError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1478 · prototype

```
void USoundWave::ResetError()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353100)

<a id="sym-1310382"></a>

## USoundWave::HasError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1479 · prototype

```
bool USoundWave::HasError() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353101)

<a id="sym-1310383"></a>

## USoundWave::GetOwnerLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1490 · prototype

```
ISoundWaveLoadingBehaviorUtil::FClassData USoundWave::GetOwnerLoadingBehavior(const ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352983)

Комментарий исходника

```
Used to determine the loading behavior that's applied by the owner of this wave. Will determine
the most appropriate loading behavior if there are multiple owners. If there is no owner "Unintialized"
will be returned. The results are cached in TMap below.
```

<a id="sym-1310384"></a>

## USoundWave::GetCuePointsScaledForSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1503 · prototype

```
TArray<FSoundWaveCuePoint> USoundWave::GetCuePointsScaledForSampleRate(const float InSampleRate) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352984)

Комментарий исходника

```
Returns this SoundWave's CuePoints array with the frame values scaled by
InSampleRate / ImportedSampleRate to account for resampling of the sound wave source data.
If no resampling is necessary, returns the CuePoints as-is.

@param InSampleRate	The sample rate the SoundWave 
@return CuePoints array scaled if resampling occurred
```

<a id="sym-1310385"></a>

## USoundWave::ScaleCuePointsForSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1513 · prototype

```
void USoundWave::ScaleCuePointsForSampleRate(const float InSampleRate,TArray<FSoundWaveCuePoint> & InOutCuePoints) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352985)

Комментарий исходника

```
Modifies the InOutCuePoints array with the frame values scaled by
InSampleRate / ImportedSampleRate to account for resampling of the sound wave source data.
Does not modify InOutCuePoints if no resampling is necessary

@param InSampleRate	The sample rate the SoundWave
@param InOutCuePoints	The CuePoints array to re-scale
```

<a id="sym-1310386"></a>

## USoundWave::GetSampleRateForTargetPlatform

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1518 · prototype

```
float USoundWave::GetSampleRateForTargetPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352986)

Комментарий исходника

```
Returns a sample rate if there is a specific sample rate override for this platform, -1.0 otherwise.
```

<a id="sym-1310387"></a>

## USoundWave::GetSizeOfFirstAudioChunkInSeconds

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1520 · prototype

```
float USoundWave::GetSizeOfFirstAudioChunkInSeconds(const ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352987)

<a id="sym-1310388"></a>

## USoundWave::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1525 · prototype

```
void USoundWave::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317406)

Комментарий исходника

```
Begins caching platform data in the background for the platform requested
```

<a id="sym-1310389"></a>

## USoundWave::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1527 · prototype

```
bool USoundWave::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317407)

<a id="sym-1310390"></a>

## USoundWave::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1533 · prototype

```
void USoundWave::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317408)

Комментарий исходника

```
Clear all the cached cooked platform data which we have accumulated with BeginCacheForCookedPlatformData calls
The data can still be cached again using BeginCacheForCookedPlatformData again
```

<a id="sym-1310391"></a>

## USoundWave::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1535 · prototype

```
void USoundWave::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317409)

<a id="sym-1310392"></a>

## USoundWave::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1537 · prototype

```
void USoundWave::WillNeverCacheCookedPlatformDataAgain()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317410)

<a id="sym-1310393"></a>

## USoundWave::GetRedrawThumbnail

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1539 · prototype

```
bool USoundWave::GetRedrawThumbnail() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353050)

<a id="sym-1310394"></a>

## USoundWave::SetRedrawThumbnail

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1540 · prototype

```
void USoundWave::SetRedrawThumbnail(bool bInRedraw)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353051)

<a id="sym-1310395"></a>

## USoundWave::CanVisualizeAsset

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1541 · prototype

```
bool USoundWave::CanVisualizeAsset() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353052)

<a id="sym-1310396"></a>

## USoundWave::CachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1548 · prototype

```
void USoundWave::CachePlatformData(bool bAsyncCache=false)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317404)

Комментарий исходника

```
Caches platform data for the sound.
```

<a id="sym-1310397"></a>

## USoundWave::BeginCachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1553 · prototype

```
void USoundWave::BeginCachePlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317405)

Комментарий исходника

```
Begins caching platform data in the background.
```

<a id="sym-1310398"></a>

## USoundWave::FinishCachePlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1558 · prototype

```
void USoundWave::FinishCachePlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317411)

Комментарий исходника

```
Blocks on async cache tasks and prepares platform data for use.
```

<a id="sym-1310399"></a>

## USoundWave::ForceRebuildPlatformData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1563 · prototype

```
void USoundWave::ForceRebuildPlatformData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317412)

Комментарий исходника

```
Forces platform data to be rebuilt.
```

<a id="sym-1310400"></a>

## USoundWave::GetChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1571 · prototype

```
bool USoundWave::GetChunkData(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353025)

Комментарий исходника

```
Get Chunk data for a specified chunk index.
@param ChunkIndex	The Chunk index to cache.
@param OutChunkData	Address of pointer that will store data.
```

<a id="sym-1310401"></a>

## USoundWave::SetPrecacheState

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1573 · function

```
void USoundWave::SetPrecacheState(ESoundWavePrecacheState InState)
```

AST · строки 1573–1576

```
1575 Вызывает PrecacheState.Set((int32)InState)
```

<a id="sym-1310402"></a>

## USoundWave::GetPrecacheState

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1578 · function

```
ESoundWavePrecacheState USoundWave::GetPrecacheState() const
```

AST · строки 1578–1581

```
1580 Возвращает (ESoundWavePrecacheState)PrecacheState.GetValue()
```

<a id="sym-1310403"></a>

## USoundWave::OverrideWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1585 · prototype

```
UE_EXPERIMENTAL (5.8,"May be altered or removed")void USoundWave::OverrideWaveData(int32 InNumChannels,int32 InNumFrames,int32 InSampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310404"></a>

## FSoundWaveData::UE_NONCOPYABLE

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1596 · prototype

```
FSoundWaveData::UE_NONCOPYABLE(FSoundWaveData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1310405"></a>

## FSoundWaveData::FSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1598 · function

```
FSoundWaveData::FSoundWaveData()
```

AST · строки 1598–1611

```
1599 Инициализирует — : bIsLooping(0) , bIsTemplate(0) , bIsStreaming(0) , bIsSeekable(0) , bShouldUseStreamCaching(0) , bLoadingBehaviorOverridden(0) , bHasError(0) , bHasSubtitleAssetUserData(0) #if WITH_EDITOR , bLoadedFromCookedData(0)
1610 Пустое тело функции.
```

<a id="sym-1310406"></a>

## FSoundWaveData::FSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1613 · prototype

```
FSoundWaveData::FSoundWaveData(const USoundWave & InWave)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352876)

<a id="sym-1310407"></a>

## FSoundWaveData::~FSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1616 · prototype

```
FSoundWaveData::~FSoundWaveData()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352877)

Комментарий исходника

```
dtor
```

<a id="sym-1310408"></a>

## FSoundWaveData::InitializeDataFromSoundWave

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1619 · prototype

```
void FSoundWaveData::InitializeDataFromSoundWave(const USoundWave & InWave)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352879)

Комментарий исходника

```
non-const arg for internal call to FAudioDevice::GetRuntimeFormat
```

<a id="sym-1310409"></a>

## FSoundWaveData::OverrideRuntimeFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1621 · prototype

```
void FSoundWaveData::OverrideRuntimeFormat(const FName & InRuntimeFormat)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352880)

<a id="sym-1310410"></a>

## FSoundWaveData::GetGUID

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1623 · function

```
const FGuid & FSoundWaveData::GetGUID() const
```

Границы Ctags · строки 1623–1623

```
1623 Возвращает WaveGuid
```

<a id="sym-1310411"></a>

## FSoundWaveData::GetFName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1624 · function

```
const FName & FSoundWaveData::GetFName() const
```

Границы Ctags · строки 1624–1624

```
1624 Возвращает NameCached
```

<a id="sym-1310412"></a>

## FSoundWaveData::GetPackageName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1625 · function

```
const FName & FSoundWaveData::GetPackageName() const
```

Границы Ctags · строки 1625–1625

```
1625 Возвращает PackageNameCached
```

<a id="sym-1310413"></a>

## FSoundWaveData::GetRuntimeFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1626 · function

```
const FName & FSoundWaveData::GetRuntimeFormat() const
```

Границы Ctags · строки 1626–1626

```
1626 Возвращает RuntimeFormat
```

<a id="sym-1310414"></a>

## FSoundWaveData::GetFObjectKey

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1627 · function

```
const FObjectKey & FSoundWaveData::GetFObjectKey() const
```

Границы Ctags · строки 1627–1627

```
1627 Возвращает SoundWaveKeyCached
```

<a id="sym-1310415"></a>

## FSoundWaveData::GetSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1629 · function

```
float FSoundWaveData::GetSampleRate() const
```

AST · строки 1629–1629

```
1629 Возвращает SampleRate
```

<a id="sym-1310416"></a>

## FSoundWaveData::GetNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1630 · function

```
uint32 FSoundWaveData::GetNumChannels() const
```

AST · строки 1630–1630

```
1630 Возвращает NumChannels
```

<a id="sym-1310417"></a>

## FSoundWaveData::GetCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1631 · function

```
const TArray<FSoundWaveCuePoint> & FSoundWaveData::GetCuePoints() const
```

Границы Ctags · строки 1631–1631

```
1631 Возвращает CuePoints
```

<a id="sym-1310418"></a>

## FSoundWaveData::GetLoopRegions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1632 · function

```
const TArray<FSoundWaveCuePoint> & FSoundWaveData::GetLoopRegions() const
```

Границы Ctags · строки 1632–1632

```
1632 Возвращает LoopRegions
```

<a id="sym-1310419"></a>

## FSoundWaveData::SetAllCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1633 · prototype

```
void FSoundWaveData::SetAllCuePoints(const TArray<FSoundWaveCuePoint> & InCuePoints)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352885)

<a id="sym-1310420"></a>

## FSoundWaveData::GetNumChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1635 · prototype

```
uint32 FSoundWaveData::GetNumChunks() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352883)

<a id="sym-1310421"></a>

## FSoundWaveData::GetSizeOfChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1636 · prototype

```
uint32 FSoundWaveData::GetSizeOfChunk(uint32 ChunkIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352886)

<a id="sym-1310422"></a>

## FSoundWaveData::GetNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1637 · function

```
int32 FSoundWaveData::GetNumFrames() const
```

AST · строки 1637–1637

```
1637 Возвращает NumFrames
```

<a id="sym-1310423"></a>

## FSoundWaveData::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1638 · function

```
float FSoundWaveData::GetDuration() const
```

AST · строки 1638–1638

```
1638 Возвращает Duration
```

<a id="sym-1310424"></a>

## FSoundWaveData::ReleaseCompressedAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1640 · prototype

```
void FSoundWaveData::ReleaseCompressedAudio() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352887)

<a id="sym-1310425"></a>

## FSoundWaveData::GetCuePointsAndLoopRegions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1642 · prototype

```
const TArray<FSoundWaveCuePoint> FSoundWaveData::GetCuePointsAndLoopRegions() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352888)

<a id="sym-1310426"></a>

## FSoundWaveData::GetZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1643 · prototype

```
TArrayView<const uint8> FSoundWaveData::GetZerothChunk(bool bForImmediatePlayback=false) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352889)

<a id="sym-1310427"></a>

## FSoundWaveData::SetError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1645 · prototype

```
void FSoundWaveData::SetError(const TCHAR * InErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352892)

<a id="sym-1310428"></a>

## FSoundWaveData::HasError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1646 · prototype

```
bool FSoundWaveData::HasError() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352893)

<a id="sym-1310429"></a>

## FSoundWaveData::ResetError

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1647 · prototype

```
bool FSoundWaveData::ResetError()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352894)

<a id="sym-1310430"></a>

## FSoundWaveData::IsStreaming

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1649 · function

```
bool FSoundWaveData::IsStreaming() const
```

AST · строки 1649–1649

```
1649 Возвращает bIsStreaming
```

<a id="sym-1310431"></a>

## FSoundWaveData::GetSoundCompressionType

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1650 · function

```
ESoundAssetCompressionType FSoundWaveData::GetSoundCompressionType() const
```

AST · строки 1650–1650

```
1650 Возвращает SoundAssetCompressionType
```

<a id="sym-1310432"></a>

## FSoundWaveData::IsLooping

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1651 · function

```
bool FSoundWaveData::IsLooping() const
```

AST · строки 1651–1651

```
1651 Возвращает bIsLooping
```

<a id="sym-1310433"></a>

## FSoundWaveData::ShouldUseStreamCaching

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1652 · function

```
bool FSoundWaveData::ShouldUseStreamCaching() const
```

AST · строки 1652–1652

```
1652 Возвращает bShouldUseStreamCaching
```

<a id="sym-1310434"></a>

## FSoundWaveData::IsSeekable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1653 · function

```
bool FSoundWaveData::IsSeekable() const
```

AST · строки 1653–1653

```
1653 Возвращает bIsSeekable
```

<a id="sym-1310435"></a>

## FSoundWaveData::IsRetainingAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1654 · function

```
bool FSoundWaveData::IsRetainingAudio() const
```

Возвращает результат FirstChunk.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1654–1654

```
1654 Возвращает FirstChunk.IsValid()
```

<a id="sym-1310436"></a>

## FSoundWaveData::WasLoadingBehaviorOverridden

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1655 · function

```
bool FSoundWaveData::WasLoadingBehaviorOverridden() const
```

AST · строки 1655–1655

```
1655 Возвращает bLoadingBehaviorOverridden
```

<a id="sym-1310437"></a>

## FSoundWaveData::GetLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1656 · function

```
ESoundWaveLoadingBehavior FSoundWaveData::GetLoadingBehavior() const
```

AST · строки 1656–1656

```
1656 Возвращает LoadingBehavior
```

<a id="sym-1310438"></a>

## FSoundWaveData::IsTemplate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1658 · function

```
bool FSoundWaveData::IsTemplate() const
```

AST · строки 1658–1658

```
1658 Возвращает bIsTemplate
```

<a id="sym-1310439"></a>

## FSoundWaveData::HasSubtitleAssetUserData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1659 · function

```
bool FSoundWaveData::HasSubtitleAssetUserData() const
```

AST · строки 1659–1659

```
1659 Возвращает bHasSubtitleAssetUserData
```

<a id="sym-1310440"></a>

## FSoundWaveData::HasCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1661 · prototype

```
bool FSoundWaveData::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform=USoundWave::GetRunningPlatform ()) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352891)

<a id="sym-1310441"></a>

## FSoundWaveData::GetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1662 · prototype

```
FByteBulkData * FSoundWaveData::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides=USoundWave::GetPlatformCompressionOverridesForCurrentPlatform ()) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352895)

<a id="sym-1310442"></a>

## FSoundWaveData::GetChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1664 · prototype

```
bool FSoundWaveData::GetChunkData(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded=false) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352896)

<a id="sym-1310443"></a>

## FSoundWaveData::IsZerothChunkDataLoaded

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1666 · prototype

```
bool FSoundWaveData::IsZerothChunkDataLoaded() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352897)

<a id="sym-1310444"></a>

## FSoundWaveData::GetZerothChunkDataView

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1667 · prototype

```
const TArrayView<uint8> FSoundWaveData::GetZerothChunkDataView() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352899)

<a id="sym-1310445"></a>

## FSoundWaveData::HasChunkSeekTable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1669 · prototype

```
bool FSoundWaveData::HasChunkSeekTable(int32 InChunkIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352900)

<a id="sym-1310446"></a>

## FSoundWaveData::FindChunkIndexForSeeking

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1670 · prototype

```
int32 FSoundWaveData::FindChunkIndexForSeeking(uint32 InTimeInAudioFrames) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352901)

<a id="sym-1310447"></a>

## FSoundWaveData::LoadZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1676 · prototype

```
bool FSoundWaveData::LoadZerothChunk() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352902)

Комментарий исходника

```
Returns true if the zeroth chunk is loaded, or attempts to load it if not already loaded,
returning true if the load was successful. Can return false if either an error was encountered
in attempting to load the chunk or if stream caching is not enabled for the given sound.
(const because this call is used to lazy-init zeroth chunk in GetZerothChunkData())
```

<a id="sym-1310448"></a>

## FSoundWaveData::GetCurrentChunkRevision

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1679 · prototype

```
int32 FSoundWaveData::GetCurrentChunkRevision() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352903)

<a id="sym-1310449"></a>

## FSoundWaveData::GetChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1682 · prototype

```
FStreamedAudioChunk & FSoundWaveData::GetChunk(uint32 ChunkIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352904)

<a id="sym-1310450"></a>

## FSoundWaveData::GetChunkFromDDC

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1683 · prototype

```
int32 FSoundWaveData::GetChunkFromDDC(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352905)

<a id="sym-1310451"></a>

## FSoundWaveData::GetDerivedDataKey

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1686 · prototype

```
FString FSoundWaveData::GetDerivedDataKey() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352906)

<a id="sym-1310452"></a>

## FSoundWaveData::GetSizeOfFirstAudioChunkInSeconds

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1687 · function

```
FPerPlatformFloat FSoundWaveData::GetSizeOfFirstAudioChunkInSeconds() const
```

AST · строки 1687–1687

```
1687 Возвращает SizeOfFirstAudioChunkInSeconds
```

<a id="sym-1310453"></a>

## FSoundWaveData::GetResourceSize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1690 · function

```
int32 FSoundWaveData::GetResourceSize() const
```

AST · строки 1690–1690

```
1690 Возвращает ResourceSize
```

<a id="sym-1310454"></a>

## FSoundWaveData::GetResourceData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1691 · function

```
const uint8 * FSoundWaveData::GetResourceData() const
```

AST · строки 1691–1691

```
1691 Возвращает ResourceData.GetView().GetData()
```

<a id="sym-1310455"></a>

## FSoundWaveData::GetNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1692 · function

```
uint32 FSoundWaveData::GetNumChannels()
```

AST · строки 1692–1692

```
1692 Возвращает NumChannels
```

<a id="sym-1310456"></a>

## FSoundWaveData::SetSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1694 · function

```
void FSoundWaveData::SetSampleRate(const int32 InSampleRate)
```

AST · строки 1694–1694

```
1694 Записывает в SampleRate значение static_cast<float>(InSampleRate)
```

<a id="sym-1310457"></a>

## FSoundWaveData::SetNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1695 · function

```
void FSoundWaveData::SetNumFrames(const int32 InNumFrames)
```

Выполняет присваивание NumFrames из InNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1695–1695

```
1695 Записывает в NumFrames значение InNumFrames
```

<a id="sym-1310458"></a>

## FSoundWaveData::DiscardZerothChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1698 · prototype

```
void FSoundWaveData::DiscardZerothChunkData()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352884)

<a id="sym-1310459"></a>

## FSoundWaveData::FindRuntimeFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1700 · prototype

```
FName FSoundWaveData::FindRuntimeFormat(const USoundWave &) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352882)

<a id="sym-1310460"></a>

## FSoundWaveData::CacheRuntimeFormatDependentState

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1707 · prototype

```
void FSoundWaveData::CacheRuntimeFormatDependentState(const FName InFormatName)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352878)

Комментарий исходника

```
Cache state that depends on the RuntimeFormat, like things that are dependent on
the decoder implementation on this platform.
@param InFormatName Factory Name of the Formats Decoder "ADPCM" etc.
```

<a id="sym-1310461"></a>

## FSoundWaveData::GetZerothChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1717 · prototype

```
FBulkDataBuffer<uint8> & FSoundWaveData::GetZerothChunkData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352898)

Комментарий исходника

```
Accessor to get the zeroth chunk which might perform additional work in editor to handle async tasks.
```

<a id="sym-1310462"></a>

## FSoundWaveProxy::IMPL_AUDIOPROXY_CLASS

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1795 · prototype

```
FSoundWaveProxy::IMPL_AUDIOPROXY_CLASS(FSoundWaveProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-1310463"></a>

## FSoundWaveProxy::FSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1797 · prototype

```
FSoundWaveProxy::FSoundWaveProxy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353054)

<a id="sym-1310464"></a>

## FSoundWaveProxy::FSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1799 · prototype

```
FSoundWaveProxy::FSoundWaveProxy(USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353055)

<a id="sym-1310465"></a>

## FSoundWaveProxy::~FSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1801 · prototype

```
FSoundWaveProxy::~FSoundWaveProxy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353057)

<a id="sym-1310466"></a>

## FSoundWaveProxy::CreateNonUpdatingCopy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1803 · prototype

```
TSharedRef<FSoundWaveProxy> FSoundWaveProxy::CreateNonUpdatingCopy(const TSharedRef<const FSoundWaveProxy> & Other)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353058)

<a id="sym-1310467"></a>

## FSoundWaveProxy::CreateNonUpdatingCopy

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1804 · prototype

```
TSharedRef<const FSoundWaveProxy> FSoundWaveProxy::CreateNonUpdatingCopy(const TSharedRef<const FSoundWaveData> & Other)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353059)

<a id="sym-1310468"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1806 · function

```
uint32 GetTypeHash(const FSoundWaveProxy & InProxy)
```

AST · строки 1806–1809

```
1808 Возвращает InProxy.TypeHash
```

<a id="sym-1310469"></a>

## FSoundWaveProxy::GetZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1814 · prototype

```
TArrayView<const uint8> FSoundWaveProxy::GetZerothChunk(const FSoundWaveProxyPtr & SoundWaveProxy,bool bForImmediatePlayback=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353097)

<a id="sym-1310470"></a>

## FSoundWaveProxy::GetCuePointsAndLoopRegions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1816 · prototype

```
const TArray<FSoundWaveCuePoint> FSoundWaveProxy::GetCuePointsAndLoopRegions() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353096)

<a id="sym-1310471"></a>

## FSoundWaveProxy::ReleaseCompressedAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1818 · prototype

```
void FSoundWaveProxy::ReleaseCompressedAudio()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353069)

<a id="sym-1310472"></a>

## FSoundWaveProxy::LoadZerothChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1824 · prototype

```
bool FSoundWaveProxy::LoadZerothChunk()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353070)

Комментарий исходника

```
Returns true if the zeroth chunk is loaded, or attempts to load it if not already loaded,
returning true if the load was successful. Can return false if either an error was encountered
in attempting to load the chunk or if stream caching is not enabled for the given sound
```

<a id="sym-1310473"></a>

## FSoundWaveProxy::GetChunkData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1826 · prototype

```
bool FSoundWaveProxy::GetChunkData(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353071)

<a id="sym-1310474"></a>

## FSoundWaveProxy::GetFName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1830 · prototype

```
const FName & FSoundWaveProxy::GetFName() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353072)

Комментарий исходника

```
Getters
```

<a id="sym-1310475"></a>

## FSoundWaveProxy::GetPackageName

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1832 · prototype

```
const FName & FSoundWaveProxy::GetPackageName() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353073)

<a id="sym-1310476"></a>

## FSoundWaveProxy::GetRuntimeFormat

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1834 · prototype

```
const FName & FSoundWaveProxy::GetRuntimeFormat() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353074)

<a id="sym-1310477"></a>

## FSoundWaveProxy::GetFObjectKey

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1836 · prototype

```
const FObjectKey & FSoundWaveProxy::GetFObjectKey() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353075)

<a id="sym-1310478"></a>

## FSoundWaveProxy::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1839 · prototype

```
float FSoundWaveProxy::GetDuration() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353076)

<a id="sym-1310479"></a>

## FSoundWaveProxy::GetSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1841 · prototype

```
float FSoundWaveProxy::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353077)

<a id="sym-1310480"></a>

## FSoundWaveProxy::GetNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1844 · prototype

```
int32 FSoundWaveProxy::GetNumFrames() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353078)

<a id="sym-1310481"></a>

## FSoundWaveProxy::GetNumChunks

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1846 · prototype

```
uint32 FSoundWaveProxy::GetNumChunks() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353079)

<a id="sym-1310482"></a>

## FSoundWaveProxy::GetNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1848 · prototype

```
uint32 FSoundWaveProxy::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353080)

<a id="sym-1310483"></a>

## FSoundWaveProxy::GetSizeOfChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1850 · prototype

```
uint32 FSoundWaveProxy::GetSizeOfChunk(uint32 ChunkIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353081)

<a id="sym-1310484"></a>

## FSoundWaveProxy::GetCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1852 · prototype

```
const TArray<FSoundWaveCuePoint> & FSoundWaveProxy::GetCuePoints() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353082)

<a id="sym-1310485"></a>

## FSoundWaveProxy::GetLoopRegions

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1854 · prototype

```
const TArray<FSoundWaveCuePoint> & FSoundWaveProxy::GetLoopRegions() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353083)

<a id="sym-1310486"></a>

## FSoundWaveProxy::IsLooping

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1857 · prototype

```
bool FSoundWaveProxy::IsLooping() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353084)

<a id="sym-1310487"></a>

## FSoundWaveProxy::IsTemplate

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1859 · prototype

```
bool FSoundWaveProxy::IsTemplate() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353085)

<a id="sym-1310488"></a>

## FSoundWaveProxy::IsStreaming

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1861 · prototype

```
bool FSoundWaveProxy::IsStreaming() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353086)

<a id="sym-1310489"></a>

## FSoundWaveProxy::IsRetainingAudio

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1863 · prototype

```
bool FSoundWaveProxy::IsRetainingAudio() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353087)

<a id="sym-1310490"></a>

## FSoundWaveProxy::ShouldUseStreamCaching

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1865 · prototype

```
bool FSoundWaveProxy::ShouldUseStreamCaching() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353088)

<a id="sym-1310491"></a>

## FSoundWaveProxy::IsSeekable

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1867 · prototype

```
bool FSoundWaveProxy::IsSeekable() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353089)

<a id="sym-1310492"></a>

## FSoundWaveProxy::IsZerothChunkDataLoaded

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1869 · prototype

```
bool FSoundWaveProxy::IsZerothChunkDataLoaded() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353090)

<a id="sym-1310493"></a>

## FSoundWaveProxy::WasLoadingBehaviorOverridden

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1871 · prototype

```
bool FSoundWaveProxy::WasLoadingBehaviorOverridden() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353091)

<a id="sym-1310494"></a>

## FSoundWaveProxy::HasCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1873 · prototype

```
bool FSoundWaveProxy::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform=USoundWave::GetRunningPlatform ()) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353092)

<a id="sym-1310495"></a>

## FSoundWaveProxy::GetLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1876 · prototype

```
ESoundWaveLoadingBehavior FSoundWaveProxy::GetLoadingBehavior() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353093)

<a id="sym-1310496"></a>

## FSoundWaveProxy::GetZerothChunkDataView

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1879 · prototype

```
const TArrayView<uint8> FSoundWaveProxy::GetZerothChunkDataView() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353094)

<a id="sym-1310497"></a>

## FSoundWaveProxy::GetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1882 · prototype

```
FByteBulkData * FSoundWaveProxy::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides=USoundWave::GetPlatformCompressionOverridesForCurrentPlatform ())
```

[Разбор связанной реализации](symbols-1354.md#sym-1353095)

<a id="sym-1310498"></a>

## FSoundWaveProxy::GetCurrentChunkRevision

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1886 · prototype

```
int32 FSoundWaveProxy::GetCurrentChunkRevision() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353063)

<a id="sym-1310499"></a>

## FSoundWaveProxy::GetChunk

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1890 · prototype

```
FStreamedAudioChunk & FSoundWaveProxy::GetChunk(uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353064)

<a id="sym-1310500"></a>

## FSoundWaveProxy::GetChunkFromDDC

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1892 · prototype

```
int32 FSoundWaveProxy::GetChunkFromDDC(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353065)

<a id="sym-1310501"></a>

## FSoundWaveProxy::GetDerivedDataKey

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1896 · prototype

```
FString FSoundWaveProxy::GetDerivedDataKey() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353066)

<a id="sym-1310502"></a>

## FSoundWaveProxy::GetResourceSize

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1900 · prototype

```
int32 FSoundWaveProxy::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353067)

<a id="sym-1310503"></a>

## FSoundWaveProxy::GetResourceData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1903 · prototype

```
const uint8 * FSoundWaveProxy::GetResourceData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353068)

<a id="sym-1310504"></a>

## FSoundWaveProxy::GetSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1906 · function

```
TSharedPtr<FSoundWaveData> FSoundWaveProxy::GetSoundWaveData() const
```

AST · строки 1906–1909

```
1908 Возвращает ConstCastSharedRef<FSoundWaveData>(PublishedSoundWaveData).ToSharedPtr()
```

<a id="sym-1310505"></a>

## FSoundWaveProxy::GetSoundWaveDataRef

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1911 · prototype

```
TSharedRef<const FSoundWaveData> FSoundWaveProxy::GetSoundWaveDataRef() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353060)

<a id="sym-1310506"></a>

## FSoundWaveProxy::IsLatestData

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1914 · prototype

```
bool FSoundWaveProxy::IsLatestData(const FSoundWaveData * InData) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353061)

<a id="sym-1310507"></a>

## FSoundWaveProxy::InitializeFromWave

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1919 · prototype

```
void FSoundWaveProxy::InitializeFromWave(USoundWave & InWave)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353056)

<a id="sym-1310508"></a>

## FSoundWaveProxy::Publish

Source/Runtime/Engine/Classes/Sound/SoundWave.h, строка 1922 · prototype

```
void FSoundWaveProxy::Publish(const TSharedRef<FSoundWaveData> & InNewData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353062)

<a id="sym-1310509"></a>

## EnumToString

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 31 · function

```
const TCHAR * EnumToString(const ESoundWaveLoadingBehavior InCurrentState)
```

AST с фрагментами · строки 31–38

```
33 Выбор ветви — switch(InCurrentState)
35   Вызывает FOREACH_ENUM_ESOUNDWAVELOADINGBEHAVIOR(CASE_ENUM_TO_TEXT)
37 Возвращает TEXT("Unknown")
```

<a id="sym-1310510"></a>

## UE::SoundWaveLoadingUtil::Private::HashSoundWaveLoadingBehaviorDependenciesForCook

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 61 · prototype

```
void UE::SoundWaveLoadingUtil::Private::HashSoundWaveLoadingBehaviorDependenciesForCook(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

[Разбор связанной реализации](symbols-1311.md#sym-1310520)

<a id="sym-1310511"></a>

## FSoundWaveLoadingBehaviorUtil::FSoundWaveLoadingBehaviorUtil

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 67 · function

```
FSoundWaveLoadingBehaviorUtil::FSoundWaveLoadingBehaviorUtil()
```

AST · строки 67–74

```
68 Инициализирует — : AssetRegistry(FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get())
70 Если (SoundWaveLoadingBehaviorUtil_CacheAllOnStartup)
72   Вызывает CacheAllClassLoadingBehaviors()
```

<a id="sym-1310512"></a>

## FSoundWaveLoadingBehaviorUtil::~FSoundWaveLoadingBehaviorUtil

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 75 · prototype

```
FSoundWaveLoadingBehaviorUtil::~FSoundWaveLoadingBehaviorUtil()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310513"></a>

## FSoundWaveLoadingBehaviorUtil::FAnnotatedClassData::FAnnotatedClassData

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 81 · function

```
FSoundWaveLoadingBehaviorUtil::FAnnotatedClassData::FAnnotatedClassData(USoundClass * InSoundClass)
```

AST · строки 81–85

```
82 Инициализирует — : BaseData(InSoundClass)
84 Вызывает ClassHierarchy.Add(FName(InSoundClass->GetPackage()->GetFName()))
```

<a id="sym-1310514"></a>

## FSoundWaveLoadingBehaviorUtil::CacheAllClassLoadingBehaviors

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 90 · function

```
void FSoundWaveLoadingBehaviorUtil::CacheAllClassLoadingBehaviors()
```

AST · строки 90–105

```
92 Объявляет — const bool bAssetRegistryInStartup = AssetRegistry.IsSearchAsync() && AssetRegistry.IsLoadingAssets();
93 Если (!ensureMsgf(!bAssetRegistryInStartup,TEXT("Function must not be called until after cook has started and waited on the AssetRegistry already.")))
95   Вызывает AssetRegistry.WaitForCompletion()
98 Объявляет — TArray<FAssetData> SoundClasses;
99 Вызывает AssetRegistry.GetAssetsByClass(USoundClass::StaticClass()->GetClassPathName(), SoundClasses, true)
101 Перебор — for (const FAssetData& i : SoundClasses)
103   Вызывает LoadAndCacheClass(i)
```

<a id="sym-1310515"></a>

## FSoundWaveLoadingBehaviorUtil::WalkClassHierarchy

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 107 · function

```
FAnnotatedClassData FSoundWaveLoadingBehaviorUtil::WalkClassHierarchy(USoundClass * InClass) const
```

AST · строки 107–127

```
109 Объявляет — FAnnotatedClassData Behavior(InClass);
110 Цикл с условием — while (InClass->ParentClass && InClass->Properties.LoadingBehavior == ESoundWaveLoadingBehavior::Inherited)
112   Записывает в InClass значение InClass->ParentClass
113   Вызывает InClass->ConditionalPreload()
114   Вызывает InClass->ConditionalPostLoad()
115   Записывает в Behavior.BaseData значение FClassData(InClass)
116   Вызывает Behavior.ClassHierarchy.Add(FName(InClass->GetPackage()->GetFName()))
120 Если (Behavior.BaseData.LoadingBehavior == ESoundWaveLoadingBehavior::Inherited || Behavior.BaseData.LoadingBehavior == ESoundWaveLoadingBehavior::Uninitialized )
123   Записывает в Behavior.BaseData.LoadingBehavior значение USoundWave::GetDefaultLoadingBehavior()
124   Записывает в Behavior.BaseData.LengthOfFirstChunkInSeconds значение 0
126 Возвращает Behavior
```

<a id="sym-1310516"></a>

## FSoundWaveLoadingBehaviorUtil::LoadAndCacheClass

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 129 · function

```
FClassData FSoundWaveLoadingBehaviorUtil::LoadAndCacheClass(const FAssetData & InAssetData) const
```

AST · строки 129–138

```
131 Если (USoundClass* SoundClass = Cast<USoundClass>(InAssetData.GetAsset()))
133   Объявляет — FAnnotatedClassData Result = WalkClassHierarchy(SoundClass);
134   Вызывает CacheClassLoadingBehaviors.Add(InAssetData.PackageName,Result)
135   Возвращает Result.BaseData
137 Возвращает {}
```

<a id="sym-1310517"></a>

## FSoundWaveLoadingBehaviorUtil::CollectAllRelevantSoundClassAssetData

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 140 · function

```
void FSoundWaveLoadingBehaviorUtil::CollectAllRelevantSoundClassAssetData(const FName InWaveName,TSet<FAssetData> & OutClassAssetData) const
```

AST · строки 140–213

```
142 Объявляет — TArray<FName> SoundWaveReferencerNames;
143 Если (!AssetRegistry.GetReferencers(InWaveName, SoundWaveReferencerNames))
145   Завершает вызов без значения
148 Если (SoundWaveReferencerNames.IsEmpty())
150   Завершает вызов без значения
154 Объявляет — FARFilter Filter;
159 Записывает в Filter.PackageNames значение SoundWaveReferencerNames
160 Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
161 Объявляет — TArray<FAssetData> ReferencingSoundCueAssetDataArray;
162 Если (!AssetRegistry.GetAssets(Filter, ReferencingSoundCueAssetDataArray))
164   Завершает вызов без значения
168 Цикл — for (int32 AssetIndex = 0; AssetIndex < ReferencingSoundCueAssetDataArray.Num(); AssetIndex++)
170   Если (UClass* AssetClass = ReferencingSoundCueAssetDataArray[AssetIndex].GetClass(); !AssetClass || !AssetClass->IsChildOf<USoundCue>())
172     Вызывает ReferencingSoundCueAssetDataArray.RemoveAtSwap(AssetIndex--)
176 Если (ReferencingSoundCueAssetDataArray.IsEmpty())
178   Завершает вызов без значения
181 Перебор — for (const FAssetData& CueAsset : ReferencingSoundCueAssetDataArray)
184   Объявляет — TArray<FName> SoundCueReferences;
185   Если (!AssetRegistry.GetDependencies(CueAsset.PackageName, SoundCueReferences))
187     Вызывает UE_LOGF(LogAudio, Warning, "Failed to query SoundCue '%ls' for it's dependencies.", *CueAsset.PackagePath.ToString())
189     Переходит к следующей итерации — continue;
192   Если (SoundCueReferences.Num() == 0)
194     Переходит к следующей итерации — continue;
198   Объявляет — FARFilter ClassFilter;
199   Вызывает ClassFilter.ClassPaths.Add(USoundClass::StaticClass()->GetClassPathName())
200   Записывает в ClassFilter.PackageNames значение SoundCueReferences
201   Записывает в ClassFilter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
202   Объявляет — TArray<FAssetData> ReferencedSoundClasses;
203   Если (!AssetRegistry.GetAssets(ClassFilter, ReferencedSoundClasses))
205     Вызывает UE_LOGF(LogAudio, Warning, "Failed to filter for Soundclasses from the SoundCue dependencies for '%ls'", *CueAsset.PackagePath.ToString())
206     Переходит к следующей итерации — continue;
208   Перебор — for (FAssetData& SoundClass : ReferencedSoundClasses)
210     Вызывает OutClassAssetData.Add(MoveTemp(SoundClass))
```

<a id="sym-1310518"></a>

## FSoundWaveLoadingBehaviorUtil::FindOwningLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 215 · function

```
FClassData FSoundWaveLoadingBehaviorUtil::FindOwningLoadingBehavior(const USoundWave * InWave,const ITargetPlatform * InTargetPlatform) const
```

AST · строки 215–272

```
217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindOwningLoadingBehavior)
224 Если (!InWave)
226   Возвращает {}
229 Объявляет — const bool bIsAssetRegistryStartup = AssetRegistry.IsSearchAsync() && AssetRegistry.IsLoadingAssets();
232 Если (bIsAssetRegistryStartup)
234   Вызывает UE_LOGF(LogAudio, Warning, "FindOwningLoadingBehavior called before AssetRegistry is ready. SoundWave=%ls", *InWave->GetName())
235   Возвращает {}
238 Объявляет — const UPackage* WavePackage = InWave->GetPackage();
239 Если (!WavePackage)
241   Возвращает {}
244 Объявляет — TSet<FAssetData> SoundClassesToConsider;
245 Вызывает CollectAllRelevantSoundClassAssetData(WavePackage->GetFName(), SoundClassesToConsider)
247 Объявляет — FClassData MostImportantLoadingBehavior;
250 Объявляет — FScopeLock Lock(&CacheCS);
251 Перебор — for (const FAssetData& Class : SoundClassesToConsider)
253   Объявляет — FClassData CacheLoadingBehavior;
254   Если (const FAnnotatedClassData* Found = CacheClassLoadingBehaviors.Find(Class.PackageName))
256     Записывает в CacheLoadingBehavior значение Found->BaseData
258   Иначе
260     Записывает в CacheLoadingBehavior значение LoadAndCacheClass(Class)
264   Если (MostImportantLoadingBehavior.CompareGreater(CacheLoadingBehavior, InTargetPlatform))
266     Записывает в MostImportantLoadingBehavior значение CacheLoadingBehavior
271 Возвращает MostImportantLoadingBehavior
```

<a id="sym-1310519"></a>

## FSoundWaveLoadingBehaviorUtil::GetChainOfClassesForLoadingBehaviorInheritance

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 274 · function

```
void FSoundWaveLoadingBehaviorUtil::GetChainOfClassesForLoadingBehaviorInheritance(FName StartingClass,TArray<FName> & OutClasses)
```

AST · строки 274–286

```
276 Объявляет — FScopeLock Lock(&CacheCS);
277 Объявляет — const FAnnotatedClassData* CacheEntry = CacheClassLoadingBehaviors.Find(StartingClass);
278 Если (CacheEntry)
280   Записывает в OutClasses значение CacheEntry->ClassHierarchy
282 Иначе
284   Вызывает OutClasses.Reset()
```

<a id="sym-1310520"></a>

## UE::SoundWaveLoadingUtil::Private::HashSoundWaveLoadingBehaviorDependenciesForCook

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 299 · function

```
void UE::SoundWaveLoadingUtil::Private::HashSoundWaveLoadingBehaviorDependenciesForCook(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

AST · строки 299–332

```
301 Объявляет — int32 ArgsVersion = -1;
302 Объявляет — bool bValid = false;
304 Объявляет — FCbFieldViewIterator ArgField(Args);
305 Записывает в ArgsVersion значение (ArgField++).AsInt32()
306 Если (ArgsVersion == HashSoundWaveLoadingBehaviorDependenciesForCookArgsVersion)
308   Записывает в bValid значение true
310 Если (!bValid)
312   Вызывает Context.LogError(FString::Printf(TEXT("Unsupported arguments version %d."), ArgsVersion))
313   Завершает вызов без значения
316 Объявляет — TSet<FAssetData> ClassDependenciesFromAssetRegistryQuery;
317 Объявляет — FSoundWaveLoadingBehaviorUtil* Util = static_cast<FSoundWaveLoadingBehaviorUtil*>(FSoundWaveLoadingBehaviorUtil::Get());
318 Вызывает Util->CollectAllRelevantSoundClassAssetData(Context.GetPackageName(), ClassDependenciesFromAssetRegistryQuery)
320 Объявляет — TArray<FName> SortedClassDependencies;
321 Перебор — for (const FAssetData& AssetData : ClassDependenciesFromAssetRegistryQuery)
323   Вызывает SortedClassDependencies.Add(AssetData.PackageName)
325 Вызывает Algo::Sort(SortedClassDependencies, FNameLexicalLess())
327 Перебор — for (const FName& ClassDependency : SortedClassDependencies)
329   Объявляет — TStringBuilder<256> ClassNameString(InPlace, ClassDependency);
330   Вызывает Context.Update(ClassNameString.GetData(), ClassNameString.Len() * sizeof(ClassNameString.GetData()[0]))
```

<a id="sym-1310521"></a>

## UE::SoundWaveLoadingUtil::Private::UE_COOK_DEPENDENCY_FUNCTION

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 334 · prototype

```
UE::SoundWaveLoadingUtil::Private::UE_COOK_DEPENDENCY_FUNCTION(HashSoundWaveLoadingBehaviorDependenciesForCook,HashSoundWaveLoadingBehaviorDependenciesForCook)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1310522"></a>

## UE::SoundWaveLoadingUtil::Private::RecordSoundWaveLoadingBehaviorDependenciesForCook

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 336 · function

```
void UE::SoundWaveLoadingUtil::Private::RecordSoundWaveLoadingBehaviorDependenciesForCook(UE::Cook::FCookEventContext & CookContext,const USoundWave * SoundWave)
```

AST · строки 336–375

```
343 Объявляет — FCbWriter Writer;
344 Операция — Writer << HashSoundWaveLoadingBehaviorDependenciesForCookArgsVersion
351 Вызывает CookContext.AddLoadBuildDependency( UE::Cook::FCookDependency::Function( UE_COOK_DEPENDENCY_FUNCTION_CALL(HashSoundWaveLoadingBehaviorDependenciesForCook), Writer.Save()))
355 Объявляет — FSoundWaveLoadingBehaviorUtil* Util = static_cast<FSoundWaveLoadingBehaviorUtil*>(FSoundWaveLoadingBehaviorUtil::Get());
359 Объявляет — TSet<FAssetData> ClassDependenciesFromAssetRegistryQuery;
360 Вызывает Util->CollectAllRelevantSoundClassAssetData(SoundWave->GetPackage()->GetFName(), ClassDependenciesFromAssetRegistryQuery)
362 Перебор — for (const FAssetData& DependencyFromRegistry : ClassDependenciesFromAssetRegistryQuery)
364   Объявляет — TArray<FName> SoundCueHierarchyDependencies;
365   Вызывает Util->GetChainOfClassesForLoadingBehaviorInheritance(DependencyFromRegistry.PackageName, SoundCueHierarchyDependencies)
367   Перебор — for (FName SoundCue : SoundCueHierarchyDependencies)
369     Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::Package(SoundCue))
374 Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::ConsoleVariable(USoundWave::GetDefaultLoadingBehaviorCVarName()))
```

<a id="sym-1310523"></a>

## ISoundWaveLoadingBehaviorUtil::Get

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 378 · function

```
ISoundWaveLoadingBehaviorUtil * ISoundWaveLoadingBehaviorUtil::Get()
```

AST · строки 378–394

```
381 Если (!SoundWaveLoadingBehaviorUtil_Enable)
383   Возвращает nullptr
387 Если (!IsRunningCookCommandlet())
389   Возвращает nullptr
392 Объявляет — static FSoundWaveLoadingBehaviorUtil Instance;
393 Возвращает &Instance
```

<a id="sym-1310524"></a>

## ISoundWaveLoadingBehaviorUtil::FClassData::FClassData

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 396 · function

```
ISoundWaveLoadingBehaviorUtil::FClassData::FClassData(const USoundClass * InClass)
```

Границы Ctags · строки 396–400

```
399 Пустое тело функции.
```

<a id="sym-1310525"></a>

## ISoundWaveLoadingBehaviorUtil::FClassData::CompareGreater

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.cpp, строка 402 · function

```
bool ISoundWaveLoadingBehaviorUtil::FClassData::CompareGreater(const FClassData & InOther,const ITargetPlatform * InPlatform) const
```

Границы Ctags · строки 402–425

```
404 Если (InOther.LoadingBehavior != LoadingBehavior)
407   Возвращает InOther.LoadingBehavior < LoadingBehavior
409 Иначе
412   Если (LoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad || LoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad )
415     Объявляет — const float Length = LengthOfFirstChunkInSeconds.GetValueForPlatform(*InPlatform->PlatformName());
416     Объявляет — const float OtherLength = InOther.LengthOfFirstChunkInSeconds.GetValueForPlatform(*InPlatform->PlatformName());
418     Если (OtherLength > Length)
420       Возвращает true
423   Возвращает false
```

<a id="sym-1310526"></a>

## EnumToString

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 39 · prototype

```
const TCHAR * EnumToString(ESoundWaveLoadingBehavior InCurrentState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310527"></a>

## ISoundWaveLoadingBehaviorUtil::~ISoundWaveLoadingBehaviorUtil

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 51 · prototype

```
ISoundWaveLoadingBehaviorUtil::~ISoundWaveLoadingBehaviorUtil()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310528"></a>

## ISoundWaveLoadingBehaviorUtil::FClassData::FClassData

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 55 · prototype

```
ISoundWaveLoadingBehaviorUtil::FClassData::FClassData()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310529"></a>

## ISoundWaveLoadingBehaviorUtil::FClassData::FClassData

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 56 · prototype

```
ISoundWaveLoadingBehaviorUtil::FClassData::FClassData(const USoundClass * InClass)
```

[Разбор связанной реализации](symbols-1311.md#sym-1310524)

<a id="sym-1310530"></a>

## ISoundWaveLoadingBehaviorUtil::FClassData::CompareGreater

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 58 · prototype

```
bool ISoundWaveLoadingBehaviorUtil::FClassData::CompareGreater(const FClassData &,const ITargetPlatform *) const
```

[Разбор связанной реализации](symbols-1311.md#sym-1310525)

<a id="sym-1310531"></a>

## ISoundWaveLoadingBehaviorUtil::Get

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 64 · prototype

```
ISoundWaveLoadingBehaviorUtil * ISoundWaveLoadingBehaviorUtil::Get()
```

[Разбор связанной реализации](symbols-1311.md#sym-1310523)

<a id="sym-1310532"></a>

## ISoundWaveLoadingBehaviorUtil::FindOwningLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 66 · prototype

```
FClassData ISoundWaveLoadingBehaviorUtil::FindOwningLoadingBehavior(const USoundWave *,const ITargetPlatform *) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310533"></a>

## UE::SoundWaveLoadingUtil::Private::RecordSoundWaveLoadingBehaviorDependenciesForCook

Source/Runtime/Engine/Classes/Sound/SoundWaveLoadingBehavior.h, строка 71 · prototype

```
void UE::SoundWaveLoadingUtil::Private::RecordSoundWaveLoadingBehaviorDependenciesForCook(UE::Cook::FCookEventContext & CookContext,const USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1311.md#sym-1310522)

<a id="sym-1310534"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSoundWaveProceduralUnderflow,class USoundWaveProcedural *,int32)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSoundWaveProceduralUnderflow,class USoundWaveProcedural *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1310535"></a>

## USoundWaveProcedural::PumpQueuedAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 45 · prototype

```
void USoundWaveProcedural::PumpQueuedAudio()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353143)

Комментарий исходника

```
Pumps audio queued from game thread
```

<a id="sym-1310536"></a>

## USoundWaveProcedural::SerializeCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 56 · function

```
void USoundWaveProcedural::SerializeCuePoints(FArchive & Ar,const bool bIsLoadingFromCookedArchive)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1310537"></a>

## USoundWaveProcedural::USoundWaveProcedural

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 59 · prototype

```
USoundWaveProcedural::USoundWaveProcedural(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353141)

<a id="sym-1310538"></a>

## USoundWaveProcedural::Serialize

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 62 · prototype

```
void USoundWaveProcedural::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353153)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310539"></a>

## USoundWaveProcedural::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 63 · prototype

```
void USoundWaveProcedural::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353149)

<a id="sym-1310540"></a>

## USoundWaveProcedural::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 65 · prototype

```
void USoundWaveProcedural::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353148)

<a id="sym-1310541"></a>

## USoundWaveProcedural::GeneratePCMData

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 69 · prototype

```
int32 USoundWaveProcedural::GeneratePCMData(uint8 * PCMData,const int32 SamplesNeeded)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353144)

Комментарий исходника

```
~ Begin USoundWave Interface.
```

<a id="sym-1310542"></a>

## USoundWaveProcedural::HasCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 70 · prototype

```
bool USoundWaveProcedural::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353150)

<a id="sym-1310543"></a>

## USoundWaveProcedural::BeginGetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 71 · prototype

```
void USoundWaveProcedural::BeginGetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353151)

<a id="sym-1310544"></a>

## USoundWaveProcedural::GetCompressedData

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 72 · prototype

```
FByteBulkData * USoundWaveProcedural::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353152)

<a id="sym-1310545"></a>

## USoundWaveProcedural::InitAudioResource

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 73 · prototype

```
void USoundWaveProcedural::InitAudioResource(FByteBulkData & CompressedData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353154)

<a id="sym-1310546"></a>

## USoundWaveProcedural::InitAudioResource

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 74 · prototype

```
bool USoundWaveProcedural::InitAudioResource(FName Format)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353155)

<a id="sym-1310547"></a>

## USoundWaveProcedural::GetResourceSizeForFormat

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 75 · prototype

```
int32 USoundWaveProcedural::GetResourceSizeForFormat(FName Format)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353147)

<a id="sym-1310548"></a>

## USoundWaveProcedural::IsSeekable

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 76 · function

```
bool USoundWaveProcedural::IsSeekable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1310549"></a>

## USoundWaveProcedural::OnGeneratePCMAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 81 · function

```
int32 USoundWaveProcedural::OnGeneratePCMAudio(TArray<uint8> & OutAudio,int32 NumSamples)
```

AST · строки 81–81

```
81 Возвращает 0
```

<a id="sym-1310550"></a>

## USoundWaveProcedural::QueueAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 84 · prototype

```
void USoundWaveProcedural::QueueAudio(const uint8 * AudioData,const int32 BufferSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353142)

Комментарий исходника

```
Add data to the FIFO that feeds the audio device.
```

<a id="sym-1310551"></a>

## USoundWaveProcedural::ResetAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 87 · prototype

```
void USoundWaveProcedural::ResetAudio()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353145)

Комментарий исходника

```
Remove all queued data from the FIFO. This is only necessary if you want to start over, or GeneratePCMData() isn't going to be called, since that will eventually drain it.
```

<a id="sym-1310552"></a>

## USoundWaveProcedural::GetAvailableAudioByteCount

Source/Runtime/Engine/Classes/Sound/SoundWaveProcedural.h, строка 90 · prototype

```
int32 USoundWaveProcedural::GetAvailableAudioByteCount()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353146)

Комментарий исходника

```
Query bytes queued for playback
```

<a id="sym-1310553"></a>

## SoundWaveProxyDecodeCache::IsEnabled

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyDecodeCache.h, строка 29 · prototype

```
bool SoundWaveProxyDecodeCache::IsEnabled()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353203)

Комментарий исходника

```
Queries if the decode cache is enabled.
```

<a id="sym-1310554"></a>

## SoundWaveProxyDecodeCache::CreateDecoderInstance

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyDecodeCache.h, строка 38 · prototype

```
TUniquePtr<ICompressedAudioInfo> SoundWaveProxyDecodeCache::CreateDecoderInstance(const FSoundWaveDataRef & InSoundWaveData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353205)

Комментарий исходника

```
Used to create an ICompressedAudioInfo instance (a decoder) that will interact with the decode cache.
The cache is keyed off the immutable identity carried on the data snapshot (GUID/format/etc.),
so callers only need a TSharedRef to the FSoundWaveData they intend to decode.
@param InSoundWaveData The sound wave data snapshot to decode.
@return A new ICompressedAudioInfo unique ptr that serves as a decoder for the sound wave data.
```

<a id="sym-1310555"></a>

## SoundWaveProxyDecodeCache::CreateDecoderInstance

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyDecodeCache.h, строка 41 · prototype

```
TUniquePtr<ICompressedAudioInfo> SoundWaveProxyDecodeCache::CreateDecoderInstance(const FSoundWaveProxyRef & InSoundWaveProxy)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353206)

<a id="sym-1310556"></a>

## FSoundWaveProxyPlayer::FSettings::FSettings

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 26 · function

```
FSoundWaveProxyPlayer::FSettings::FSettings(float InOutputSampleRate,int32 InOutputNumChannels)
```

AST · строки 26–33

```
27 Инициализирует — : OutputSampleRate(InOutputSampleRate) , OutputNumChannels(InOutputNumChannels)
30 Вызывает check(OutputSampleRate > 0.0f)
31 Вызывает check(OutputNumChannels > 0)
32 Вызывает check(OutputNumChannels <= 8)
```

<a id="sym-1310557"></a>

## FSoundWaveProxyPlayer::FSourceEvent::FSourceEvent

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 53 · function

```
FSoundWaveProxyPlayer::FSourceEvent::FSourceEvent(EType InType,int32 InSourceFrameIndex,int32 InOutputFrameIndex,int32 InCuePointIndex=INDEX_NONE)
```

AST · строки 53–59

```
54 Инициализирует — : Type(InType) , SourceFrameIndex(InSourceFrameIndex) , OutputFrameIndex(InOutputFrameIndex) , CuePointIndex(InCuePointIndex)
58 Пустое тело функции.
```

<a id="sym-1310558"></a>

## FSoundWaveProxyPlayer::~FSoundWaveProxyPlayer

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 74 · function

```
FSoundWaveProxyPlayer::~FSoundWaveProxyPlayer()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1310559"></a>

## FSoundWaveProxyPlayer::Create

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 83 · prototype

```
UE_API TUniquePtr<FSoundWaveProxyPlayer> FSoundWaveProxyPlayer::Create(const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353230)

Комментарий исходника

```
Create a SoundWaveProxyPlayer initialized with the given output settings
(Note: Settings can be changed after creation, so no need to create a new one if you need to change the settings)

@param InSettings 
@return a UniquePtr to a new WaveProxyPlayer
```

<a id="sym-1310560"></a>

## FSoundWaveProxyPlayer::SetSoundWave

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 94 · prototype

```
UE_API bool FSoundWaveProxyPlayer::SetSoundWave(const TSharedRef<const FSoundWaveData> & InWaveData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353220)

Комментарий исходника

```
Set the SoundWave Data to play

if the FSoundWaveData has invalid data or is unabled to be decoded,
the player will be reset and this will return 'false'

@param InWaveData 
@return whether the player is valid for playback
```

<a id="sym-1310561"></a>

## FSoundWaveProxyPlayer::SetSoundWave

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 97 · prototype

```
UE_API bool FSoundWaveProxyPlayer::SetSoundWave(FSoundWaveProxyPtr InWaveProxy)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353221)

<a id="sym-1310562"></a>

## FSoundWaveProxyPlayer::GetOutputNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 103 · prototype

```
UE_API int32 FSoundWaveProxyPlayer::GetOutputNumChannels() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353222)

Комментарий исходника

```
@return the number of channels this player will render out to
```

<a id="sym-1310563"></a>

## FSoundWaveProxyPlayer::GetOutputSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 109 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetOutputSampleRate() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353223)

Комментарий исходника

```
@return the sample rate this player will render out to in Hz
```

<a id="sym-1310564"></a>

## FSoundWaveProxyPlayer::GetSourceNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 115 · prototype

```
UE_API int32 FSoundWaveProxyPlayer::GetSourceNumChannels() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353224)

Комментарий исходника

```
@return the number of channels of the source sound wave
```

<a id="sym-1310565"></a>

## FSoundWaveProxyPlayer::GetSourceNumFrames

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 121 · prototype

```
UE_API int32 FSoundWaveProxyPlayer::GetSourceNumFrames() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353226)

Комментарий исходника

```
@return Number of frames in the source sound wave
```

<a id="sym-1310566"></a>

## FSoundWaveProxyPlayer::GetSourceDuration

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 127 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetSourceDuration() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353227)

Комментарий исходника

```
@return Duration (in seconds) of the source sound wave
```

<a id="sym-1310567"></a>

## FSoundWaveProxyPlayer::GetSourceSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 133 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetSourceSampleRate() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353225)

Комментарий исходника

```
@return the sample rate of the source sound wave
```

<a id="sym-1310568"></a>

## FSoundWaveProxyPlayer::IsPlayerValid

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 139 · prototype

```
UE_API bool FSoundWaveProxyPlayer::IsPlayerValid() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353228)

Комментарий исходника

```
@return whether this player has a valid Sound Wave and Decoder
```

<a id="sym-1310569"></a>

## FSoundWaveProxyPlayer::Reset

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 147 · prototype

```
UE_API void FSoundWaveProxyPlayer::Reset(const FSettings & NewSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353229)

Комментарий исходника

```
Reset the Wave Player with a new Wave Proxy and new settings
Helpful to avoid creating a whole new Wave Player with new buffers etc.

@param NewSettings
```

<a id="sym-1310570"></a>

## FSoundWaveProxyPlayer::RenderMultiChannelAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 157 · prototype

```
UE_API void FSoundWaveProxyPlayer::RenderMultiChannelAudio(const Audio::FMultichannelBufferView & OutMultiChannelAudio)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353235)

Комментарий исходника

```
Render audio from the Wave Source based on the current Speed, Loop Settings, and Desired output Sample Rate
Expects the number of channels in the output buffer be the same as the initial settings

Asserts the SoundWave is set

@param OutMultiChannelAudio
```

<a id="sym-1310571"></a>

## FSoundWaveProxyPlayer::RenderMultiChannelAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 174 · prototype

```
UE_API void FSoundWaveProxyPlayer::RenderMultiChannelAudio(int32 BlockFrameIndex,Audio::FMultichannelBufferView & OutMultiChannelAudio,TArray<FSourceEvent> & OutEvents)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353234)

Комментарий исходника

```
Render audio from the Wave Source based on the current Speed, Loop Settings, and Desired output Sample Rate
Expects the number of channels in the output buffer be the same as the initial settings

Also, Generate a list of source events (Cue Points & Loop Points) based on the current location of the player

Output Event Output Frames will be relative to the given Block Frame Index (accounts for resampling)
Output Event Source Frames will be in absolute Frames into the Source Sound (no resampling)

Asserts the SoundWave is set

@param BlockFrameIndex The Current BlockFrameIndex for this render block
@param OutMultiChannelAudio The output audio buffer view
@param OutEvents the output source events triggered during this render
```

<a id="sym-1310572"></a>

## FSoundWaveProxyPlayer::GenerateSourceAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 188 · prototype

```
UE_API int32 FSoundWaveProxyPlayer::GenerateSourceAudio(TArrayView<float> OutAudio)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353236)

Комментарий исходника

```
Directly generate audio from the Wave Source into an interleaved buffer

This will update the current playback state of the wave player

will honor loop settings

Asserts that the SoundWave is set

@param OutAudio 
@return The number of frames generated
```

<a id="sym-1310573"></a>

## FSoundWaveProxyPlayer::SetSpeed

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 195 · prototype

```
UE_API void FSoundWaveProxyPlayer::SetSpeed(float InSpeed)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353240)

Комментарий исходника

```
Set the speed of the wave player
clamped to MinSpeed & MaxSpeed
@param InSpeed
```

<a id="sym-1310574"></a>

## FSoundWaveProxyPlayer::GetSpeed

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 200 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetSpeed() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353241)

Комментарий исходника

```
@return the current speed of the wave player
```

<a id="sym-1310575"></a>

## FSoundWaveProxyPlayer::SeekToTime

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 209 · prototype

```
UE_API bool FSoundWaveProxyPlayer::SeekToTime(float TimeSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353242)

Комментарий исходника

```
Seek this Wave Player to the specified time
Can fail if the wave player is not initialized or the wave asset does not properly support seeking

@param TimeSeconds 
@return whether the wave player successfully seeked to the desired time
```

<a id="sym-1310576"></a>

## FSoundWaveProxyPlayer::SeekToFrame

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 218 · prototype

```
UE_API bool FSoundWaveProxyPlayer::SeekToFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353251)

Комментарий исходника

```
Seek this wave player to a specified frame.
Can fail if the wave player is not initialized or the wave asset does not properly support seeking

@param InFrame 
@return whether the wave player successfully seeked to the desired frame
```

<a id="sym-1310577"></a>

## FSoundWaveProxyPlayer::SetLoop

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 227 · prototype

```
UE_API void FSoundWaveProxyPlayer::SetLoop(bool InIsLooping,float InLoopStartTimeSeconds=0.0f,float InLoopDurationSeconds=-1.0f)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353243)

Комментарий исходника

```
Set whether this wave player should loop with optional loop parameters

@param InIsLooping 
@param InLoopStartTimeSeconds 
@param InLoopDurationSeconds
```

<a id="sym-1310578"></a>

## FSoundWaveProxyPlayer::IsLooping

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 232 · prototype

```
UE_API bool FSoundWaveProxyPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353244)

Комментарий исходника

```
@return whether this wave player is set to looping
```

<a id="sym-1310579"></a>

## FSoundWaveProxyPlayer::IsFinished

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 238 · prototype

```
UE_API bool FSoundWaveProxyPlayer::IsFinished() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353245)

Комментарий исходника

```
@return true if the Player has reached the end of the SoundWave
```

<a id="sym-1310580"></a>

## FSoundWaveProxyPlayer::GetCurrentPlaybackTimeSeconds

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 245 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetCurrentPlaybackTimeSeconds() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353246)

Комментарий исходника

```
Returns the current playback position into the Source 

@return Current Playback Position in Seconds
```

<a id="sym-1310581"></a>

## FSoundWaveProxyPlayer::GetCurrentPlaybackFrame

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 252 · prototype

```
UE_API int32 FSoundWaveProxyPlayer::GetCurrentPlaybackFrame() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353247)

Комментарий исходника

```
The Current playback position into the Source 

@return Current Playback Position In Frames
```

<a id="sym-1310582"></a>

## FSoundWaveProxyPlayer::GetPlaybackProgress

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 259 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetPlaybackProgress() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353248)

Комментарий исходника

```
Returns the current playback progress based on the playback time into the source file

@return PlayProgress in the range [0.0, 1.0]
```

<a id="sym-1310583"></a>

## FSoundWaveProxyPlayer::GetLoopProgress

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 267 · prototype

```
UE_API float FSoundWaveProxyPlayer::GetLoopProgress() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353249)

Комментарий исходника

```
Returns the current loop progress between the current loop region
based on the playback time in the source file

@return LoopProgress in the range [0.0, 1.0]
```

<a id="sym-1310584"></a>

## FSoundWaveProxyPlayer::GetCuePoints

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 275 · prototype

```
UE_API const TArray<FSoundWaveCuePoint> & FSoundWaveProxyPlayer::GetCuePoints() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353250)

Комментарий исходника

```
Get the Current Cue Points as a sorted array
If the Sound Wave is not valid, cue points will be empty

@return Sorted Array of Cue Points
```

<a id="sym-1310585"></a>

## FSoundWaveProxyPlayer::FSoundWaveProxyPlayer

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 284 · prototype

```
FSoundWaveProxyPlayer::FSoundWaveProxyPlayer(const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353219)

Комментарий исходника

```
Intentionally Private constructor. call the static method "Create" to make a UniquePtr to this object

@param InSettings
```

<a id="sym-1310586"></a>

## FSoundWaveProxyPlayer::IsValidSoundWaveData

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 292 · prototype

```
bool FSoundWaveProxyPlayer::IsValidSoundWaveData(const FSoundWaveData & InWaveData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353231)

Комментарий исходника

```
Check whether the Wave Proxy has valid data (valid Sample Rate, Num Channels, Num Frames)

@param InWaveData
@return whether the WaveProxy is valid
```

<a id="sym-1310587"></a>

## FSoundWaveProxyPlayer::GenerateSourceAudioInternal

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 303 · prototype

```
int32 FSoundWaveProxyPlayer::GenerateSourceAudioInternal(TArrayView<float> OutAudio)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353237)

Комментарий исходника

```
performs the actual streaming/reading of the audio from the decoder into an interleaved output buffer

Called by GenerateSourceAudio to generate subblock range of audio

@param OutAudio 
@return
```

<a id="sym-1310588"></a>

## FSoundWaveProxyPlayer::GenerateSourceEvents

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 314 · prototype

```
void FSoundWaveProxyPlayer::GenerateSourceEvents(int32 BlockFrameIndex,int32 NumFrames,TArray<FSourceEvent> & OutEvents)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353232)

Комментарий исходника

```
Generate a list of source events (Cue Points & Loop Points) given a current Source Start Frame Index

Called immediately before RenderMultiChannelAudio

@param BlockFrameIndex 
@param NumFrames 
@param OutEvents
```

<a id="sym-1310589"></a>

## FSoundWaveProxyPlayer::GenerateSourceEventsInternal

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 326 · prototype

```
void FSoundWaveProxyPlayer::GenerateSourceEventsInternal(int32 InSourceStartFrameIndex,int32 InOutputStartFrameIndex,int32 NumFrames,TArray<FSourceEvent> & OutEvents)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353233)

Комментарий исходника

```
Generate a list of source events (Cue Points & Loop Points) given a current Source Start Frame Index

Used by GenerateSourceEvents to generate subblock ranges of events

@param InSourceStartFrameIndex 
@param InOutputStartFrameIndex 
@param NumFrames 
@param OutEvents
```

<a id="sym-1310590"></a>

## FSoundWaveProxyPlayer::SimulateSeekForward

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 335 · prototype

```
int32 FSoundWaveProxyPlayer::SimulateSeekForward(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353238)

Комментарий исходника

```
"seek forward" by discarding the requested number of frames from the decoder and advancing the "source" frame
does NOT update "audio sync" frame

@param NumFrames 
@return Number of frames that were actually seeked
```

<a id="sym-1310591"></a>

## FSoundWaveProxyPlayer::GetCurrentFrameRatio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 342 · prototype

```
float FSoundWaveProxyPlayer::GetCurrentFrameRatio() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353239)

Комментарий исходника

```
Calculate the current frame ratio based on Speed & Resampling (if needed)

@return Current Frame Ratio
```

<a id="sym-1310592"></a>

## FSoundWaveProxyPlayer::InitializeDecoder

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 350 · prototype

```
bool FSoundWaveProxyPlayer::InitializeDecoder(int32 MaxDecodeSizeInFrames)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353252)

Комментарий исходника

```
Initialize the Decoder with the given wave proxy
also initialize the decode buffers
@param MaxDecodeSizeInFrames 
@return whether the decoder was successfully initialized
```

<a id="sym-1310593"></a>

## FSoundWaveProxyPlayer::InitializeResampler

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyPlayer.h, строка 352 · prototype

```
void FSoundWaveProxyPlayer::InitializeResampler(int32 NumChannels)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353253)

<a id="sym-1310594"></a>

## FSoundWaveProxyReader::ConformDecodeSize

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 35 · prototype

```
uint32 FSoundWaveProxyReader::ConformDecodeSize(uint32 InMaxDesiredDecodeSizeInFrames)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353254)

<a id="sym-1310595"></a>

## FSoundWaveProxyReader::FSoundWaveProxyReader

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 65 · prototype

```
FSoundWaveProxyReader::FSoundWaveProxyReader(FSoundWaveDataRef InWaveData,const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353255)

Комментарий исходника

```
Construct a wave proxy reader.

@param InWaveData - A TSharedRef of a const FSoundWaveData which is to be played.
@param InSettings - Reader settings.
```

<a id="sym-1310596"></a>

## FSoundWaveProxyReader::FSoundWaveProxyReader

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 68 · prototype

```
FSoundWaveProxyReader::FSoundWaveProxyReader(FSoundWaveProxyRef InWaveProxy,const FSettings & InSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310597"></a>

## FSoundWaveProxyReader::Create

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 77 · prototype

```
TUniquePtr<FSoundWaveProxyReader> FSoundWaveProxyReader::Create(FSoundWaveDataRef InWaveProxy,const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353256)

Комментарий исходника

```
Create a wave proxy reader.

@param InWaveProxy - A TSharedRef of a const FSoundWaveData which is to be played.
@param InSettings - Reader settings.
```

<a id="sym-1310598"></a>

## FSoundWaveProxyReader::Create

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 80 · prototype

```
TUniquePtr<FSoundWaveProxyReader> FSoundWaveProxyReader::Create(FSoundWaveProxyRef InWaveProxy,const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353257)

<a id="sym-1310599"></a>

## FSoundWaveProxyReader::SetIsLooping

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 83 · prototype

```
void FSoundWaveProxyReader::SetIsLooping(bool bInIsLooping)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353258)

Комментарий исходника

```
Set whether the reader should loop the audio or not.
```

<a id="sym-1310600"></a>

## FSoundWaveProxyReader::IsLooping

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 86 · function

```
bool FSoundWaveProxyReader::IsLooping() const
```

AST · строки 86–89

```
88 Возвращает Settings.bIsLooping
```

<a id="sym-1310601"></a>

## FSoundWaveProxyReader::SetLoopStartTime

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 92 · prototype

```
void FSoundWaveProxyReader::SetLoopStartTime(float InLoopStartTimeInSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353259)

Комментарий исходника

```
Sets the beginning position of the loop.
```

<a id="sym-1310602"></a>

## FSoundWaveProxyReader::SetLoopDuration

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 99 · prototype

```
void FSoundWaveProxyReader::SetLoopDuration(float InLoopDurationInSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353260)

Комментарий исходника

```
Sets the duration of the loop in seconds.

If the value is negative, the MaxLoopDurationInSeconds will be used
which will effectively loop at the end of the file.
```

<a id="sym-1310603"></a>

## FSoundWaveProxyReader::GetSampleRate

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 101 · function

```
float FSoundWaveProxyReader::GetSampleRate() const
```

AST · строки 101–104

```
103 Возвращает SampleRate
```

<a id="sym-1310604"></a>

## FSoundWaveProxyReader::GetNumChannels

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 106 · function

```
int32 FSoundWaveProxyReader::GetNumChannels() const
```

AST · строки 106–109

```
108 Возвращает NumChannels
```

<a id="sym-1310605"></a>

## FSoundWaveProxyReader::GetFrameIndex

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 112 · function

```
int32 FSoundWaveProxyReader::GetFrameIndex() const
```

AST · строки 112–115

```
114 Возвращает CurrentFrameIndex
```

<a id="sym-1310606"></a>

## FSoundWaveProxyReader::GetNumFramesInWave

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 117 · function

```
int32 FSoundWaveProxyReader::GetNumFramesInWave() const
```

AST · строки 117–120

```
119 Возвращает NumFramesInWave
```

<a id="sym-1310607"></a>

## FSoundWaveProxyReader::GetNumFramesInLoop

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 122 · function

```
int32 FSoundWaveProxyReader::GetNumFramesInLoop() const
```

AST · строки 122–125

```
124 Возвращает LoopEndFrameIndex - LoopStartFrameIndex
```

<a id="sym-1310608"></a>

## FSoundWaveProxyReader::GetLoopStartFrameIndex

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 127 · function

```
int32 FSoundWaveProxyReader::GetLoopStartFrameIndex() const
```

AST · строки 127–130

```
129 Возвращает LoopStartFrameIndex
```

<a id="sym-1310609"></a>

## FSoundWaveProxyReader::GetLoopEndFrameIndex

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 132 · function

```
int32 FSoundWaveProxyReader::GetLoopEndFrameIndex() const
```

AST · строки 132–135

```
134 Возвращает LoopEndFrameIndex
```

<a id="sym-1310610"></a>

## FSoundWaveProxyReader::SeekToTime

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 143 · prototype

```
bool FSoundWaveProxyReader::SeekToTime(float InSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353261)

Комментарий исходника

```
Seeks to position in wave.

@param InSeconds - The location to seek the playhead

@return true on success, false on failure.
```

<a id="sym-1310611"></a>

## FSoundWaveProxyReader::SeekToFrame

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 151 · prototype

```
bool FSoundWaveProxyReader::SeekToFrame(uint32 InFrameNum)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353263)

Комментарий исходника

```
Seeks to position in wave at a specific frame.

@param InFrameNum - The specific frame to seek the playhead

@return true on success, false on failure.
```

<a id="sym-1310612"></a>

## FSoundWaveProxyReader::PopAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 157 · prototype

```
int32 FSoundWaveProxyReader::PopAudio(Audio::FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353264)

Комментарий исходника

```
Pops audio from reader and copies audio into OutBuffer. It returns the number of samples copied.
Samples not written to will be set to zero.
```

<a id="sym-1310613"></a>

## FSoundWaveProxyReader::CanProduceMoreAudio

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 163 · prototype

```
bool FSoundWaveProxyReader::CanProduceMoreAudio() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353262)

Комментарий исходника

```
Returns TRUE if the reader can produce audio (eg. has a valid decoder, it can still decode, etc.)

@return true on success, false on failure.
```

<a id="sym-1310614"></a>

## FSoundWaveProxyReader::HasFailed

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 169 · function

```
bool FSoundWaveProxyReader::HasFailed() const
```

Результат определяет оператор == для левого операнда DecodeResult и правого операнда EDecodeResult::Fail.

AST · строки 169–172

```
171 Возвращает DecodeResult == EDecodeResult::Fail
```

<a id="sym-1310615"></a>

## FSoundWaveProxyReader::Decode

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 183 · prototype

```
EDecodeResult FSoundWaveProxyReader::Decode()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353271)

<a id="sym-1310616"></a>

## FSoundWaveProxyReader::PopAudioFromDecoderOutput

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 185 · prototype

```
int32 FSoundWaveProxyReader::PopAudioFromDecoderOutput(TArrayView<float> OutBufferView)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353265)

<a id="sym-1310617"></a>

## FSoundWaveProxyReader::InitializeDecoder

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 186 · prototype

```
bool FSoundWaveProxyReader::InitializeDecoder(float InStartTimeInSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353266)

<a id="sym-1310618"></a>

## FSoundWaveProxyReader::DiscardSamples

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 187 · prototype

```
int32 FSoundWaveProxyReader::DiscardSamples(int32 InNumSamplesToDiscard)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353267)

<a id="sym-1310619"></a>

## FSoundWaveProxyReader::ClampLoopStartTime

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 188 · prototype

```
float FSoundWaveProxyReader::ClampLoopStartTime(float InStartTimeInSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353268)

<a id="sym-1310620"></a>

## FSoundWaveProxyReader::ClampLoopDuration

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 189 · prototype

```
float FSoundWaveProxyReader::ClampLoopDuration(float InDurationInSeconds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353269)

<a id="sym-1310621"></a>

## FSoundWaveProxyReader::UpdateLoopBoundaries

Source/Runtime/Engine/Classes/Sound/SoundWaveProxyReader.h, строка 190 · prototype

```
void FSoundWaveProxyReader::UpdateLoopBoundaries()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353270)

<a id="sym-1310622"></a>

## FSoundWaveTimecodeInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundWaveTimecodeInfo.h, строка 11 · prototype

```
FSoundWaveTimecodeInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310623"></a>

## FSoundWaveTimecodeInfo::operator ==

Source/Runtime/Engine/Classes/Sound/SoundWaveTimecodeInfo.h, строка 40 · function

```
bool FSoundWaveTimecodeInfo::operator ==(const FSoundWaveTimecodeInfo & InRhs) const
```

AST · строки 40–47

```
43 Возвращает NumSamplesSinceMidnight == InRhs.NumSamplesSinceMidnight && NumSamplesPerSecond == InRhs.NumSamplesPerSecond && TimecodeRate == InRhs.TimecodeRate && bTimecodeIsDropFrame == InRhs.bTimecodeIsDropFrame
```

<a id="sym-1310624"></a>

## FSoundWaveTimecodeInfo::GetNumSecondsSinceMidnight

Source/Runtime/Engine/Classes/Sound/SoundWaveTimecodeInfo.h, строка 49 · function

```
double FSoundWaveTimecodeInfo::GetNumSecondsSinceMidnight() const
```

AST · строки 49–56

```
51 Если ( NumSamplesSinceMidnight != ~0 && NumSamplesPerSecond > 0)
53   Возвращает (double)NumSamplesSinceMidnight / NumSamplesPerSecond
55 Возвращает 0.0
```

<a id="sym-1310625"></a>

## FStreamedAudioChunkSeekTable::GetVersion

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 31 · prototype

```
int16 FStreamedAudioChunkSeekTable::GetVersion()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354624)

Комментарий исходника

```
Gets the current version of Seek table. This can be used in the DDC key.
@return int16 Seek-table version
```

<a id="sym-1310626"></a>

## FStreamedAudioChunkSeekTable::Parse

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 42 · prototype

```
bool FStreamedAudioChunkSeekTable::Parse(const uint8 * InMemory,uint32 InSize,uint32 & InOutOffset,FStreamedAudioChunkSeekTable & OutTable)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354628)

Комментарий исходника

```
Parse a seek-table from memory.

@param InMemory Pointer to memory where to load from.
@param InSize Size of memory
@param InOutOffset Output the offset of the end of the table
@param OutTable Table that's loaded
@return true on Success, false on Failure
```

<a id="sym-1310627"></a>

## FStreamedAudioChunkSeekTable::CalcSize

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 52 · prototype

```
int32 FStreamedAudioChunkSeekTable::CalcSize(int32 NumEntries,EChunkSeekTableMode InMode=EChunkSeekTableMode::ConstantSamplesPerEntry)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354650)

Комментарий исходника

```
Calculate the size needed for the table. 

This is cheaper than serializing the entire struct and counting the bytes.

@param InMode The Mode the table is running in (i.e. constant/variable)
@return The Size of the Table in bytes including any header.
```

<a id="sym-1310628"></a>

## FStreamedAudioChunkSeekTable::CalcSize

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 59 · prototype

```
int32 FStreamedAudioChunkSeekTable::CalcSize() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354651)

Комментарий исходника

```
Member version. Calculate the size needed for the table.	 	 
 
@return The Size of the Table in bytes including any header.
```

<a id="sym-1310629"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::~ISeekTableImpl

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 63 · prototype

```
FStreamedAudioChunkSeekTable::ISeekTableImpl::~ISeekTableImpl()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310630"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::Num

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 64 · prototype

```
int32 FStreamedAudioChunkSeekTable::ISeekTableImpl::Num() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310631"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::FindOffset

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 65 · prototype

```
uint32 FStreamedAudioChunkSeekTable::ISeekTableImpl::FindOffset(uint32 InTimeInAudioFrames) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310632"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::FindTime

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 66 · prototype

```
uint32 FStreamedAudioChunkSeekTable::ISeekTableImpl::FindTime(uint32 InOffset) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310633"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::Add

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 67 · prototype

```
void FStreamedAudioChunkSeekTable::ISeekTableImpl::Add(uint32 InTimeInAudioFrames,uint32 InOffset)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310634"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::Serialize

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 68 · prototype

```
bool FStreamedAudioChunkSeekTable::ISeekTableImpl::Serialize(FArchive & Ar)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310635"></a>

## FStreamedAudioChunkSeekTable::ISeekTableImpl::GetAt

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 69 · prototype

```
bool FStreamedAudioChunkSeekTable::ISeekTableImpl::GetAt(const uint32 InIndex,uint32 & OutOffset,uint32 & OutTime) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1310636"></a>

## FStreamedAudioChunkSeekTable::FStreamedAudioChunkSeekTable

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 77 · prototype

```
FStreamedAudioChunkSeekTable::FStreamedAudioChunkSeekTable(EChunkSeekTableMode InMode=EChunkSeekTableMode::ConstantSamplesPerEntry)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354627)

Комментарий исходника

```
Construct a seek-table. The mode determines the internal representation.

@param InMode Mode the table will operate in.
```

<a id="sym-1310637"></a>

## FStreamedAudioChunkSeekTable::Add

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 85 · function

```
void FStreamedAudioChunkSeekTable::Add(uint32 InTimeInAudioFrames,uint32 InOffset)
```

Передаёт управление Impl->Add с аргументами InTimeInAudioFrames,InOffset. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Impl->Add(InTimeInAudioFrames,InOffset)
```

<a id="sym-1310638"></a>

## FStreamedAudioChunkSeekTable::FindOffset

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 96 · function

```
uint32 FStreamedAudioChunkSeekTable::FindOffset(uint32 InTimeInAudioFrames) const
```

Возвращает результат Impl->FindOffset с аргументами InTimeInAudioFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Impl->FindOffset(InTimeInAudioFrames)
```

<a id="sym-1310639"></a>

## FStreamedAudioChunkSeekTable::FindTime

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 107 · function

```
uint32 FStreamedAudioChunkSeekTable::FindTime(uint32 InOffset) const
```

Возвращает результат Impl->FindTime с аргументами InOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Impl->FindTime(InOffset)
```

<a id="sym-1310640"></a>

## FStreamedAudioChunkSeekTable::Num

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 116 · function

```
int32 FStreamedAudioChunkSeekTable::Num() const
```

Возвращает результат Impl->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Impl->Num()
```

<a id="sym-1310641"></a>

## FStreamedAudioChunkSeekTable::Serialize

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 127 · prototype

```
bool FStreamedAudioChunkSeekTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354630)

Комментарий исходника

```
Serialize the table to/from the archive

@param Ar Archive to load/save
@return True on success, false on failure.
```

<a id="sym-1310642"></a>

## FStreamedAudioChunkSeekTable::Reset

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 133 · prototype

```
void FStreamedAudioChunkSeekTable::Reset()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354626)

Комментарий исходника

```
Empties the table
```

<a id="sym-1310643"></a>

## FStreamedAudioChunkSeekTable::GetAt

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 142 · function

```
bool FStreamedAudioChunkSeekTable::GetAt(const uint32 InIndex,uint32 & OutOffset,uint32 & OutTime) const
```

Возвращает результат Impl->GetAt с аргументами InIndex, OutOffset, OutTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Impl->GetAt(InIndex, OutOffset, OutTime)
```

<a id="sym-1310644"></a>

## FStreamedAudioChunkSeekTable::GetMagic

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 149 · prototype

```
uint32 FStreamedAudioChunkSeekTable::GetMagic()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354629)

<a id="sym-1310645"></a>

## FStreamedAudioChunkSeekTable::CreateImpl

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 150 · prototype

```
TUniquePtr<ISeekTableImpl> FStreamedAudioChunkSeekTable::CreateImpl(EChunkSeekTableMode InMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310646"></a>

## FStreamedAudioChunkSeekTable::SetMode

Source/Runtime/Engine/Classes/Sound/StreamedAudioChunkSeekTable.h, строка 152 · prototype

```
void FStreamedAudioChunkSeekTable::SetMode(EChunkSeekTableMode InMode)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354625)

<a id="sym-1310647"></a>

## UE::SVT::FHeader::FHeader

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 46 · prototype

```
UE::SVT::FHeader::FHeader()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310648"></a>

## UE::SVT::FHeader::FHeader

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 47 · prototype

```
UE::SVT::FHeader::FHeader(const FIntVector3 & AABBMin,const FIntVector3 & AABBMax,EPixelFormat FormatA,EPixelFormat FormatB,const FVector4f & FallbackValueA,const FVector4f & FallbackValueB)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353284)

<a id="sym-1310649"></a>

## UE::SVT::FHeader::UpdatePageTableFromGlobalNumMipLevels

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 53 · prototype

```
void UE::SVT::FHeader::UpdatePageTableFromGlobalNumMipLevels(int32 NumMipLevelsGlobal)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353285)

Комментарий исходника

```
PageTableVolumeAABBMin needs to be aligned to a power of two such that (PageTableVolumeAABBMin / pow(2, MipLevel)) results in an integer value for all mip levels. Otherwise we could end up
with higher mip levels that are shifted in world space (due to PageTableVolumeAABBMin getting rounded down for every mip level) and would therefore not have corresponding voxels for voxels of lower mip levels.
Such a shifted page table mip level causes clearly visible artifacts because the volume looks cut off where the page table ends.
This problem can be avoided by aligning PageTableVolumeAABBMin to pow(2, (NumMipLevelsGlobal - 1)), where NumMipLevelsGlobal is the maximum number of mip levels in the entire animated SVT sequence.
```

<a id="sym-1310650"></a>

## UE::SVT::FHeader::Validate

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 54 · prototype

```
bool UE::SVT::FHeader::Validate(bool bPrintToLog)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353286)

<a id="sym-1310651"></a>

## UE::SVT::FPageTopology::Reset

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 71 · prototype

```
void UE::SVT::FPageTopology::Reset()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353287)

<a id="sym-1310652"></a>

## UE::SVT::FPageTopology::Serialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 72 · prototype

```
void UE::SVT::FPageTopology::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353288)

<a id="sym-1310653"></a>

## UE::SVT::FPageTopology::NumPages

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 73 · function

```
uint32 UE::SVT::FPageTopology::NumPages() const
```

Возвращает результат PackedPageTableCoords.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает PackedPageTableCoords.Num()
```

<a id="sym-1310654"></a>

## UE::SVT::FPageTopology::IsValidPageIndex

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 74 · function

```
bool UE::SVT::FPageTopology::IsValidPageIndex(uint32 PageIndex) const
```

Возвращает результат PackedPageTableCoords.IsValidIndex с аргументами PageIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает PackedPageTableCoords.IsValidIndex(PageIndex)
```

<a id="sym-1310655"></a>

## UE::SVT::FPageTopology::GetTileRange

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 75 · prototype

```
void UE::SVT::FPageTopology::GetTileRange(uint32 PageOffset,uint32 PageCount,uint32 & OutTileOffset,uint32 & OutTileCount) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353289)

<a id="sym-1310656"></a>

## UE::SVT::FTileStreamingMetaData::Reset

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 141 · function

```
void UE::SVT::FTileStreamingMetaData::Reset()
```

AST · строки 141–146

```
143 Вызывает TileDataOffsets.Reset()
144 Вызывает NumVoxelsA.Reset()
145 Записывает в FirstStreamingTileIndex значение 0
```

<a id="sym-1310657"></a>

## UE::SVT::FTileStreamingMetaData::GetNumTiles

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 148 · function

```
uint32 UE::SVT::FTileStreamingMetaData::GetNumTiles() const
```

Возвращает результат NumVoxelsA.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает NumVoxelsA.Num()
```

<a id="sym-1310658"></a>

## UE::SVT::FTileStreamingMetaData::GetNumStreamingTiles

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 153 · function

```
uint32 UE::SVT::FTileStreamingMetaData::GetNumStreamingTiles() const
```

AST · строки 153–156

```
155 Возвращает GetNumTiles() - FirstStreamingTileIndex
```

<a id="sym-1310659"></a>

## UE::SVT::FTileStreamingMetaData::HasRootTile

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 158 · function

```
bool UE::SVT::FTileStreamingMetaData::HasRootTile() const
```

Результат определяет оператор > для левого операнда FirstStreamingTileIndex и правого операнда 0.

AST · строки 158–161

```
160 Возвращает FirstStreamingTileIndex > 0
```

<a id="sym-1310660"></a>

## UE::SVT::FTileStreamingMetaData::GetRootTileSize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 163 · function

```
uint32 UE::SVT::FTileStreamingMetaData::GetRootTileSize() const
```

AST · строки 163–166

```
165 Возвращает TileDataOffsets[FirstStreamingTileIndex] - TileDataOffsets[0]
```

<a id="sym-1310661"></a>

## UE::SVT::FTileStreamingMetaData::GetTileMemorySize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 168 · function

```
uint32 UE::SVT::FTileStreamingMetaData::GetTileMemorySize(uint32 TileIndex) const
```

AST · строки 168–171

```
170 Возвращает TileDataOffsets[TileIndex + 1] - TileDataOffsets[TileIndex]
```

<a id="sym-1310662"></a>

## UE::SVT::FTileStreamingMetaData::GetTileRangeMemoryOffsetSize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 173 · function

```
void UE::SVT::FTileStreamingMetaData::GetTileRangeMemoryOffsetSize(uint32 TileOffset,uint32 TileCount,uint32 & OutMemoryOffset,uint32 & OutMemorySize) const
```

AST · строки 173–180

```
175 Вызывает checkf(!(TileOffset < FirstStreamingTileIndex && (TileOffset + TileCount) > FirstStreamingTileIndex), TEXT("Tile range must not straddle the root tile and streaming tiles!"))
176 Объявляет — const uint32 RootTileSize = TileOffset < FirstStreamingTileIndex ? 0 : GetRootTileSize();
177 Записывает в OutMemoryOffset значение TileDataOffsets[TileOffset] - RootTileSize
178 Объявляет — const uint32 ReadEnd = TileDataOffsets[TileOffset + TileCount] - RootTileSize;
179 Записывает в OutMemorySize значение ReadEnd - OutMemoryOffset
```

<a id="sym-1310663"></a>

## UE::SVT::FTileStreamingMetaData::GetTileInfo

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 182 · prototype

```
FTileInfo UE::SVT::FTileStreamingMetaData::GetTileInfo(uint32 TileIndex,uint32 FormatSizeA,uint32 FormatSizeB) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353312)

<a id="sym-1310664"></a>

## UE::SVT::FTileStreamingMetaData::GetNumVoxelsInTileRange

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 184 · prototype

```
void UE::SVT::FTileStreamingMetaData::GetNumVoxelsInTileRange(uint32 TileOffset,uint32 TileCount,uint32 FormatSizeA,uint32 FormatSizeB,const TBitArray<> * OptionalValidTiles,uint32 & OutNumVoxelsA,uint32 & OutNumVoxelsB) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353313)

<a id="sym-1310665"></a>

## UE::SVT::FResources::Serialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 217 · prototype

```
void UE::SVT::FResources::Serialize(FArchive & Ar,UObject * Owner,bool bCooked)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353290)

Комментарий исходника

```
Called when serializing to/from DDC buffers and when serializing the owning USparseVolumeTextureFrame.
```

<a id="sym-1310666"></a>

## UE::SVT::FResources::HasStreamingData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 219 · prototype

```
bool UE::SVT::FResources::HasStreamingData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353291)

Комментарий исходника

```
Returns true if there are streamable mip levels.
```

<a id="sym-1310667"></a>

## UE::SVT::FResources::DropBulkData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 222 · prototype

```
void UE::SVT::FResources::DropBulkData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353292)

Комментарий исходника

```
Removes the StreamableMipLevels bulk data if it was successfully cached to DDC.
```

<a id="sym-1310668"></a>

## UE::SVT::FResources::HasBuildFromDDCError

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 223 · prototype

```
bool UE::SVT::FResources::HasBuildFromDDCError() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353293)

<a id="sym-1310669"></a>

## UE::SVT::FResources::SetHasBuildFromDDCError

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 224 · prototype

```
void UE::SVT::FResources::SetHasBuildFromDDCError(bool bHasError)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353294)

<a id="sym-1310670"></a>

## UE::SVT::FResources::RebuildBulkDataFromCacheAsync

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 226 · prototype

```
bool UE::SVT::FResources::RebuildBulkDataFromCacheAsync(const UObject * Owner,bool & bFailed)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353295)

Комментарий исходника

```
Fills StreamableMipLevels with data from DDC. Returns true when done.
```

<a id="sym-1310671"></a>

## UE::SVT::FResources::Build

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 228 · prototype

```
bool UE::SVT::FResources::Build(USparseVolumeTextureFrame * Owner,UE::Serialization::FEditorBulkData & SourceData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353296)

Комментарий исходника

```
Builds all the data from SourceData. Is called by Cache().
```

<a id="sym-1310672"></a>

## UE::SVT::FResources::Cache

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 230 · prototype

```
void UE::SVT::FResources::Cache(USparseVolumeTextureFrame * Owner,UE::Serialization::FEditorBulkData & SourceData,bool bLocalCachingOnly)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353297)

Комментарий исходника

```
Cache the built data to/from DDC. If bLocalCachingOnly is true, the read/write queries will only use the local DDC; otherwise the remote DDC will also be used.
```

<a id="sym-1310673"></a>

## UE::SVT::FResources::SetDefault

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 232 · prototype

```
void UE::SVT::FResources::SetDefault(EPixelFormat FormatA,EPixelFormat FormatB,const FVector4f & FallbackValueA,const FVector4f & FallbackValueB)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353300)

Комментарий исходника

```
Sets empty default data. This is used when caching/building is canceled but some form of valid data is needed.
```

<a id="sym-1310674"></a>

## UE::SVT::FResources::IsInitialState

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 245 · function

```
bool UE::SVT::FResources::IsInitialState(EDDCRebuildState State)
```

AST · строки 245–248

```
247 Возвращает State == EDDCRebuildState::Initial || State == EDDCRebuildState::InitialAfterFailed
```

<a id="sym-1310675"></a>

## UE::SVT::FResources::BeginRebuildBulkDataFromCache

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 252 · prototype

```
void UE::SVT::FResources::BeginRebuildBulkDataFromCache(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353301)

<a id="sym-1310676"></a>

## UE::SVT::FResources::EndRebuildBulkDataFromCache

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 253 · prototype

```
void UE::SVT::FResources::EndRebuildBulkDataFromCache()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353303)

<a id="sym-1310677"></a>

## UE::SVT::FResources::CompressTiles

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 256 · prototype

```
FTileStreamingMetaData UE::SVT::FResources::CompressTiles(const FPageTopology & Topology,const struct FDerivedTextureData & DerivedTextureData,TArray<uint8> & OutRootBulkData,TArray64<uint8> & OutStreamingBulkData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353304)

<a id="sym-1310678"></a>

## UE::SVT::FTextureRenderResources::GetHeader

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 264 · function

```
const FHeader & UE::SVT::FTextureRenderResources::GetHeader() const
```

Границы Ctags · строки 264–264

```
264 Вызывает check(IsInParallelRenderingThread())
264 Возвращает Header
```

<a id="sym-1310679"></a>

## UE::SVT::FTextureRenderResources::GetTileDataTextureResolution

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 265 · function

```
FIntVector3 UE::SVT::FTextureRenderResources::GetTileDataTextureResolution() const
```

AST · строки 265–265

```
265 Вызывает check(IsInParallelRenderingThread())
265 Возвращает TileDataTextureResolution
```

<a id="sym-1310680"></a>

## UE::SVT::FTextureRenderResources::GetFrameIndex

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 266 · function

```
int32 UE::SVT::FTextureRenderResources::GetFrameIndex() const
```

AST · строки 266–266

```
266 Вызывает check(IsInParallelRenderingThread())
266 Возвращает FrameIndex
```

<a id="sym-1310681"></a>

## UE::SVT::FTextureRenderResources::GetNumLogicalMipLevels

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 267 · function

```
int32 UE::SVT::FTextureRenderResources::GetNumLogicalMipLevels() const
```

AST · строки 267–267

```
267 Вызывает check(IsInParallelRenderingThread())
267 Возвращает NumLogicalMipLevels
```

<a id="sym-1310682"></a>

## UE::SVT::FTextureRenderResources::GetPageTableTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 268 · function

```
FRHITextureReference * UE::SVT::FTextureRenderResources::GetPageTableTexture() const
```

AST · строки 268–268

```
268 Вызывает check(IsInParallelRenderingThread())
268 Возвращает PageTableTextureReferenceRHI.GetReference()
```

<a id="sym-1310683"></a>

## UE::SVT::FTextureRenderResources::GetPhysicalTileDataATexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 269 · function

```
FRHITextureReference * UE::SVT::FTextureRenderResources::GetPhysicalTileDataATexture() const
```

AST · строки 269–269

```
269 Вызывает check(IsInParallelRenderingThread())
269 Возвращает PhysicalTileDataATextureReferenceRHI.GetReference()
```

<a id="sym-1310684"></a>

## UE::SVT::FTextureRenderResources::GetPhysicalTileDataBTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 270 · function

```
FRHITextureReference * UE::SVT::FTextureRenderResources::GetPhysicalTileDataBTexture() const
```

AST · строки 270–270

```
270 Вызывает check(IsInParallelRenderingThread())
270 Возвращает PhysicalTileDataBTextureReferenceRHI.GetReference()
```

<a id="sym-1310685"></a>

## UE::SVT::FTextureRenderResources::GetPackedUniforms

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 271 · prototype

```
void UE::SVT::FTextureRenderResources::GetPackedUniforms(FUintVector4 & OutPacked0,FUintVector4 & OutPacked1) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353307)

<a id="sym-1310686"></a>

## UE::SVT::FTextureRenderResources::SetGlobalVolumeResolution_GameThread

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 273 · prototype

```
void UE::SVT::FTextureRenderResources::SetGlobalVolumeResolution_GameThread(const FIntVector3 & GlobalVolumeResolution)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353308)

Комментарий исходника

```
Updates the GlobalVolumeResolution member in a thread-safe way.
```

<a id="sym-1310687"></a>

## UE::SVT::FTextureRenderResources::InitRHI

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 276 · prototype

```
void UE::SVT::FTextureRenderResources::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353310)

Комментарий исходника

```
~ Begin FRenderResource Interface.
```

<a id="sym-1310688"></a>

## UE::SVT::FTextureRenderResources::ReleaseRHI

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 277 · prototype

```
void UE::SVT::FTextureRenderResources::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353311)

<a id="sym-1310689"></a>

## operator <<

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 294 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::SVT::FHeader & Header)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353280)

<a id="sym-1310690"></a>

## operator <<

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 295 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::SVT::FPageTopology::FMip & Mip)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353281)

<a id="sym-1310691"></a>

## USparseVolumeTexture::USparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 314 · prototype

```
USparseVolumeTexture::USparseVolumeTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310692"></a>

## USparseVolumeTexture::~USparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 315 · prototype

```
USparseVolumeTexture::~USparseVolumeTexture()
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310693"></a>

## USparseVolumeTexture::GetSizeX

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 318 · function

```
int32 USparseVolumeTexture::GetSizeX() const
```

AST · строки 318–318

```
318 Возвращает GetVolumeResolution().X
```

<a id="sym-1310694"></a>

## USparseVolumeTexture::GetSizeY

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 321 · function

```
int32 USparseVolumeTexture::GetSizeY() const
```

AST · строки 321–321

```
321 Возвращает GetVolumeResolution().Y
```

<a id="sym-1310695"></a>

## USparseVolumeTexture::GetSizeZ

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 324 · function

```
int32 USparseVolumeTexture::GetSizeZ() const
```

AST · строки 324–324

```
324 Возвращает GetVolumeResolution().Z
```

<a id="sym-1310696"></a>

## USparseVolumeTexture::GetNumFrames

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 327 · function

```
int32 USparseVolumeTexture::GetNumFrames() const
```

AST · строки 327–327

```
327 Возвращает 0
```

<a id="sym-1310697"></a>

## USparseVolumeTexture::GetNumMipLevels

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 330 · function

```
int32 USparseVolumeTexture::GetNumMipLevels() const
```

AST · строки 330–330

```
330 Возвращает 0
```

<a id="sym-1310698"></a>

## USparseVolumeTexture::GetFrameTransform

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 333 · function

```
FTransform USparseVolumeTexture::GetFrameTransform() const
```

AST · строки 333–333

```
333 Возвращает FTransform::Identity
```

<a id="sym-1310699"></a>

## USparseVolumeTexture::GetVolumeResolution

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 335 · function

```
FIntVector USparseVolumeTexture::GetVolumeResolution() const
```

Возвращает результат FIntVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает FIntVector()
```

<a id="sym-1310700"></a>

## USparseVolumeTexture::GetFormat

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 336 · function

```
EPixelFormat USparseVolumeTexture::GetFormat(int32 AttributesIndex) const
```

AST · строки 336–336

```
336 Возвращает PF_Unknown
```

<a id="sym-1310701"></a>

## USparseVolumeTexture::GetFallbackValue

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 337 · function

```
FVector4f USparseVolumeTexture::GetFallbackValue(int32 AttributesIndex) const
```

Возвращает результат FVector4f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает FVector4f()
```

<a id="sym-1310702"></a>

## USparseVolumeTexture::GetTextureAddressX

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 338 · function

```
TextureAddress USparseVolumeTexture::GetTextureAddressX() const
```

AST · строки 338–338

```
338 Возвращает TA_Wrap
```

<a id="sym-1310703"></a>

## USparseVolumeTexture::GetTextureAddressY

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 339 · function

```
TextureAddress USparseVolumeTexture::GetTextureAddressY() const
```

AST · строки 339–339

```
339 Возвращает TA_Wrap
```

<a id="sym-1310704"></a>

## USparseVolumeTexture::GetTextureAddressZ

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 340 · function

```
TextureAddress USparseVolumeTexture::GetTextureAddressZ() const
```

AST · строки 340–340

```
340 Возвращает TA_Wrap
```

<a id="sym-1310705"></a>

## USparseVolumeTexture::GetTextureRenderResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 341 · function

```
const UE::SVT::FTextureRenderResources * USparseVolumeTexture::GetTextureRenderResources() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 341–341

```
341 Возвращает nullptr
```

<a id="sym-1310706"></a>

## USparseVolumeTexture::GetOptimalStreamingMipLevel

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 343 · prototype

```
float USparseVolumeTexture::GetOptimalStreamingMipLevel(const FBoxSphereBounds & Bounds,float MipBias) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353315)

Комментарий исходника

```
Computes the optimal mip level to stream the SVT at, based on projected screen space size and voxel resolution.
```

<a id="sym-1310707"></a>

## USparseVolumeTexture::GetUniformParameter

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 346 · function

```
FVector4 USparseVolumeTexture::GetUniformParameter(int32 Index) const
```

Возвращает результат FVector4 с аргументами ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает FVector4(ForceInitToZero)
```

<a id="sym-1310708"></a>

## USparseVolumeTexture::GetUniformParameterType

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 349 · prototype

```
UE::Shader::EValueType USparseVolumeTexture::GetUniformParameterType(int32 Index)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353316)

Комментарий исходника

```
Getter for the shader uniform parameter type with index as ESparseVolumeTextureShaderUniform.
```

<a id="sym-1310709"></a>

## USparseVolumeTexture::NotifyMaterials

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 359 · prototype

```
void USparseVolumeTexture::NotifyMaterials(const ENotifyMaterialsEffectOnShaders EffectOnShaders=ENotifyMaterialsEffectOnShaders::Default)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353317)

Комментарий исходника

```
Notify any loaded material instances that the texture has changed.
```

<a id="sym-1310710"></a>

## USparseVolumeTextureFrame::USparseVolumeTextureFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 374 · prototype

```
USparseVolumeTextureFrame::USparseVolumeTextureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310711"></a>

## USparseVolumeTextureFrame::~USparseVolumeTextureFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 375 · prototype

```
USparseVolumeTextureFrame::~USparseVolumeTextureFrame()
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310712"></a>

## USparseVolumeTextureFrame::GetFrameAndIssueStreamingRequest

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 386 · prototype

```
USparseVolumeTextureFrame * USparseVolumeTextureFrame::GetFrameAndIssueStreamingRequest(USparseVolumeTexture * SparseVolumeTexture,uint32 StreamingInstanceKey,float FrameRate,float FrameIndex,float MipLevel,bool bBlocking,bool bHasValidFrameRate)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353319)

Комментарий исходника

```
Retrieves a frame from the given SparseVolumeTexture and also issues a streaming request for it.
StreamingInstanceKey can be any arbitrary value that is suitable to keep track of the source of requests for a given SVT. This key is used internally to associate
incoming requests with prior requests issued for the same SVT. A good value to pass here might be the pointer of the component the SVT is used within.
FrameRate is an optional argument which helps to more accurately predict the required bandwidth when using non-blocking requests.
FrameIndex is of float type so that the streaming system can use the fractional part to more easily keep track of playback speed and direction (forward/reverse playback).
MipLevel is the lowest mip level that the caller intends to use but does not guarantee that the mip is actually resident.
If bBlocking is true, DDC streaming requests will block on completion, guaranteeing that the requested frame will have been streamed in after the next streaming system update.
If streaming cooked data from disk, the highest priority will be used, but no guarantee is given.
if bHasValidFrameRate is true, the FrameRate argument will be use to predict the required streaming IO bandwidth.
```

<a id="sym-1310713"></a>

## USparseVolumeTextureFrame::Initialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 388 · prototype

```
bool USparseVolumeTextureFrame::Initialize(USparseVolumeTexture * InOwner,int32 InFrameIndex,const FTransform & InFrameTransform,UE::SVT::FTextureData & UncookedFrame)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353320)

<a id="sym-1310714"></a>

## USparseVolumeTextureFrame::GetFrameIndex

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 389 · function

```
int32 USparseVolumeTextureFrame::GetFrameIndex() const
```

AST · строки 389–389

```
389 Возвращает FrameIndex
```

<a id="sym-1310715"></a>

## USparseVolumeTextureFrame::GetResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 390 · function

```
UE::SVT::FResources * USparseVolumeTextureFrame::GetResources()
```

Применяет унарный оператор & к Resources и возвращает результат.

AST · строки 390–390

```
390 Возвращает &Resources
```

<a id="sym-1310716"></a>

## USparseVolumeTextureFrame::CreateTextureRenderResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 392 · prototype

```
bool USparseVolumeTextureFrame::CreateTextureRenderResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353321)

Комментарий исходника

```
Creates TextureRenderResources if they don't already exist. Returns false if they already existed.
```

<a id="sym-1310717"></a>

## USparseVolumeTextureFrame::Cache

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 396 · prototype

```
void USparseVolumeTextureFrame::Cache(bool bSkipDDCAndSetResourcesToDefault)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353333)

Комментарий исходника

```
Caches the derived data (FResources) of this frame to/from DDC and ensures that FTextureRenderResources exists.
```

<a id="sym-1310718"></a>

## USparseVolumeTextureFrame::PostLoad

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 400 · prototype

```
void USparseVolumeTextureFrame::PostLoad()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353322)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310719"></a>

## USparseVolumeTextureFrame::FinishDestroy

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 401 · prototype

```
void USparseVolumeTextureFrame::FinishDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353323)

<a id="sym-1310720"></a>

## USparseVolumeTextureFrame::BeginDestroy

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 402 · prototype

```
void USparseVolumeTextureFrame::BeginDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353324)

<a id="sym-1310721"></a>

## USparseVolumeTextureFrame::Serialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 403 · prototype

```
void USparseVolumeTextureFrame::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353326)

<a id="sym-1310722"></a>

## USparseVolumeTextureFrame::GetResourceSizeEx

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 404 · prototype

```
void USparseVolumeTextureFrame::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353327)

<a id="sym-1310723"></a>

## USparseVolumeTextureFrame::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 406 · prototype

```
void USparseVolumeTextureFrame::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353328)

<a id="sym-1310724"></a>

## USparseVolumeTextureFrame::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 407 · prototype

```
bool USparseVolumeTextureFrame::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353329)

<a id="sym-1310725"></a>

## USparseVolumeTextureFrame::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 408 · prototype

```
void USparseVolumeTextureFrame::WillNeverCacheCookedPlatformDataAgain()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353330)

<a id="sym-1310726"></a>

## USparseVolumeTextureFrame::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 409 · prototype

```
void USparseVolumeTextureFrame::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353331)

<a id="sym-1310727"></a>

## USparseVolumeTextureFrame::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 410 · prototype

```
void USparseVolumeTextureFrame::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353332)

<a id="sym-1310728"></a>

## USparseVolumeTextureFrame::GetNumFrames

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 415 · function

```
int32 USparseVolumeTextureFrame::GetNumFrames() const
```

AST · строки 415–415

```
415 Возвращает 1
```

<a id="sym-1310729"></a>

## USparseVolumeTextureFrame::GetNumMipLevels

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 416 · function

```
int32 USparseVolumeTextureFrame::GetNumMipLevels() const
```

Возвращает результат Owner->GetNumMipLevels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает Owner->GetNumMipLevels()
```

<a id="sym-1310730"></a>

## USparseVolumeTextureFrame::GetFrameTransform

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 417 · function

```
FTransform USparseVolumeTextureFrame::GetFrameTransform() const
```

AST · строки 417–417

```
417 Возвращает Transform
```

<a id="sym-1310731"></a>

## USparseVolumeTextureFrame::GetVolumeResolution

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 418 · function

```
FIntVector USparseVolumeTextureFrame::GetVolumeResolution() const
```

Возвращает результат Owner->GetVolumeResolution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает Owner->GetVolumeResolution()
```

<a id="sym-1310732"></a>

## USparseVolumeTextureFrame::GetFormat

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 419 · function

```
EPixelFormat USparseVolumeTextureFrame::GetFormat(int32 AttributesIndex) const
```

Возвращает результат Owner->GetFormat с аргументами AttributesIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–419

```
419 Возвращает Owner->GetFormat(AttributesIndex)
```

<a id="sym-1310733"></a>

## USparseVolumeTextureFrame::GetFallbackValue

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 420 · function

```
FVector4f USparseVolumeTextureFrame::GetFallbackValue(int32 AttributesIndex) const
```

Возвращает результат Owner->GetFallbackValue с аргументами AttributesIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает Owner->GetFallbackValue(AttributesIndex)
```

<a id="sym-1310734"></a>

## USparseVolumeTextureFrame::GetTextureAddressX

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 421 · function

```
TextureAddress USparseVolumeTextureFrame::GetTextureAddressX() const
```

Возвращает результат Owner->GetTextureAddressX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает Owner->GetTextureAddressX()
```

<a id="sym-1310735"></a>

## USparseVolumeTextureFrame::GetTextureAddressY

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 422 · function

```
TextureAddress USparseVolumeTextureFrame::GetTextureAddressY() const
```

Возвращает результат Owner->GetTextureAddressY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает Owner->GetTextureAddressY()
```

<a id="sym-1310736"></a>

## USparseVolumeTextureFrame::GetTextureAddressZ

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 423 · function

```
TextureAddress USparseVolumeTextureFrame::GetTextureAddressZ() const
```

Возвращает результат Owner->GetTextureAddressZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает Owner->GetTextureAddressZ()
```

<a id="sym-1310737"></a>

## USparseVolumeTextureFrame::GetTextureRenderResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 424 · function

```
const UE::SVT::FTextureRenderResources * USparseVolumeTextureFrame::GetTextureRenderResources() const
```

AST · строки 424–424

```
424 Возвращает TextureRenderResources
```

<a id="sym-1310738"></a>

## UStreamableSparseVolumeTexture::UStreamableSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 521 · prototype

```
UStreamableSparseVolumeTexture::UStreamableSparseVolumeTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310739"></a>

## UStreamableSparseVolumeTexture::~UStreamableSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 522 · prototype

```
UStreamableSparseVolumeTexture::~UStreamableSparseVolumeTexture()
```

Явное объявление · строки 522–522

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310740"></a>

## UStreamableSparseVolumeTexture::BeginInitialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 527 · prototype

```
bool UStreamableSparseVolumeTexture::BeginInitialize(int32 NumExpectedFrames)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353335)

Комментарий исходника

```
Multi-phase initialization: Call BeginInitialize(), then call AppendFrame() for each frame to add and then finish initialization with a call to EndInitialize().
The NumExpectedFrames parameter on BeginInitialize() just serves as a potential optimization to reserve memory for the frames to be appended
and doesn't need to match the exact number if it is not known at the time.
```

<a id="sym-1310741"></a>

## UStreamableSparseVolumeTexture::AppendFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 528 · prototype

```
bool UStreamableSparseVolumeTexture::AppendFrame(UE::SVT::FTextureData & UncookedFrame,const FTransform & FrameTransform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353336)

<a id="sym-1310742"></a>

## UStreamableSparseVolumeTexture::EndInitialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 529 · prototype

```
bool UStreamableSparseVolumeTexture::EndInitialize()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353337)

<a id="sym-1310743"></a>

## UStreamableSparseVolumeTexture::Initialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 532 · prototype

```
bool UStreamableSparseVolumeTexture::Initialize(const TArrayView<UE::SVT::FTextureData> & UncookedData,const TArrayView<FTransform> & FrameTransforms)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353338)

Комментарий исходника

```
Convenience function wrapping the multi-phase initialization functions above
```

<a id="sym-1310744"></a>

## UStreamableSparseVolumeTexture::GetFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 534 · function

```
USparseVolumeTextureFrame * UStreamableSparseVolumeTexture::GetFrame(int32 FrameIndex) const
```

AST · строки 534–534

```
534 Возвращает Frames.IsValidIndex(FrameIndex) ? Frames[FrameIndex] : nullptr
```

<a id="sym-1310745"></a>

## UStreamableSparseVolumeTexture::PostInitProperties

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 537 · prototype

```
void UStreamableSparseVolumeTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353339)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310746"></a>

## UStreamableSparseVolumeTexture::PostLoad

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 538 · prototype

```
void UStreamableSparseVolumeTexture::PostLoad()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353340)

<a id="sym-1310747"></a>

## UStreamableSparseVolumeTexture::FinishDestroy

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 539 · prototype

```
void UStreamableSparseVolumeTexture::FinishDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353341)

<a id="sym-1310748"></a>

## UStreamableSparseVolumeTexture::BeginDestroy

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 540 · prototype

```
void UStreamableSparseVolumeTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353342)

<a id="sym-1310749"></a>

## UStreamableSparseVolumeTexture::Serialize

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 541 · prototype

```
void UStreamableSparseVolumeTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353343)

<a id="sym-1310750"></a>

## UStreamableSparseVolumeTexture::PostEditChangeProperty

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 543 · prototype

```
void UStreamableSparseVolumeTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353344)

<a id="sym-1310751"></a>

## UStreamableSparseVolumeTexture::GetResourceSizeEx

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 545 · prototype

```
void UStreamableSparseVolumeTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353345)

<a id="sym-1310752"></a>

## UStreamableSparseVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 546 · prototype

```
void UStreamableSparseVolumeTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353347)

<a id="sym-1310753"></a>

## UStreamableSparseVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 548 · prototype

```
void UStreamableSparseVolumeTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353346)

<a id="sym-1310754"></a>

## UStreamableSparseVolumeTexture::AddAssetUserData

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 552 · prototype

```
void UStreamableSparseVolumeTexture::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353348)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1310755"></a>

## UStreamableSparseVolumeTexture::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 553 · prototype

```
void UStreamableSparseVolumeTexture::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353350)

<a id="sym-1310756"></a>

## UStreamableSparseVolumeTexture::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 554 · prototype

```
UAssetUserData * UStreamableSparseVolumeTexture::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353349)

<a id="sym-1310757"></a>

## UStreamableSparseVolumeTexture::GetAssetUserDataArray

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 555 · prototype

```
const TArray<UAssetUserData * > * UStreamableSparseVolumeTexture::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353351)

<a id="sym-1310758"></a>

## UStreamableSparseVolumeTexture::GetNumFrames

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 559 · function

```
int32 UStreamableSparseVolumeTexture::GetNumFrames() const
```

Возвращает результат Frames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает Frames.Num()
```

<a id="sym-1310759"></a>

## UStreamableSparseVolumeTexture::GetNumMipLevels

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 560 · function

```
int32 UStreamableSparseVolumeTexture::GetNumMipLevels() const
```

AST · строки 560–560

```
560 Возвращает NumMipLevels
```

<a id="sym-1310760"></a>

## UStreamableSparseVolumeTexture::GetFrameTransform

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 561 · function

```
FTransform UStreamableSparseVolumeTexture::GetFrameTransform() const
```

AST · строки 561–561

```
561 Возвращает Frames.IsEmpty() ? FTransform::Identity : Frames[0]->GetFrameTransform()
```

<a id="sym-1310761"></a>

## UStreamableSparseVolumeTexture::GetVolumeResolution

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 562 · function

```
FIntVector UStreamableSparseVolumeTexture::GetVolumeResolution() const
```

AST · строки 562–562

```
562 Возвращает VolumeResolution
```

<a id="sym-1310762"></a>

## UStreamableSparseVolumeTexture::GetFormat

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 563 · function

```
EPixelFormat UStreamableSparseVolumeTexture::GetFormat(int32 AttributesIndex) const
```

AST с фрагментами · строки 563–563

```
563 Вызывает check(AttributesIndex >= 0 && AttributesIndex < 2)
563 Возвращает AttributesIndex == 0 ? FormatA : FormatB
```

<a id="sym-1310763"></a>

## UStreamableSparseVolumeTexture::GetFallbackValue

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 564 · function

```
FVector4f UStreamableSparseVolumeTexture::GetFallbackValue(int32 AttributesIndex) const
```

AST с фрагментами · строки 564–564

```
564 Вызывает check(AttributesIndex >= 0 && AttributesIndex < 2)
564 Возвращает AttributesIndex == 0 ? FallbackValueA : FallbackValueB
```

<a id="sym-1310764"></a>

## UStreamableSparseVolumeTexture::GetTextureAddressX

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 565 · function

```
TextureAddress UStreamableSparseVolumeTexture::GetTextureAddressX() const
```

AST · строки 565–565

```
565 Возвращает AddressX
```

<a id="sym-1310765"></a>

## UStreamableSparseVolumeTexture::GetTextureAddressY

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 566 · function

```
TextureAddress UStreamableSparseVolumeTexture::GetTextureAddressY() const
```

AST · строки 566–566

```
566 Возвращает AddressY
```

<a id="sym-1310766"></a>

## UStreamableSparseVolumeTexture::GetTextureAddressZ

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 567 · function

```
TextureAddress UStreamableSparseVolumeTexture::GetTextureAddressZ() const
```

AST · строки 567–567

```
567 Возвращает AddressZ
```

<a id="sym-1310767"></a>

## UStreamableSparseVolumeTexture::GetTextureRenderResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 568 · function

```
const UE::SVT::FTextureRenderResources * UStreamableSparseVolumeTexture::GetTextureRenderResources() const
```

AST · строки 568–568

```
568 Возвращает Frames.IsEmpty() ? nullptr : Frames[0]->GetTextureRenderResources()
```

<a id="sym-1310768"></a>

## UStreamableSparseVolumeTexture::OnAssetsAddExtraObjectsToDelete

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 573 · prototype

```
void UStreamableSparseVolumeTexture::OnAssetsAddExtraObjectsToDelete(TArray<UObject * > & ObjectsToDelete)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353352)

<a id="sym-1310769"></a>

## UStreamableSparseVolumeTexture::OnAddExtraObjectsToDelete

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 574 · prototype

```
void UStreamableSparseVolumeTexture::OnAddExtraObjectsToDelete(const TArray<UObject * > & InObjectsToDelete,TSet<UObject * > & OutSecondaryObjects)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353353)

<a id="sym-1310770"></a>

## UStreamableSparseVolumeTexture::RecacheFrames

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 603 · prototype

```
void UStreamableSparseVolumeTexture::RecacheFrames()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353354)

Комментарий исходника

```
Ensures all frames have derived data (based on the source data and the current settings like TextureAddress modes etc.) cached to DDC and are ready for rendering.
Disconnects this SVT from the streaming manager, calls Cache() on all frames and finally connects to FStreamingManager again.
```

<a id="sym-1310771"></a>

## UStreamableSparseVolumeTexture::ShouldRegisterDelegates

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 608 · prototype

```
bool UStreamableSparseVolumeTexture::ShouldRegisterDelegates()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353355)

<a id="sym-1310772"></a>

## UStreamableSparseVolumeTexture::RegisterEditorDelegates

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 609 · prototype

```
void UStreamableSparseVolumeTexture::RegisterEditorDelegates()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353356)

<a id="sym-1310773"></a>

## UStreamableSparseVolumeTexture::UnregisterEditorDelegates

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 610 · prototype

```
void UStreamableSparseVolumeTexture::UnregisterEditorDelegates()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353357)

<a id="sym-1310774"></a>

## UStaticSparseVolumeTexture::UStaticSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 622 · prototype

```
UStaticSparseVolumeTexture::UStaticSparseVolumeTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310775"></a>

## UStaticSparseVolumeTexture::~UStaticSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 623 · prototype

```
UStaticSparseVolumeTexture::~UStaticSparseVolumeTexture()
```

Явное объявление · строки 623–623

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310776"></a>

## UStaticSparseVolumeTexture::AppendFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 627 · prototype

```
bool UStaticSparseVolumeTexture::AppendFrame(UE::SVT::FTextureData & UncookedFrame,const FTransform & InFrameTransform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353359)

Комментарий исходника

```
~ Begin UStreamableSparseVolumeTexture Interface.
Override AppendFrame() to ensure that there is never more than a single frame in a static SVT
```

<a id="sym-1310777"></a>

## UStaticSparseVolumeTexture::GetNumFrames

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 631 · function

```
int32 UStaticSparseVolumeTexture::GetNumFrames() const
```

AST · строки 631–631

```
631 Возвращает 1
```

<a id="sym-1310778"></a>

## UAnimatedSparseVolumeTexture::UAnimatedSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 645 · prototype

```
UAnimatedSparseVolumeTexture::UAnimatedSparseVolumeTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310779"></a>

## UAnimatedSparseVolumeTexture::~UAnimatedSparseVolumeTexture

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 646 · prototype

```
UAnimatedSparseVolumeTexture::~UAnimatedSparseVolumeTexture()
```

Явное объявление · строки 646–646

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310780"></a>

## UAnimatedSparseVolumeTexture::GetTextureRenderResources

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 649 · function

```
const UE::SVT::FTextureRenderResources * UAnimatedSparseVolumeTexture::GetTextureRenderResources() const
```

AST · строки 649–649

```
649 Возвращает Frames.IsValidIndex(PreviewFrameIndex) ? Frames[PreviewFrameIndex]->GetTextureRenderResources() : nullptr
```

<a id="sym-1310781"></a>

## UAnimatedSparseVolumeTextureController::UAnimatedSparseVolumeTextureController

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 682 · prototype

```
UAnimatedSparseVolumeTextureController::UAnimatedSparseVolumeTextureController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1310782"></a>

## UAnimatedSparseVolumeTextureController::~UAnimatedSparseVolumeTextureController

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 683 · prototype

```
UAnimatedSparseVolumeTextureController::~UAnimatedSparseVolumeTextureController()
```

Явное объявление · строки 683–683

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1310783"></a>

## UAnimatedSparseVolumeTextureController::Play

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 686 · prototype

```
void UAnimatedSparseVolumeTextureController::Play()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353362)

<a id="sym-1310784"></a>

## UAnimatedSparseVolumeTextureController::Pause

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 689 · prototype

```
void UAnimatedSparseVolumeTextureController::Pause()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353363)

<a id="sym-1310785"></a>

## UAnimatedSparseVolumeTextureController::Stop

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 692 · prototype

```
void UAnimatedSparseVolumeTextureController::Stop()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353364)

<a id="sym-1310786"></a>

## UAnimatedSparseVolumeTextureController::Update

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 695 · prototype

```
void UAnimatedSparseVolumeTextureController::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353365)

<a id="sym-1310787"></a>

## UAnimatedSparseVolumeTextureController::GetFractionalFrameIndex

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 698 · prototype

```
float UAnimatedSparseVolumeTextureController::GetFractionalFrameIndex()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353366)

<a id="sym-1310788"></a>

## UAnimatedSparseVolumeTextureController::GetFrameByIndex

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 701 · prototype

```
USparseVolumeTextureFrame * UAnimatedSparseVolumeTextureController::GetFrameByIndex(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353367)

<a id="sym-1310789"></a>

## UAnimatedSparseVolumeTextureController::GetCurrentFrame

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 704 · prototype

```
USparseVolumeTextureFrame * UAnimatedSparseVolumeTextureController::GetCurrentFrame()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353368)

<a id="sym-1310790"></a>

## UAnimatedSparseVolumeTextureController::GetCurrentFramesForInterpolation

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 707 · prototype

```
void UAnimatedSparseVolumeTextureController::GetCurrentFramesForInterpolation(USparseVolumeTextureFrame * & Frame0,USparseVolumeTextureFrame * & Frame1,float & LerpAlpha)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353369)

<a id="sym-1310791"></a>

## UAnimatedSparseVolumeTextureController::GetDuration

Source/Runtime/Engine/Classes/SparseVolumeTexture/SparseVolumeTexture.h, строка 710 · prototype

```
float UAnimatedSparseVolumeTextureController::GetDuration()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353370)

<a id="sym-1310792"></a>

## FExternalToolDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 23 · prototype

```
FExternalToolDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310793"></a>

## FImportFactorySettingValues::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 56 · prototype

```
FImportFactorySettingValues::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310794"></a>

## FEditorImportExportTestDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 74 · prototype

```
FEditorImportExportTestDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310795"></a>

## FEditorImportWorkflowDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 99 · prototype

```
FEditorImportWorkflowDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310796"></a>

## FBuildPromotionImportWorkflowSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 116 · prototype

```
FBuildPromotionImportWorkflowSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310797"></a>

## FBuildPromotionOpenAssetSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 169 · prototype

```
FBuildPromotionOpenAssetSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310798"></a>

## FBuildPromotionNewProjectSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 202 · prototype

```
FBuildPromotionNewProjectSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310799"></a>

## FMaterialEditorPromotionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 219 · prototype

```
FMaterialEditorPromotionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310800"></a>

## FParticleEditorPromotionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 242 · prototype

```
FParticleEditorPromotionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310801"></a>

## FBlueprintEditorPromotionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 255 · prototype

```
FBlueprintEditorPromotionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310802"></a>

## FBuildPromotionTestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 277 · prototype

```
FBuildPromotionTestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310803"></a>

## FEditorMapPerformanceTestDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 306 · prototype

```
FEditorMapPerformanceTestDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310804"></a>

## FLaunchOnTestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Tests/AutomationTestSettings.h, строка 323 · prototype

```
FLaunchOnTestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310805"></a>

## FCopyCompressCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Classes/VT/CopyCompressShader.h, строка 14 · prototype

```
FCopyCompressCS::DECLARE_GLOBAL_SHADER(FCopyCompressCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1310806"></a>

## FCopyCompressCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Classes/VT/CopyCompressShader.h, строка 15 · prototype

```
FCopyCompressCS::SHADER_USE_PARAMETER_STRUCT(FCopyCompressCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1310807"></a>

## FCopyCompressCS::SHADER_PARAMETER_SRV

Source/Runtime/Engine/Classes/VT/CopyCompressShader.h, строка 18 · prototype

```
FParameters, FCopyCompressCS::SHADER_PARAMETER_SRV(Texture2D,SourceTextureA)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-1310808"></a>

## FCopyCompressCS::GetCompressionPermutation

Source/Runtime/Engine/Classes/VT/CopyCompressShader.h, строка 38 · function

```
int32 FCopyCompressCS::GetCompressionPermutation(EPixelFormat InFormat)
```

AST · строки 38–42

```
40 Объявляет — const EPixelFormat CompressedFormats[] = { PF_DXT1, PF_DXT5, PF_BC4, PF_BC5, PF_BC6H, PF_BC7 };
41 Возвращает MakeArrayView(CompressedFormats).Find(InFormat) + 1
```

<a id="sym-1310809"></a>

## ULightMapVirtualTexture2D::SetLayerForType

Source/Runtime/Engine/Classes/VT/LightmapVirtualTexture.h, строка 28 · prototype

```
void ULightMapVirtualTexture2D::SetLayerForType(ELightMapVirtualTextureType InType,uint8 InLayer)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359797)

<a id="sym-1310810"></a>

## ULightMapVirtualTexture2D::GetLayerForType

Source/Runtime/Engine/Classes/VT/LightmapVirtualTexture.h, строка 29 · prototype

```
uint32 ULightMapVirtualTexture2D::GetLayerForType(ELightMapVirtualTextureType InType) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359798)

<a id="sym-1310811"></a>

## ULightMapVirtualTexture2D::HasLayerForType

Source/Runtime/Engine/Classes/VT/LightmapVirtualTexture.h, строка 31 · function

```
bool ULightMapVirtualTexture2D::HasLayerForType(ELightMapVirtualTextureType InType) const
```

AST · строки 31–31

```
31 Возвращает GetLayerForType(InType) != ~0u
```

<a id="sym-1310812"></a>

## UMeshPaintVirtualTexture::GetVirtualTextureBuildSettings

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 26 · prototype

```
void UMeshPaintVirtualTexture::GetVirtualTextureBuildSettings(FVirtualTextureBuildSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359818)

Комментарий исходника

```
~ Begin UTexture Interface.
```

<a id="sym-1310813"></a>

## UMeshPaintVirtualTexture::UpdateResourceWithParams

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 27 · prototype

```
void UMeshPaintVirtualTexture::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359819)

<a id="sym-1310814"></a>

## UMeshPaintVirtualTexture::IsVirtualTexturedWithSinglePhysicalPool

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 28 · function

```
bool UMeshPaintVirtualTexture::IsVirtualTexturedWithSinglePhysicalPool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1310815"></a>

## UMeshPaintVirtualTexture::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 31 · prototype

```
void UMeshPaintVirtualTexture::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359820)

<a id="sym-1310816"></a>

## UMeshPaintVirtualTexture::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 32 · prototype

```
bool UMeshPaintVirtualTexture::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359821)

<a id="sym-1310817"></a>

## UMeshPaintVirtualTexture::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 33 · prototype

```
void UMeshPaintVirtualTexture::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359822)

<a id="sym-1310818"></a>

## UMeshPaintVirtualTexture::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 38 · prototype

```
UMeshPaintVirtualTexture::DECLARE_MULTICAST_DELEGATE(FOnResourceUpdated)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnResourceUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1310819"></a>

## UMeshPaintVirtualTexture::GetOnResourceUpdated

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 39 · function

```
FOnResourceUpdated & UMeshPaintVirtualTexture::GetOnResourceUpdated()
```

Границы Ctags · строки 39–39

```
39 Возвращает OnResourceUpdated
```

<a id="sym-1310820"></a>

## MeshPaintVirtualTexture::IsSupported

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 49 · prototype

```
bool MeshPaintVirtualTexture::IsSupported(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359800)

Комментарий исходника

```
Returns per platform support of mesh paint virtual textures.
```

<a id="sym-1310821"></a>

## MeshPaintVirtualTexture::IsSupported

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 51 · prototype

```
bool MeshPaintVirtualTexture::IsSupported(ITargetPlatform const * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359801)

Комментарий исходника

```
Returns per target platform support of mesh paint virtual textures. (This combines the ShaderPlatform results for a TargetPlatform).
```

<a id="sym-1310822"></a>

## MeshPaintVirtualTexture::GetDefaultFallbackColor

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 54 · function

```
uint32 MeshPaintVirtualTexture::GetDefaultFallbackColor()
```

AST · строки 54–54

```
54 Возвращает 0xFFFFFFFF
```

<a id="sym-1310823"></a>

## MeshPaintVirtualTexture::GetAlignedTextureSize

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 57 · prototype

```
uint32 MeshPaintVirtualTexture::GetAlignedTextureSize(int32 InSize)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359807)

Комментарий исходника

```
Returns the passed in size after it is rounded up meet any size constraints.
```

<a id="sym-1310824"></a>

## MeshPaintVirtualTexture::GetDefaultTextureSize

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 59 · prototype

```
uint32 MeshPaintVirtualTexture::GetDefaultTextureSize(int32 InNumVertices)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359808)

Комментарий исходника

```
Returns the default texture size to use for a mesh based on the number of vertices.
```

<a id="sym-1310825"></a>

## MeshPaintVirtualTexture::GetTextureDescriptor

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 65 · prototype

```
FUintVector2 MeshPaintVirtualTexture::GetTextureDescriptor(FTextureResource * InTextureResource,uint32 InOptionalCoordinateIndex=0)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359816)

Комментарий исходника

```
Get the 2 dword texture descriptor from texture resource. 
Will return a null descriptor if the texture resource is not from a UMeshPaintVirtualTexture.
```

<a id="sym-1310826"></a>

## MeshPaintVirtualTexture::GetUniformParams

Source/Runtime/Engine/Classes/VT/MeshPaintVirtualTexture.h, строка 76 · prototype

```
FUniformParams MeshPaintVirtualTexture::GetUniformParams()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359815)

Комментарий исходника

```
Get the global scene view parameters shared by all UMeshPaintVirtualTexture objects.
```

<a id="sym-1310827"></a>

## URuntimeVirtualTexture::~URuntimeVirtualTexture

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 20 · prototype

```
URuntimeVirtualTexture::~URuntimeVirtualTexture()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359842)

<a id="sym-1310828"></a>

## URuntimeVirtualTexture::GetMaterialType

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 103 · function

```
ERuntimeVirtualTextureMaterialType URuntimeVirtualTexture::GetMaterialType() const
```

AST · строки 103–103

```
103 Возвращает MaterialType
```

<a id="sym-1310829"></a>

## URuntimeVirtualTexture::GetTileCount

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 107 · function

```
int32 URuntimeVirtualTexture::GetTileCount() const
```

Возвращает результат GetClampedTileCount с аргументами TileCount, bAdaptive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает GetClampedTileCount(TileCount, bAdaptive)
```

<a id="sym-1310830"></a>

## URuntimeVirtualTexture::GetClampedTileCount

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 108 · function

```
int32 URuntimeVirtualTexture::GetClampedTileCount(int32 InTileCount,bool InAdaptive)
```

AST · строки 108–108

```
108 Возвращает 1 << FMath::Clamp(InTileCount, 0, GetMaxTileCountLog2(InAdaptive))
```

<a id="sym-1310831"></a>

## URuntimeVirtualTexture::GetMaxTileCountLog2

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 109 · prototype

```
int32 URuntimeVirtualTexture::GetMaxTileCountLog2(bool InAdaptive)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359843)

<a id="sym-1310832"></a>

## URuntimeVirtualTexture::GetTileSize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 112 · function

```
int32 URuntimeVirtualTexture::GetTileSize() const
```

Возвращает результат GetClampedTileSize с аргументами TileSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает GetClampedTileSize(TileSize)
```

<a id="sym-1310833"></a>

## URuntimeVirtualTexture::GetClampedTileSize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 113 · function

```
int32 URuntimeVirtualTexture::GetClampedTileSize(int32 InTileSize)
```

AST · строки 113–113

```
113 Возвращает 1 << FMath::Clamp(InTileSize + 6, 6, 10)
```

<a id="sym-1310834"></a>

## URuntimeVirtualTexture::GetTileBorderSize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 116 · function

```
int32 URuntimeVirtualTexture::GetTileBorderSize() const
```

AST · строки 116–116

```
116 Возвращает 2 * FMath::Clamp(TileBorderSize, 0, 4)
```

<a id="sym-1310835"></a>

## URuntimeVirtualTexture::GetSize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 120 · function

```
int32 URuntimeVirtualTexture::GetSize() const
```

AST · строки 120–120

```
120 Возвращает GetTileCount() * GetTileSize()
```

<a id="sym-1310836"></a>

## URuntimeVirtualTexture::GetPageTableSize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 123 · prototype

```
int32 URuntimeVirtualTexture::GetPageTableSize() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359844)

Комментарий исходника

```
Public getter for virtual texture page table size. This is only different from GetTileCount() when using an adaptive page table.
```

<a id="sym-1310837"></a>

## URuntimeVirtualTexture::GetCompressTextures

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 126 · function

```
bool URuntimeVirtualTexture::GetCompressTextures() const
```

AST · строки 126–126

```
126 Возвращает bCompressTextures
```

<a id="sym-1310838"></a>

## URuntimeVirtualTexture::GetClearTextures

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 128 · function

```
bool URuntimeVirtualTexture::GetClearTextures() const
```

AST · строки 128–128

```
128 Возвращает bClearTextures
```

<a id="sym-1310839"></a>

## URuntimeVirtualTexture::GetSinglePhysicalSpace

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 130 · function

```
bool URuntimeVirtualTexture::GetSinglePhysicalSpace() const
```

AST · строки 130–130

```
130 Возвращает bSinglePhysicalSpace
```

<a id="sym-1310840"></a>

## URuntimeVirtualTexture::GetPrivateSpace

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 132 · function

```
bool URuntimeVirtualTexture::GetPrivateSpace() const
```

AST · строки 132–132

```
132 Возвращает bPrivateSpace
```

<a id="sym-1310841"></a>

## URuntimeVirtualTexture::GetAdaptivePageTable

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 134 · function

```
bool URuntimeVirtualTexture::GetAdaptivePageTable() const
```

AST · строки 134–134

```
134 Возвращает bAdaptive
```

<a id="sym-1310842"></a>

## URuntimeVirtualTexture::GetContinuousUpdate

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 136 · function

```
bool URuntimeVirtualTexture::GetContinuousUpdate() const
```

AST · строки 136–136

```
136 Возвращает bContinuousUpdate
```

<a id="sym-1310843"></a>

## URuntimeVirtualTexture::GetRemoveLowMips

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 138 · function

```
int32 URuntimeVirtualTexture::GetRemoveLowMips() const
```

Возвращает результат FMath::Clamp с аргументами RemoveLowMips, 0, 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает FMath::Clamp(RemoveLowMips, 0, 5)
```

<a id="sym-1310844"></a>

## URuntimeVirtualTexture::GetLQCompression

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 140 · function

```
bool URuntimeVirtualTexture::GetLQCompression() const
```

AST · строки 140–140

```
140 Возвращает bUseLowQualityCompression
```

<a id="sym-1310845"></a>

## URuntimeVirtualTexture::GetCustomMaterialData

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 142 · function

```
FVector4f URuntimeVirtualTexture::GetCustomMaterialData() const
```

AST · строки 142–142

```
142 Возвращает CustomMaterialData
```

<a id="sym-1310846"></a>

## URuntimeVirtualTexture::GetLODGroup

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 144 · function

```
TEnumAsByte<enum TextureGroup> URuntimeVirtualTexture::GetLODGroup() const
```

AST · строки 144–144

```
144 Возвращает LODGroup
```

<a id="sym-1310847"></a>

## URuntimeVirtualTexture::GetProducerDescription

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 154 · prototype

```
void URuntimeVirtualTexture::GetProducerDescription(FVTProducerDescription & OutDesc,FInitSettings const & InitSettings,FTransform const & VolumeToWorld) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359845)

Комментарий исходника

```
Get virtual texture description based on the properties of this object and the passed in volume transform.
```

<a id="sym-1310848"></a>

## URuntimeVirtualTexture::GetLayerCount

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 157 · prototype

```
int32 URuntimeVirtualTexture::GetLayerCount() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359847)

Комментарий исходника

```
Returns number of texture layers in the virtual texture
```

<a id="sym-1310849"></a>

## URuntimeVirtualTexture::GetLayerCount

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 159 · prototype

```
int32 URuntimeVirtualTexture::GetLayerCount(ERuntimeVirtualTextureMaterialType InMaterialType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359846)

Комментарий исходника

```
Returns number of texture layers in the virtual texture of a given material type
```

<a id="sym-1310850"></a>

## URuntimeVirtualTexture::GetLayerFormat

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 161 · prototype

```
EPixelFormat URuntimeVirtualTexture::GetLayerFormat(int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359850)

Комментарий исходника

```
Returns the texture format for the virtual texture layer
```

<a id="sym-1310851"></a>

## URuntimeVirtualTexture::IsLayerSRGB

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 163 · prototype

```
bool URuntimeVirtualTexture::IsLayerSRGB(int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359851)

Комментарий исходника

```
Return true if the virtual texture layer should be sampled as sRGB
```

<a id="sym-1310852"></a>

## URuntimeVirtualTexture::IsLayerYCoCg

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 165 · prototype

```
bool URuntimeVirtualTexture::IsLayerYCoCg(int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359852)

Комментарий исходника

```
Return true if the virtual texture layer should be sampled as YCoCg
```

<a id="sym-1310853"></a>

## URuntimeVirtualTexture::DECLARE_DELEGATE

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 172 · prototype

```
URuntimeVirtualTexture::DECLARE_DELEGATE(FOnReInitDelegate)
```

Явное объявление · строки 172–172

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReInitDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1310854"></a>

## URuntimeVirtualTexture::Initialize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 175 · prototype

```
void URuntimeVirtualTexture::Initialize(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc,FTransform const & InVolumeToWorld,FBox const & InWorldBounds,FOnReInitDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359859)

Комментарий исходника

```
(Re)Initialize this object. Call this whenever we modify the producer or transform.
```

<a id="sym-1310855"></a>

## URuntimeVirtualTexture::Initialize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 177 · prototype

```
void URuntimeVirtualTexture::Initialize(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc,FTransform const & InVolumeToWorld,FBox const & InWorldBounds)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359860)

<a id="sym-1310856"></a>

## URuntimeVirtualTexture::Release

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 180 · prototype

```
void URuntimeVirtualTexture::Release()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359861)

Комментарий исходника

```
Release the resources for this object This will need to be called if our producer becomes stale and we aren't doing a full reinit with a new producer.
```

<a id="sym-1310857"></a>

## URuntimeVirtualTexture::GetProducerHandle

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 183 · prototype

```
FVirtualTextureProducerHandle URuntimeVirtualTexture::GetProducerHandle() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359853)

Комментарий исходника

```
Getter for the associated virtual texture producer. Call on render thread only.
```

<a id="sym-1310858"></a>

## URuntimeVirtualTexture::GetAllocatedVirtualTexture

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 185 · prototype

```
IAllocatedVirtualTexture * URuntimeVirtualTexture::GetAllocatedVirtualTexture() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359854)

Комментарий исходника

```
Getter for the associated virtual texture allocation. Call on render thread only.
```

<a id="sym-1310859"></a>

## URuntimeVirtualTexture::GetUniformParameter

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 188 · prototype

```
FVector4 URuntimeVirtualTexture::GetUniformParameter(int32 Index) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359855)

Комментарий исходника

```
Getter for the shader uniform parameters.
```

<a id="sym-1310860"></a>

## URuntimeVirtualTexture::GetUniformParameterType

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 190 · prototype

```
UE::Shader::EValueType URuntimeVirtualTexture::GetUniformParameterType(int32 Index)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359856)

Комментарий исходника

```
Getter for the shader uniform parameter type.
```

<a id="sym-1310861"></a>

## URuntimeVirtualTexture::GetPriority

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 192 · prototype

```
EVTProducerPriority URuntimeVirtualTexture::GetPriority() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359857)

<a id="sym-1310862"></a>

## URuntimeVirtualTexture::GetDefaultPriority

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 193 · prototype

```
EVTProducerPriority URuntimeVirtualTexture::GetDefaultPriority() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359858)

<a id="sym-1310863"></a>

## URuntimeVirtualTexture::GetUseCustomPriority

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 194 · function

```
bool URuntimeVirtualTexture::GetUseCustomPriority() const
```

AST · строки 194–197

```
196 Возвращает bUseCustomPriority
```

<a id="sym-1310864"></a>

## URuntimeVirtualTexture::InitResource

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 201 · prototype

```
void URuntimeVirtualTexture::InitResource(IVirtualTexture * InProducer,FVTProducerDescription const & InProducerDesc)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359862)

Комментарий исходника

```
Initialize the render resources. This kicks off render thread work.
```

<a id="sym-1310865"></a>

## URuntimeVirtualTexture::InitNullResource

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 203 · prototype

```
void URuntimeVirtualTexture::InitNullResource()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359863)

Комментарий исходника

```
Initialize the render resources with a null producer. This kicks off render thread work.
```

<a id="sym-1310866"></a>

## URuntimeVirtualTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 206 · prototype

```
void URuntimeVirtualTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359865)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310867"></a>

## URuntimeVirtualTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 208 · prototype

```
void URuntimeVirtualTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359864)

<a id="sym-1310868"></a>

## URuntimeVirtualTexture::PostLoad

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 209 · prototype

```
void URuntimeVirtualTexture::PostLoad()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359866)

<a id="sym-1310869"></a>

## URuntimeVirtualTexture::PostEditChangeProperty

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 211 · prototype

```
void URuntimeVirtualTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359867)

<a id="sym-1310870"></a>

## RuntimeVirtualTexture::CreateStreamingTextureProducer

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 233 · prototype

```
IVirtualTexture * RuntimeVirtualTexture::CreateStreamingTextureProducer(UVirtualTexture2D * InStreamingTexture,FVTProducerDescription const & InOwnerProducerDesc,FVTProducerDescription & OutStreamingProducerDesc)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359868)

Комментарий исходника

```
Helper function to create a streaming virtual texture producer.
```

<a id="sym-1310871"></a>

## RuntimeVirtualTexture::BindStreamingTextureProducer

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 239 · prototype

```
IVirtualTexture * RuntimeVirtualTexture::BindStreamingTextureProducer(IVirtualTexture * InProducer,IVirtualTexture * InStreamingProducer,int32 InTransitionLevel)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359869)

Комментарий исходника

```
Helper function to bind a runtime virtual texture producer to a streaming producer. Returns the new combined producer.
```

<a id="sym-1310872"></a>

## RuntimeVirtualTexture::IsMaterialTypeSupported

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 245 · prototype

```
bool RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType MaterialType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359871)

Комментарий исходника

```
Get if the material type is supported. Individual material types can be disabled in project settings to reduce shader permutations.
```

<a id="sym-1310873"></a>

## RuntimeVirtualTexture::IsMaterialTypeSupported

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTexture.h, строка 246 · prototype

```
bool RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType MaterialType,EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359870)

<a id="sym-1310874"></a>

## ARuntimeVirtualTextureVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTextureVolume.h, строка 27 · function

```
bool ARuntimeVirtualTextureVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1310875"></a>

## ARuntimeVirtualTextureVolume::Serialize

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTextureVolume.h, строка 32 · prototype

```
void ARuntimeVirtualTextureVolume::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359877)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310876"></a>

## ARuntimeVirtualTextureVolume::NeedsLoadForServer

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTextureVolume.h, строка 33 · function

```
bool ARuntimeVirtualTextureVolume::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1310877"></a>

## ARuntimeVirtualTextureVolume::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/VT/RuntimeVirtualTextureVolume.h, строка 36 · function

```
bool ARuntimeVirtualTextureVolume::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1310878"></a>

## UVirtualTexture::Serialize

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 15 · prototype

```
void UVirtualTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359928)

<a id="sym-1310879"></a>

## UVirtualTexture2D::GetVirtualTextureBuildSettings

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 52 · function

```
void UVirtualTexture2D::GetVirtualTextureBuildSettings(FVirtualTextureBuildSettings & OutSettings) const
```

Выполняет присваивание OutSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в OutSettings значение Settings
```

<a id="sym-1310880"></a>

## UVirtualTexture2D::IsVirtualTexturedWithSinglePhysicalSpace

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 53 · function

```
bool UVirtualTexture2D::IsVirtualTexturedWithSinglePhysicalSpace() const
```

AST · строки 53–53

```
53 Возвращает bSinglePhysicalSpace
```

<a id="sym-1310881"></a>

## UVirtualTexture2D::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 55 · prototype

```
void UVirtualTexture2D::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359932)

<a id="sym-1310882"></a>

## UVirtualTexture2D::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 56 · prototype

```
bool UVirtualTexture2D::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359933)

<a id="sym-1310883"></a>

## UVirtualTexture2D::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/VT/VirtualTexture.h, строка 57 · prototype

```
void UVirtualTexture2D::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359934)

<a id="sym-1310884"></a>

## UVirtualTextureAdapter::CreateResource

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 20 · prototype

```
FTextureResource * UVirtualTextureAdapter::CreateResource()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359959)

Комментарий исходника

```
~ Begin UTexture Interface.
```

<a id="sym-1310885"></a>

## UVirtualTextureAdapter::GetTextureClass

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 21 · prototype

```
ETextureClass UVirtualTextureAdapter::GetTextureClass() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359960)

<a id="sym-1310886"></a>

## UVirtualTextureAdapter::GetMaterialType

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 22 · prototype

```
EMaterialValueType UVirtualTextureAdapter::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359961)

<a id="sym-1310887"></a>

## UVirtualTextureAdapter::IsCurrentlyVirtualTextured

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 23 · function

```
bool UVirtualTextureAdapter::IsCurrentlyVirtualTextured() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1310888"></a>

## UVirtualTextureAdapter::GetSurfaceWidth

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 24 · prototype

```
float UVirtualTextureAdapter::GetSurfaceWidth() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359962)

<a id="sym-1310889"></a>

## UVirtualTextureAdapter::GetSurfaceHeight

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 25 · prototype

```
float UVirtualTextureAdapter::GetSurfaceHeight() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359963)

<a id="sym-1310890"></a>

## UVirtualTextureAdapter::GetSurfaceDepth

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 26 · function

```
float UVirtualTextureAdapter::GetSurfaceDepth() const
```

AST · строки 26–26

```
26 Возвращает 0
```

<a id="sym-1310891"></a>

## UVirtualTextureAdapter::GetSurfaceArraySize

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 27 · function

```
uint32 UVirtualTextureAdapter::GetSurfaceArraySize() const
```

AST · строки 27–27

```
27 Возвращает 0
```

<a id="sym-1310892"></a>

## UVirtualTextureAdapter::Flush

Source/Runtime/Engine/Classes/VT/VirtualTextureAdapter.h, строка 52 · prototype

```
void UVirtualTextureAdapter::Flush(FBox2f const & UVRect)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359964)

Комментарий исходника

```
Flush the virtual texture page contents. Call this whenever the wrapped UTexture is modified.
```

<a id="sym-1310893"></a>

## FVirtualTextureBuildSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/VT/VirtualTextureBuildSettings.h, строка 12 · prototype

```
FVirtualTextureBuildSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310894"></a>

## FVirtualTextureBuildSettings::Init

Source/Runtime/Engine/Classes/VT/VirtualTextureBuildSettings.h, строка 21 · prototype

```
void FVirtualTextureBuildSettings::Init()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359968)

Комментарий исходника

```
Initialize with the default build settings. These are defined by the current project setup.
```

<a id="sym-1310895"></a>

## FVirtualTextureBuildSettings::ClampAndAlignTileSize

Source/Runtime/Engine/Classes/VT/VirtualTextureBuildSettings.h, строка 24 · prototype

```
int32 FVirtualTextureBuildSettings::ClampAndAlignTileSize(int32 InTileSize)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359966)

Комментарий исходника

```
Helper to clamp tile size and align to next power of two.
```

<a id="sym-1310896"></a>

## FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize

Source/Runtime/Engine/Classes/VT/VirtualTextureBuildSettings.h, строка 26 · prototype

```
int32 FVirtualTextureBuildSettings::ClampAndAlignTileBorderSize(int32 InTileBorderSize)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359967)

Комментарий исходника

```
Helper to clamp tile border size and align to next multiple of two.
```

<a id="sym-1310897"></a>

## UVirtualTextureBuilder::~UVirtualTextureBuilder

Source/Runtime/Engine/Classes/VT/VirtualTextureBuilder.h, строка 51 · prototype

```
UVirtualTextureBuilder::~UVirtualTextureBuilder()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359970)

<a id="sym-1310898"></a>

## UVirtualTextureBuilder::GetVirtualTexture

Source/Runtime/Engine/Classes/VT/VirtualTextureBuilder.h, строка 66 · prototype

```
UVirtualTexture2D * UVirtualTextureBuilder::GetVirtualTexture(EShadingPath ShadingPath) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359973)

Комментарий исходника

```
Virtual texture for a specific shading path
```

<a id="sym-1310899"></a>

## UVirtualTextureBuilder::BuildTexture

Source/Runtime/Engine/Classes/VT/VirtualTextureBuilder.h, строка 74 · prototype

```
void UVirtualTextureBuilder::BuildTexture(EShadingPath ShadingPath,FVirtualTextureBuildDesc const & BuildDesc,bool bWaitForCompilation=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359975)

Комментарий исходника

```
Creates a new UVirtualTexture2D and stores it in the contained Texture.
```

<a id="sym-1310900"></a>

## UVirtualTextureBuilder::Serialize

Source/Runtime/Engine/Classes/VT/VirtualTextureBuilder.h, строка 79 · prototype

```
void UVirtualTextureBuilder::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359971)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1310901"></a>

## UVirtualTextureBuilder::PostLoad

Source/Runtime/Engine/Classes/VT/VirtualTextureBuilder.h, строка 80 · prototype

```
void UVirtualTextureBuilder::PostLoad()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359972)

<a id="sym-1310902"></a>

## FVirtualTextureSpacePoolConfig::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 14 · prototype

```
FVirtualTextureSpacePoolConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1310903"></a>

## FVirtualTextureSpacePoolConfig::IsDefault

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 53 · function

```
bool FVirtualTextureSpacePoolConfig::IsDefault() const
```

AST · строки 53–53

```
53 Возвращает Formats.Num() == 0 && SizeInMegabyte > 0
```

<a id="sym-1310904"></a>

## UVirtualTexturePoolConfig::FindPoolConfig

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 90 · prototype

```
void UVirtualTexturePoolConfig::FindPoolConfig(TEnumAsByte<EPixelFormat> const * InFormats,int32 InNumLayers,int32 InTileSize,FVirtualTextureSpacePoolConfig & OutConfig) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360125)

Комментарий исходника

```
Find a matching config by first searching the TransientPools and then the Pools.
```

<a id="sym-1310905"></a>

## UVirtualTexturePoolConfig::AddOrModifyTransientPoolConfig

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 93 · prototype

```
bool UVirtualTexturePoolConfig::AddOrModifyTransientPoolConfig(FVirtualTextureSpacePoolConfig const & InConfig)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360126)

Комментарий исходника

```
Add a transient config. If there is already a matching config, then this will just copy the SizeInMegabyte setting to the existing config. Returns false if no change is made.
```

<a id="sym-1310906"></a>

## UVirtualTexturePoolConfig::PostEditChangeProperty

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 96 · prototype

```
void UVirtualTexturePoolConfig::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360127)

<a id="sym-1310907"></a>

## VirtualTexturePool::FindPoolConfig

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 104 · prototype

```
void VirtualTexturePool::FindPoolConfig(TEnumAsByte<EPixelFormat> const * InFormats,int32 InNumLayers,int32 InTileSize,FVirtualTextureSpacePoolConfig & OutConfig)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360130)

Комментарий исходника

```
Find a matching pool config.
```

<a id="sym-1310908"></a>

## VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 106 · prototype

```
void VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread(TArray<FVirtualTextureSpacePoolConfig> & InConfigs)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360131)

Комментарий исходника

```
Add pool configs. If one of the configs already has a matching config, then this will just copy the SizeInMegabyte setting to the existing config.
```

<a id="sym-1310909"></a>

## VirtualTexturePool::GetPoolSizeScale

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 108 · prototype

```
float VirtualTexturePool::GetPoolSizeScale()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360133)

Комментарий исходника

```
Get the scalability setting for scaling virtual texture physical pool sizes.
```

<a id="sym-1310910"></a>

## VirtualTexturePool::GetPoolAutoGrow

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 110 · prototype

```
bool VirtualTexturePool::GetPoolAutoGrow()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360134)

Комментарий исходника

```
Get if the virtual texture physical pools should auto grow on oversubscription.
```

<a id="sym-1310911"></a>

## VirtualTexturePool::Support16BitPageTables

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 112 · prototype

```
bool VirtualTexturePool::Support16BitPageTables()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360135)

Комментарий исходника

```
Get if we support 16bit page table formats.
```

<a id="sym-1310912"></a>

## VirtualTexturePool::GetSplitPhysicalPoolSize

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 114 · prototype

```
int32 VirtualTexturePool::GetSplitPhysicalPoolSize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360136)

Комментарий исходника

```
Get the scalability setting whether we can create multiple physical pools for the same format.
```

<a id="sym-1310913"></a>

## VirtualTexturePool::GetConfigHash

Source/Runtime/Engine/Classes/VT/VirtualTexturePoolConfig.h, строка 116 · prototype

```
uint32 VirtualTexturePool::GetConfigHash()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360137)

Комментарий исходника

```
Get a hash of all settings that affect virtual texture physical pool creation.
```

<a id="sym-1310914"></a>

## UVectorField::InitInstance

Source/Runtime/Engine/Classes/VectorField/VectorField.h, строка 31 · prototype

```
void UVectorField::InitInstance(class FVectorFieldInstance * Instance,bool bPreviewInstance)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360254)

Комментарий исходника

```
Initializes an instance for use with this vector field.
```

<a id="sym-1310915"></a>

## UVectorFieldAnimated::PostEditChangeProperty

Source/Runtime/Engine/Classes/VectorField/VectorFieldAnimated.h, строка 87 · prototype

```
void UVectorFieldAnimated::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360332)

<a id="sym-1310916"></a>

## UVectorFieldAnimated::InitInstance

Source/Runtime/Engine/Classes/VectorField/VectorFieldAnimated.h, строка 92 · prototype

```
void UVectorFieldAnimated::InitInstance(class FVectorFieldInstance * Instance,bool bPreviewInstance)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360330)

Комментарий исходника

```
~ Begin UVectorField Interface
```

<a id="sym-1310917"></a>

## UVectorFieldStatic::PostLoad

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 61 · prototype

```
void UVectorFieldStatic::PostLoad()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360284)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1310918"></a>

## UVectorFieldStatic::BeginDestroy

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 62 · prototype

```
void UVectorFieldStatic::BeginDestroy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360285)

<a id="sym-1310919"></a>

## UVectorFieldStatic::GetResourceSizeEx

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 63 · prototype

```
void UVectorFieldStatic::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360286)

<a id="sym-1310920"></a>

## UVectorFieldStatic::PostEditChangeProperty

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 65 · prototype

```
void UVectorFieldStatic::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360287)

<a id="sym-1310921"></a>

## UVectorFieldStatic::Serialize

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 67 · prototype

```
void UVectorFieldStatic::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360283)

<a id="sym-1310922"></a>

## UVectorFieldStatic::GetAssetRegistryTags

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 69 · prototype

```
void UVectorFieldStatic::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360289)

<a id="sym-1310923"></a>

## UVectorFieldStatic::GetAssetRegistryTags

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 71 · prototype

```
void UVectorFieldStatic::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360288)

<a id="sym-1310924"></a>

## UVectorFieldStatic::PostInitProperties

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 72 · prototype

```
void UVectorFieldStatic::PostInitProperties()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360290)

<a id="sym-1310925"></a>

## UVectorFieldStatic::InitInstance

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 77 · prototype

```
void UVectorFieldStatic::InitInstance(class FVectorFieldInstance * Instance,bool bPreviewInstance)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360262)

Комментарий исходника

```
~ Begin UVectorField Interface
```

<a id="sym-1310926"></a>

## UVectorFieldStatic::InitResource

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 83 · prototype

```
void UVectorFieldStatic::InitResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360263)

Комментарий исходника

```
Initialize resources.
```

<a id="sym-1310927"></a>

## UVectorFieldStatic::UpdateCPUData

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 88 · prototype

```
void UVectorFieldStatic::UpdateCPUData(bool bDiscardData)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360272)

Комментарий исходника

```
Takes a local copy of the source bulk data so that it is readable at runtime on the CPU. 
@param bDiscardData If the internal loaded data should be discarded after calling this or not.
```

<a id="sym-1310928"></a>

## UVectorFieldStatic::SetCPUAccessEnabled

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 92 · prototype

```
void UVectorFieldStatic::SetCPUAccessEnabled()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360271)

Комментарий исходника

```
Sets the bAllowCPUAccess flag and calls UpdateCPUData().
```

<a id="sym-1310929"></a>

## UVectorFieldStatic::GetVolumeTextureRef

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 96 · prototype

```
FRHITexture * UVectorFieldStatic::GetVolumeTextureRef()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360280)

Комментарий исходника

```
Returns a reference to a 3D texture handle for the GPU data.
```

<a id="sym-1310930"></a>

## UVectorFieldStatic::FilteredSample

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 98 · prototype

```
FVector UVectorFieldStatic::FilteredSample(const FVector & SamplePosition,const FVector & TilingAxes) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360273)

<a id="sym-1310931"></a>

## UVectorFieldStatic::Sample

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 99 · prototype

```
FVector UVectorFieldStatic::Sample(const FIntVector & SamplePosition) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360276)

<a id="sym-1310932"></a>

## UVectorFieldStatic::ReadCPUData

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 108 · function

```
TConstArrayView<InternalFloatType> UVectorFieldStatic::ReadCPUData() const
```

AST · строки 108–111

```
110 Возвращает MakeArrayView<const InternalFloatType>(reinterpret_cast<const InternalFloatType*>(CPUData.GetData()), CPUData.Num() / sizeof(InternalFloatType))
```

<a id="sym-1310933"></a>

## UVectorFieldStatic::HasCPUData

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 113 · function

```
bool UVectorFieldStatic::HasCPUData() const
```

AST · строки 113–113

```
113 Возвращает bAllowCPUAccess && CPUData.Num()
```

<a id="sym-1310934"></a>

## UVectorFieldStatic::UpdateResource

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 123 · prototype

```
void UVectorFieldStatic::UpdateResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360264)

Комментарий исходника

```
Update resources. This must be implemented by subclasses as the Resource
pointer must always be valid.
```

<a id="sym-1310935"></a>

## UVectorFieldStatic::ReleaseResource

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 128 · prototype

```
void UVectorFieldStatic::ReleaseResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360281)

Комментарий исходника

```
Release the static vector field resource.
```

<a id="sym-1310936"></a>

## UVectorFieldStatic::SampleInternal

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 130 · prototype

```
FVector UVectorFieldStatic::SampleInternal(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360279)

<a id="sym-1310937"></a>

## FVectorFieldTextureAccessor::FVectorFieldTextureAccessor

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 139 · prototype

```
FVectorFieldTextureAccessor::FVectorFieldTextureAccessor(UVectorField * InVectorField)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360267)

<a id="sym-1310938"></a>

## FVectorFieldTextureAccessor::FVectorFieldTextureAccessor

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 140 · prototype

```
FVectorFieldTextureAccessor::FVectorFieldTextureAccessor(const FVectorFieldTextureAccessor & rhs)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360268)

<a id="sym-1310939"></a>

## FVectorFieldTextureAccessor::~FVectorFieldTextureAccessor

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 141 · prototype

```
FVectorFieldTextureAccessor::~FVectorFieldTextureAccessor()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360269)

<a id="sym-1310940"></a>

## FVectorFieldTextureAccessor::GetTexture

Source/Runtime/Engine/Classes/VectorField/VectorFieldStatic.h, строка 143 · prototype

```
FRHITexture * FVectorFieldTextureAccessor::GetTexture() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360270)

<a id="sym-1310941"></a>

## AVectorFieldVolume::GetVectorFieldComponent

Source/Runtime/Engine/Classes/VectorField/VectorFieldVolume.h, строка 32 · function

```
class:UVectorFieldComponent * AVectorFieldVolume::GetVectorFieldComponent() const
```

AST · строки 32–32

```
32 Возвращает VectorFieldComponent
```

<a id="sym-1310942"></a>

## AVectorFieldVolume::GetSpriteComponent

Source/Runtime/Engine/Classes/VectorField/VectorFieldVolume.h, строка 35 · function

```
UBillboardComponent * AVectorFieldVolume::GetSpriteComponent() const
```

AST · строки 35–35

```
35 Возвращает SpriteComponent
```

<a id="sym-1310943"></a>

## FVisualLoggerBinaryFileDevice::Get

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 20 · function

```
FVisualLoggerBinaryFileDevice & FVisualLoggerBinaryFileDevice::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FVisualLoggerBinaryFileDevice GDevice;
23 Возвращает GDevice
```

<a id="sym-1310944"></a>

## FVisualLoggerBinaryFileDevice::FVisualLoggerBinaryFileDevice

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 26 · prototype

```
FVisualLoggerBinaryFileDevice::FVisualLoggerBinaryFileDevice()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360525)

<a id="sym-1310945"></a>

## FVisualLoggerBinaryFileDevice::Cleanup

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 27 · prototype

```
void FVisualLoggerBinaryFileDevice::Cleanup(bool bReleaseMemory=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360526)

<a id="sym-1310946"></a>

## FVisualLoggerBinaryFileDevice::StartRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 28 · prototype

```
void FVisualLoggerBinaryFileDevice::StartRecordingToFile(double TimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360527)

<a id="sym-1310947"></a>

## FVisualLoggerBinaryFileDevice::StopRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 29 · prototype

```
void FVisualLoggerBinaryFileDevice::StopRecordingToFile(double TimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360528)

<a id="sym-1310948"></a>

## FVisualLoggerBinaryFileDevice::DiscardRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 30 · prototype

```
void FVisualLoggerBinaryFileDevice::DiscardRecordingToFile()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360529)

<a id="sym-1310949"></a>

## FVisualLoggerBinaryFileDevice::SetFileName

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 31 · prototype

```
void FVisualLoggerBinaryFileDevice::SetFileName(const FString & InFileName)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360530)

<a id="sym-1310950"></a>

## FVisualLoggerBinaryFileDevice::Serialize

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 32 · prototype

```
void FVisualLoggerBinaryFileDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360531)

<a id="sym-1310951"></a>

## FVisualLoggerBinaryFileDevice::GetRecordedLogs

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 33 · function

```
void FVisualLoggerBinaryFileDevice::GetRecordedLogs(TArray<FVisualLogEntryItem> & RecordedLogs) const
```

Выполняет присваивание RecordedLogs из FrameCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в RecordedLogs значение FrameCache
```

<a id="sym-1310952"></a>

## FVisualLoggerBinaryFileDevice::HasFlags

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerBinaryFileDevice.h, строка 34 · function

```
bool FVisualLoggerBinaryFileDevice::HasFlags(int32 InFlags) const
```

AST · строки 34–34

```
34 Возвращает !!(InFlags & (EVisualLoggerDeviceFlags::CanSaveToFile | EVisualLoggerDeviceFlags::StoreLogsLocally))
```

<a id="sym-1310953"></a>

## UVisualLoggerKismetLibrary::EnableRecording

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 15 · prototype

```
void UVisualLoggerKismetLibrary::EnableRecording(bool bEnabled)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360534)

<a id="sym-1310954"></a>

## UVisualLoggerKismetLibrary::RedirectVislog

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 19 · prototype

```
void UVisualLoggerKismetLibrary::RedirectVislog(UObject * SourceOwner,UObject * DestinationOwner)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360533)

Комментарий исходника

```
Makes SourceOwner log to DestinationOwner's vislog
```

<a id="sym-1310955"></a>

## UVisualLoggerKismetLibrary::LogText

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 26 · prototype

```
void UVisualLoggerKismetLibrary::LogText(UObject * WorldContextObject,FString Text,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360535)

Комментарий исходника

```
Logs simple text string with Visual Logger - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310956"></a>

## UVisualLoggerKismetLibrary::LogLocation

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 33 · prototype

```
void UVisualLoggerKismetLibrary::LogLocation(UObject * WorldContextObject,FVector Location,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,float Radius=10,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360536)

Комментарий исходника

```
Logs location as sphere with given radius - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310957"></a>

## UVisualLoggerKismetLibrary::LogSphere

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 40 · prototype

```
void UVisualLoggerKismetLibrary::LogSphere(UObject * WorldContextObject,FVector Center,float Radius,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360537)

Комментарий исходника

```
Logs sphere shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310958"></a>

## UVisualLoggerKismetLibrary::LogCone

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 47 · prototype

```
void UVisualLoggerKismetLibrary::LogCone(UObject * WorldContextObject,FVector Origin,FVector Direction,float Length,float Angle,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360538)

Комментарий исходника

```
Logs cone shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310959"></a>

## UVisualLoggerKismetLibrary::LogCylinder

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 54 · prototype

```
void UVisualLoggerKismetLibrary::LogCylinder(UObject * WorldContextObject,FVector Start,FVector End,float Radius,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360539)

Комментарий исходника

```
Logs cylinder shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310960"></a>

## UVisualLoggerKismetLibrary::LogCapsule

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 61 · prototype

```
void UVisualLoggerKismetLibrary::LogCapsule(UObject * WorldContextObject,FVector Base,float HalfHeight,float Radius,FQuat Rotation,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360540)

Комментарий исходника

```
Logs capsule shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310961"></a>

## UVisualLoggerKismetLibrary::LogBox

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 68 · prototype

```
void UVisualLoggerKismetLibrary::LogBox(UObject * WorldContextObject,FBox BoxShape,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360541)

Комментарий исходника

```
Logs box shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310962"></a>

## UVisualLoggerKismetLibrary::LogOrientedBox

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 75 · prototype

```
void UVisualLoggerKismetLibrary::LogOrientedBox(UObject * WorldContextObject,FBox BoxShape,FTransform Transform,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName LogCategory=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360542)

Комментарий исходника

```
Logs oriented box shape - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310963"></a>

## UVisualLoggerKismetLibrary::LogArrow

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 82 · prototype

```
void UVisualLoggerKismetLibrary::LogArrow(UObject * WorldContextObject,const FVector SegmentStart,const FVector SegmentEnd,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,FName CategoryName=TEXT ("VisLogBP"),bool bAddToMessageLog=false,float ArrowHeadSize=8.0f)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360543)

Комментарий исходника

```
Logs arrow - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310964"></a>

## UVisualLoggerKismetLibrary::LogCircle

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 89 · prototype

```
void UVisualLoggerKismetLibrary::LogCircle(UObject * WorldContextObject,FVector Center,FVector UpAxis,float Radius,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,const float Thickness=0.f,FName CategoryName=TEXT ("VisLogBP"),bool bAddToMessageLog=false,bool bWireframe=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360544)

Комментарий исходника

```
Logs circle - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310965"></a>

## UVisualLoggerKismetLibrary::LogSegment

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerKismetLibrary.h, строка 96 · prototype

```
void UVisualLoggerKismetLibrary::LogSegment(UObject * WorldContextObject,const FVector SegmentStart,const FVector SegmentEnd,FString Text,FLinearColor ObjectColor=FLinearColor::Blue,const float Thickness=0.f,FName CategoryName=TEXT ("VisLogBP"),bool bAddToMessageLog=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360545)

Комментарий исходника

```
Logs segment - recording for Visual Logs has to be enabled to record this data
@param bAddToMessageLog Indicates whether a log should also be produced.
 Message log is used for calls on game thread, otherwise regular output log is used for thread safety.
```

<a id="sym-1310966"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FImmediateRenderDelegate,const UObject *,const FVisualLogEntry &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FImmediateRenderDelegate,const UObject *,const FVisualLogEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1310967"></a>

## FVisualLoggerTraceDevice::Get

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 22 · prototype

```
UE_API FVisualLoggerTraceDevice & FVisualLoggerTraceDevice::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-1361.md#sym-1360438)

<a id="sym-1310968"></a>

## FVisualLoggerTraceDevice::FVisualLoggerTraceDevice

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 24 · prototype

```
UE_API FVisualLoggerTraceDevice::FVisualLoggerTraceDevice()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360550)

<a id="sym-1310969"></a>

## FVisualLoggerTraceDevice::Cleanup

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 25 · prototype

```
UE_API void FVisualLoggerTraceDevice::Cleanup(bool bReleaseMemory=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360551)

<a id="sym-1310970"></a>

## FVisualLoggerTraceDevice::StartRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 26 · prototype

```
UE_API void FVisualLoggerTraceDevice::StartRecordingToFile(double TimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360552)

<a id="sym-1310971"></a>

## FVisualLoggerTraceDevice::StopRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 27 · prototype

```
UE_API void FVisualLoggerTraceDevice::StopRecordingToFile(double TimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360553)

<a id="sym-1310972"></a>

## FVisualLoggerTraceDevice::DiscardRecordingToFile

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 28 · prototype

```
UE_API void FVisualLoggerTraceDevice::DiscardRecordingToFile()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360554)

<a id="sym-1310973"></a>

## FVisualLoggerTraceDevice::SetFileName

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 29 · prototype

```
UE_API void FVisualLoggerTraceDevice::SetFileName(const FString & InFileName)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360555)

<a id="sym-1310974"></a>

## FVisualLoggerTraceDevice::Serialize

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 30 · prototype

```
UE_API void FVisualLoggerTraceDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360556)

<a id="sym-1310975"></a>

## FVisualLoggerTraceDevice::HasFlags

Source/Runtime/Engine/Classes/VisualLogger/VisualLoggerTraceDevice.h, строка 31 · prototype

```
UE_API bool FVisualLoggerTraceDevice::HasFlags(int32 InFlags) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360558)

<a id="sym-1310976"></a>

## FInstanceDataHelpers::HashPrimitiveLocalToWorld

Source/Runtime/Engine/Internal/InstanceData/InstanceDataHelpers.h, строка 26 · prototype

```
uint32 FInstanceDataHelpers::HashPrimitiveLocalToWorld(const FRenderTransform & PrimitiveToRelativeWorld,const FVector & PrimitiveWorldSpaceOffset)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329284)

Комментарий исходника

```
Hash a primitive transform for spatial hash validation.
Rounds components to int to reduce floating point precision sensitivity.
Used to detect whether a primitive's transform has changed since spatial hashes were computed.
```

<a id="sym-1310977"></a>

## FInstanceDataHelpers::GenerateInstanceRandomIDs

Source/Runtime/Engine/Internal/InstanceData/InstanceDataHelpers.h, строка 34 · prototype

```
void FInstanceDataHelpers::GenerateInstanceRandomIDs(int32 InstancingRandomSeed,const TArray<FInstancedStaticMeshRandomSeed> & AdditionalRandomSeeds,TArrayView<float> OutRandomIDs)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329285)

Комментарий исходника

```
Generate per-instance random IDs using the same deterministic algorithm as UInstancedStaticMeshComponent.
Iterates through instances, advancing a random stream seeded with InstancingRandomSeed,
and resetting the stream at indices specified by AdditionalRandomSeeds.
Fills the provided array in-place. The array must be pre-sized to the desired instance count.
```

<a id="sym-1310978"></a>

## FInstanceDataHelpers::GenerateInstanceRandomIDs

Source/Runtime/Engine/Internal/InstanceData/InstanceDataHelpers.h, строка 40 · prototype

```
TArray<float> FInstanceDataHelpers::GenerateInstanceRandomIDs(int32 InstanceCount,int32 InstancingRandomSeed,const TArray<FInstancedStaticMeshRandomSeed> & AdditionalRandomSeeds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329286)

Комментарий исходника

```
Generate per-instance random IDs and return them as a new array.
@see GenerateInstanceRandomIDs(int32, const TArray<FInstancedStaticMeshRandomSeed>&, TArrayView<float>)
```

<a id="sym-1310979"></a>

## FInstanceDataHelpers::BuildSpatialHashData

Source/Runtime/Engine/Internal/InstanceData/InstanceDataHelpers.h, строка 61 · prototype

```
FSpatialHashResult FInstanceDataHelpers::BuildSpatialHashData(int32 NumInstances,TFunctionRef<FSphere (int32)> GetWorldSpaceInstanceSphere)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329287)

Комментарий исходника

```
Build compressed spatial hash data from instance world-space spheres.
Sorts instances by spatial locality using FSpatialHashSortBuilder, then compresses
consecutive same-location instances into FCompressedSpatialHashItem ranges.

@param NumInstances                  Number of instances to process.
@param GetWorldSpaceInstanceSphere   Callback returning the world-space bounding sphere for each instance index.
@return Compressed spatial hash items and reorder table.
```

<a id="sym-1310980"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::Get

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 17 · prototype

```
const FStructConversionTable & UE::Kismet::BlueprintTypeConversions::FStructConversionTable::Get()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330124)

<a id="sym-1310981"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetConversionFunction

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 20 · prototype

```
TOptional<UE::Kismet::BlueprintTypeConversions::ConversionFunctionPairT> UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetConversionFunction(const UScriptStruct * InFrom,const UScriptStruct * InTo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1310982"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::FStructConversionTable

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 23 · prototype

```
UE::Kismet::BlueprintTypeConversions::FStructConversionTable::FStructConversionTable()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330123)

<a id="sym-1310983"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetVariantsFromStructs

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 29 · prototype

```
StructVariantPairT UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetVariantsFromStructs(const UScriptStruct * InStruct1,const UScriptStruct * InStruct2) const
```

[Разбор связанной реализации](symbols-1331.md#sym-1330126)

<a id="sym-1310984"></a>

## UBlueprintTypeConversions::ConvertArrayType

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 54 · prototype

```
TArray<int> UBlueprintTypeConversions::ConvertArrayType(const TArray<int> & InArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310985"></a>

## UBlueprintTypeConversions::DECLARE_FUNCTION

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 55 · prototype

```
UBlueprintTypeConversions::DECLARE_FUNCTION(execConvertArrayType)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1310986"></a>

## UBlueprintTypeConversions::ConvertSetType

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 58 · prototype

```
TSet<int> UBlueprintTypeConversions::ConvertSetType(const TSet<int> & InSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310987"></a>

## UBlueprintTypeConversions::DECLARE_FUNCTION

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 59 · prototype

```
UBlueprintTypeConversions::DECLARE_FUNCTION(execConvertSetType)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1310988"></a>

## UBlueprintTypeConversions::ConvertMapType

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 62 · prototype

```
TMap<int,int> UBlueprintTypeConversions::ConvertMapType(const TMap<int,int> & InMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310989"></a>

## UBlueprintTypeConversions::DECLARE_FUNCTION

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 63 · prototype

```
UBlueprintTypeConversions::DECLARE_FUNCTION(execConvertMapType)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1310990"></a>

## UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 68 · prototype

```
UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS(FVector,FVector3f,FVector3d)
```

[Одноимённые определения макроса](macros.md#macro-247)

<a id="sym-1310991"></a>

## UBlueprintTypeConversions::ConvertFVector3dToFVector3f

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 71 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector3dToFVector3f(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310992"></a>

## UBlueprintTypeConversions::ConvertFVector3fToFVector3d

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 74 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector3fToFVector3d(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310993"></a>

## UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 76 · prototype

```
UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS(FVector2D,FVector2f,FVector2d)
```

[Одноимённые определения макроса](macros.md#macro-247)

<a id="sym-1310994"></a>

## UBlueprintTypeConversions::ConvertFVector2dToFVector2f

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 79 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector2dToFVector2f(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310995"></a>

## UBlueprintTypeConversions::ConvertFVector2fToFVector2d

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 82 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector2fToFVector2d(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310996"></a>

## UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 84 · prototype

```
UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS(FVector4,FVector4f,FVector4d)
```

[Одноимённые определения макроса](macros.md#macro-247)

<a id="sym-1310997"></a>

## UBlueprintTypeConversions::ConvertFVector4dToFVector4f

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 87 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector4dToFVector4f(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310998"></a>

## UBlueprintTypeConversions::ConvertFVector4fToFVector4d

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 90 · prototype

```
int32 UBlueprintTypeConversions::ConvertFVector4fToFVector4d(int32 InFromData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1310999"></a>

## UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 93 · prototype

```
UBlueprintTypeConversions::DECLARE_CONVERSION_FUNCTIONS(FPlane,FPlane4f,FPlane4d)
```

[Одноимённые определения макроса](macros.md#macro-247)

<a id="sym-1311000"></a>

## UBlueprintTypeConversions::ConvertFPlane4dToFPlane4f

Source/Runtime/Engine/Internal/Kismet/BlueprintTypeConversions.h, строка 96 · prototype

```
int32 UBlueprintTypeConversions::ConvertFPlane4dToFPlane4f(int32 InFromData)
```

Реализация для этой записи пока не установлена.

